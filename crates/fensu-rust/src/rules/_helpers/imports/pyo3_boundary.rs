//! Keep Rust callers away from dictionary-shaped Python entry points.

use std::collections::{BTreeMap, BTreeSet};

use proc_macro2::{TokenStream, TokenTree};
use syn::spanned::Spanned;
use syn::visit::Visit;

use crate::models;
use crate::rules::_helpers::imports::call_targets::{
    self, child, path_parts, test_only, Index, Module,
};
use crate::types::RustItemIdentity as Identity;

const PYO3_ROOT: &str = "external:pyo3";

const REMEDIATION: &str =
    "call a typed Rust function directly; keep dictionary unpacking in the Python entry wrapper";

pub(crate) fn check(workspace: &[models::WorkspaceCrate]) -> Vec<models::Violation> {
    let index = Index::new(workspace);
    let mut boundaries: BTreeSet<Identity> = BTreeSet::new();
    for module in &index.modules {
        for item in module.items {
            if let syn::Item::Fn(function) = item {
                if !test_only(&function.attrs)
                    && boundary(
                        &Resolution {
                            index: &index,
                            module,
                            scopes: &[],
                        },
                        function,
                    )
                {
                    boundaries.insert(child(&module.path, &function.sig.ident.to_string()));
                }
            }
        }
    }
    let mut violations: Vec<models::Violation> = Vec::new();
    for module in &index.modules {
        let mut visitor = References {
            index: &index,
            module,
            boundaries: &boundaries,
            scopes: Vec::new(),
            violations: &mut violations,
        };
        for item in module.items {
            visitor.visit_item(item);
        }
    }
    violations.sort_by_key(models::Violation::sort_key);
    violations.dedup();
    violations
}

fn is_pyo3(target: &[String], name: &str) -> bool {
    target.first().is_some_and(|root| root == PYO3_ROOT)
        && target.last().is_some_and(|part| part == name)
}

struct Resolution<'a> {
    index: &'a Index<'a>,
    module: &'a Module<'a>,
    scopes: &'a [Scope],
}

fn scoped_targets(
    context: &Resolution<'_>,
    path: &[String],
    mut seen: BTreeSet<Identity>,
) -> BTreeSet<Identity> {
    if !seen.insert(path.to_vec()) {
        return BTreeSet::new();
    }
    if let Some(first) = path.first() {
        for scope in context.scopes.iter().rev() {
            if let Some(binding) = scope.bindings.get(first) {
                return match binding {
                    Binding::Import(target) => scoped_targets(
                        context,
                        &[target.clone(), path[1..].to_vec()].concat(),
                        seen,
                    ),
                    _ => BTreeSet::new(),
                };
            }
            let mut found: BTreeSet<Identity> = BTreeSet::new();
            for glob in &scope.globs {
                let mut nested = seen.clone();
                if !nested.insert([vec!["glob:".to_owned()], glob.clone()].concat()) {
                    continue;
                }
                for target in scoped_targets(context, glob, nested) {
                    found.extend(
                        context
                            .index
                            .resolve(context.module, &[target, path.to_vec()].concat()),
                    );
                }
            }
            if !found.is_empty() {
                return found;
            }
        }
    }
    context.index.resolve(context.module, path)
}

fn pyo3_target(context: &Resolution<'_>, path: &[String], name: &str) -> bool {
    scoped_targets(context, path, BTreeSet::new())
        .iter()
        .any(|target| is_pyo3(target, name))
}

fn boundary(context: &Resolution<'_>, function: &syn::ItemFn) -> bool {
    function.attrs.iter().any(|attribute| pyo3_target(context, &path_parts(attribute.path()), "pyfunction"))
        && (function.attrs.iter().any(|attribute| attribute.meta.require_list().is_ok_and(|list| kwargs(&list.tokens)))
            || function.sig.inputs.iter().any(|argument| matches!(argument, syn::FnArg::Typed(argument) if dict_type(context, &argument.ty, BTreeSet::new()))))
}

fn dict_type(context: &Resolution<'_>, value: &syn::Type, seen: BTreeSet<Identity>) -> bool {
    struct Types<'a> {
        context: &'a Resolution<'a>,
        seen: BTreeSet<Identity>,
        found: bool,
    }
    impl Visit<'_> for Types<'_> {
        fn visit_type_path(&mut self, value: &syn::TypePath) {
            for target in scoped_targets(self.context, &path_parts(&value.path), BTreeSet::new()) {
                self.found |= is_pyo3(&target, "PyDict");
                if !self.seen.insert(target.clone()) {
                    continue;
                }
                if let Some((owner, alias)) = self.context.index.types.get(&target) {
                    self.found |= dict_type(
                        &Resolution {
                            index: self.context.index,
                            module: &self.context.index.modules[*owner],
                            scopes: &[],
                        },
                        alias,
                        self.seen.clone(),
                    );
                }
            }
            syn::visit::visit_type_path(self, value);
        }
    }
    let mut visitor = Types {
        context,
        seen,
        found: false,
    };
    visitor.visit_type(value);
    visitor.found
}

fn kwargs(tokens: &TokenStream) -> bool {
    let mut star = false;
    for token in tokens.clone() {
        match token {
            TokenTree::Group(group) if kwargs(&group.stream()) => return true,
            TokenTree::Punct(punctuation) if punctuation.as_char() == '*' => {
                if star {
                    return true;
                }
                star = true;
                continue;
            }
            _ => {}
        }
        star = false;
    }
    false
}

fn token_path(tokens: &[TokenTree], mut position: usize) -> (Identity, usize) {
    let mut parts = vec![tokens[position].to_string()];
    while matches!(tokens.get(position + 1), Some(TokenTree::Punct(value)) if value.as_char() == ':')
        && matches!(tokens.get(position + 2), Some(TokenTree::Punct(value)) if value.as_char() == ':')
    {
        let Some(TokenTree::Ident(next)) = tokens.get(position + 3) else {
            break;
        };
        parts.push(next.to_string());
        position += 3;
    }
    (parts, position)
}

enum Binding {
    Shadow,
    Import(Identity),
    Boundary(String),
}

#[derive(Default)]
struct Scope {
    bindings: BTreeMap<String, Binding>,
    globs: Vec<Identity>,
}

struct References<'a, 'b> {
    index: &'a Index<'a>,
    module: &'a Module<'a>,
    boundaries: &'a BTreeSet<Identity>,
    scopes: Vec<Scope>,
    violations: &'b mut Vec<models::Violation>,
}

impl References<'_, '_> {
    fn resolution(&self) -> Resolution<'_> {
        Resolution {
            index: self.index,
            module: self.module,
            scopes: &self.scopes,
        }
    }

    fn report(&mut self, line: usize, reason: &str, target: &str) {
        self.violations
            .push(models::Violation::new(models::ViolationRequest {
                code: "RSL107",
                path: self.module.file.relative_path(),
                line: Some(line),
                message: format!("{reason}: {target}"),
                remediation: REMEDIATION,
            }));
    }

    fn forbidden(&self, parts: &[String], mut seen: BTreeSet<Identity>) -> Option<String> {
        if !seen.insert(parts.to_vec()) {
            return None;
        }
        let first = parts.first()?;
        for scope in self.scopes.iter().rev() {
            if let Some(binding) = scope.bindings.get(first) {
                return match binding {
                    Binding::Shadow => None,
                    Binding::Boundary(name) => Some(name.clone()),
                    Binding::Import(path) => {
                        let target = [path.clone(), parts[1..].to_vec()].concat();
                        self.resolved_boundary(&target)
                            .or_else(|| self.forbidden(&target, seen))
                    }
                };
            }
            for glob in &scope.globs {
                if let Some(target) =
                    self.resolved_boundary(&[glob.clone(), parts.to_vec()].concat())
                {
                    return Some(target);
                }
            }
        }
        self.resolved_boundary(parts)
    }

    fn resolved_boundary(&self, parts: &[String]) -> Option<String> {
        self.index
            .resolve(self.module, parts)
            .iter()
            .find(|target| self.boundaries.contains(*target))
            .map(|target| {
                target
                    .iter()
                    .skip(1)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("::")
            })
    }

    fn shadow(&mut self, pattern: &syn::Pat) {
        struct Names(Vec<String>);
        impl Visit<'_> for Names {
            fn visit_pat_ident(&mut self, value: &syn::PatIdent) {
                self.0.push(value.ident.to_string());
                syn::visit::visit_pat_ident(self, value);
            }
        }
        let mut names = Names(Vec::new());
        names.visit_pat(pattern);
        if let Some(scope) = self.scopes.last_mut() {
            for name in names.0 {
                scope.bindings.insert(name, Binding::Shadow);
            }
        }
    }

    fn function(&mut self, signature: &syn::Signature, block: &syn::Block) {
        self.scopes.push(Scope::default());
        for argument in &signature.inputs {
            if let syn::FnArg::Typed(value) = argument {
                self.shadow(&value.pat);
            }
        }
        self.visit_block(block);
        self.scopes.pop();
    }

    fn macro_tokens(&mut self, tokens: TokenStream, line: usize) {
        let tokens = tokens.into_iter().collect::<Vec<_>>();
        let mut position = 0;
        while position < tokens.len() {
            match &tokens[position] {
                TokenTree::Group(group) => self.macro_tokens(group.stream(), line),
                TokenTree::Ident(_) => {
                    let (parts, end) = token_path(&tokens, position);
                    position = end;
                    if pyo3_target(&self.resolution(), &parts, "wrap_pyfunction")
                        && matches!(tokens.get(position + 1), Some(TokenTree::Punct(value)) if value.as_char() == '!')
                        && matches!(tokens.get(position + 2), Some(TokenTree::Group(_)))
                    {
                        if let Some(TokenTree::Group(group)) = tokens.get(position + 2) {
                            self.registration_arguments(group.stream(), line);
                        }
                        position += 2;
                    } else if let Some(target) = self.forbidden(&parts, BTreeSet::new()) {
                        self.report(line, "macro tokens reference a kwargs Python entry; expansion cannot be proved safe", &target);
                    }
                }
                _ => {}
            }
            position += 1;
        }
    }

    fn registration_arguments(&mut self, tokens: TokenStream, line: usize) {
        let mut tokens = tokens.into_iter();
        if tokens
            .by_ref()
            .any(|token| matches!(token, TokenTree::Punct(value) if value.as_char() == ','))
        {
            let arguments: TokenStream = tokens.collect();
            let (entry, dictionary) = self.generated_boundary(arguments.clone());
            if entry && (dictionary || kwargs(&arguments)) {
                self.report(line, "registration arguments may define a kwargs Python entry; generated declarations cannot be resolved safely", "wrap_pyfunction");
            }
            self.macro_tokens(arguments, line);
        }
    }

    fn generated_boundary(&self, tokens: TokenStream) -> (bool, bool) {
        let mut entry = false;
        let mut dictionary = false;
        let tokens = tokens.into_iter().collect::<Vec<_>>();
        for (position, token) in tokens.iter().enumerate() {
            match token {
                TokenTree::Group(group) => {
                    let nested = self.generated_boundary(group.stream());
                    entry |= nested.0;
                    dictionary |= nested.1;
                    if matches!(tokens.get(position.wrapping_sub(1)), Some(TokenTree::Punct(value)) if value.as_char() == '#')
                    {
                        if let Ok(meta) = syn::parse2::<syn::Meta>(group.stream()) {
                            entry |= pyo3_target(
                                &self.resolution(),
                                &path_parts(meta.path()),
                                "pyfunction",
                            );
                        }
                    }
                }
                TokenTree::Ident(_) => {
                    let (parts, _) = token_path(&tokens, position);
                    dictionary |= pyo3_target(&self.resolution(), &parts, "PyDict");
                    for target in self.index.resolve(self.module, &parts) {
                        if let Some((owner, alias)) = self.index.types.get(&target) {
                            dictionary |= dict_type(
                                &Resolution {
                                    index: self.index,
                                    module: &self.index.modules[*owner],
                                    scopes: &[],
                                },
                                alias,
                                BTreeSet::new(),
                            );
                        }
                    }
                }
                _ => {}
            }
        }
        (entry, dictionary)
    }
}

impl<'ast> Visit<'ast> for References<'_, '_> {
    fn visit_item(&mut self, item: &'ast syn::Item) {
        if test_only(call_targets::attributes(item)) || matches!(item, syn::Item::Mod(_)) {
            return;
        }
        syn::visit::visit_item(self, item);
    }

    fn visit_item_use(&mut self, _item: &'ast syn::ItemUse) {}

    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        self.function(&function.sig, &function.block);
    }

    fn visit_impl_item_fn(&mut self, function: &'ast syn::ImplItemFn) {
        if !test_only(&function.attrs) {
            self.function(&function.sig, &function.block);
        }
    }

    fn visit_block(&mut self, block: &'ast syn::Block) {
        let mut scope = Scope::default();
        for statement in &block.stmts {
            if let syn::Stmt::Item(syn::Item::Use(value)) = statement {
                if test_only(&value.attrs) {
                    continue;
                }
                for (bound, parts) in call_targets::bindings(&value.tree) {
                    if let Some(bound) = bound {
                        scope.bindings.insert(bound, Binding::Import(parts));
                    } else {
                        scope.globs.push(parts);
                    }
                }
            }
        }
        self.scopes.push(scope);
        for statement in &block.stmts {
            if let syn::Stmt::Item(syn::Item::Fn(function)) = statement {
                if test_only(&function.attrs) {
                    continue;
                }
                let name = function.sig.ident.to_string();
                let binding = if boundary(&self.resolution(), function) {
                    Binding::Boundary(name.clone())
                } else {
                    Binding::Shadow
                };
                if let Some(scope) = self.scopes.last_mut() {
                    scope.bindings.insert(name, binding);
                }
            }
        }
        syn::visit::visit_block(self, block);
        self.scopes.pop();
    }

    fn visit_local(&mut self, local: &'ast syn::Local) {
        if test_only(&local.attrs) {
            return;
        }
        if let Some(initializer) = &local.init {
            self.visit_expr(&initializer.expr);
            if let Some((_, expression)) = &initializer.diverge {
                self.visit_expr(expression);
            }
        }
        self.shadow(&local.pat);
    }

    fn visit_stmt_macro(&mut self, statement: &'ast syn::StmtMacro) {
        if !test_only(&statement.attrs) {
            self.visit_macro(&statement.mac);
        }
    }

    fn visit_expr_closure(&mut self, closure: &'ast syn::ExprClosure) {
        self.scopes.push(Scope::default());
        for pattern in &closure.inputs {
            self.shadow(pattern);
        }
        self.visit_expr(&closure.body);
        self.scopes.pop();
    }

    fn visit_arm(&mut self, arm: &'ast syn::Arm) {
        self.scopes.push(Scope::default());
        self.shadow(&arm.pat);
        if let Some((_, guard)) = &arm.guard {
            self.visit_expr(guard);
        }
        self.visit_expr(&arm.body);
        self.scopes.pop();
    }

    fn visit_expr_for_loop(&mut self, value: &'ast syn::ExprForLoop) {
        self.visit_expr(&value.expr);
        self.scopes.push(Scope::default());
        self.shadow(&value.pat);
        self.visit_block(&value.body);
        self.scopes.pop();
    }

    fn visit_expr_if(&mut self, value: &'ast syn::ExprIf) {
        self.scopes.push(Scope::default());
        self.visit_expr(&value.cond);
        self.visit_block(&value.then_branch);
        self.scopes.pop();
        if let Some((_, branch)) = &value.else_branch {
            self.visit_expr(branch);
        }
    }

    fn visit_expr_while(&mut self, value: &'ast syn::ExprWhile) {
        self.scopes.push(Scope::default());
        self.visit_expr(&value.cond);
        self.visit_block(&value.body);
        self.scopes.pop();
    }

    fn visit_expr_let(&mut self, value: &'ast syn::ExprLet) {
        self.visit_expr(&value.expr);
        self.shadow(&value.pat);
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let syn::Expr::Path(value) = &*call.func {
            if let Some(target) = self.forbidden(&path_parts(&value.path), BTreeSet::new()) {
                self.report(
                    call.span().start().line,
                    "Rust call to a kwargs Python entry",
                    &target,
                );
                for argument in &call.args {
                    self.visit_expr(argument);
                }
                return;
            }
        }
        syn::visit::visit_expr_call(self, call);
    }

    fn visit_expr(&mut self, value: &'ast syn::Expr) {
        let attributes = match value {
            syn::Expr::Array(value) => &value.attrs,
            syn::Expr::Assign(value) => &value.attrs,
            syn::Expr::Async(value) => &value.attrs,
            syn::Expr::Await(value) => &value.attrs,
            syn::Expr::Binary(value) => &value.attrs,
            syn::Expr::Block(value) => &value.attrs,
            syn::Expr::Break(value) => &value.attrs,
            syn::Expr::Call(value) => &value.attrs,
            syn::Expr::Cast(value) => &value.attrs,
            syn::Expr::Closure(value) => &value.attrs,
            syn::Expr::Const(value) => &value.attrs,
            syn::Expr::Continue(value) => &value.attrs,
            syn::Expr::Field(value) => &value.attrs,
            syn::Expr::ForLoop(value) => &value.attrs,
            syn::Expr::Group(value) => &value.attrs,
            syn::Expr::If(value) => &value.attrs,
            syn::Expr::Index(value) => &value.attrs,
            syn::Expr::Infer(value) => &value.attrs,
            syn::Expr::Let(value) => &value.attrs,
            syn::Expr::Lit(value) => &value.attrs,
            syn::Expr::Loop(value) => &value.attrs,
            syn::Expr::Macro(value) => &value.attrs,
            syn::Expr::Match(value) => &value.attrs,
            syn::Expr::MethodCall(value) => &value.attrs,
            syn::Expr::Paren(value) => &value.attrs,
            syn::Expr::Path(value) => &value.attrs,
            syn::Expr::Range(value) => &value.attrs,
            syn::Expr::RawAddr(value) => &value.attrs,
            syn::Expr::Reference(value) => &value.attrs,
            syn::Expr::Repeat(value) => &value.attrs,
            syn::Expr::Return(value) => &value.attrs,
            syn::Expr::Struct(value) => &value.attrs,
            syn::Expr::Try(value) => &value.attrs,
            syn::Expr::TryBlock(value) => &value.attrs,
            syn::Expr::Tuple(value) => &value.attrs,
            syn::Expr::Unary(value) => &value.attrs,
            syn::Expr::Unsafe(value) => &value.attrs,
            syn::Expr::While(value) => &value.attrs,
            syn::Expr::Yield(value) => &value.attrs,
            _ => &[][..],
        };
        if !test_only(attributes) {
            syn::visit::visit_expr(self, value);
        }
    }

    fn visit_expr_path(&mut self, value: &'ast syn::ExprPath) {
        if let Some(target) = self.forbidden(&path_parts(&value.path), BTreeSet::new()) {
            self.report(
                value.span().start().line,
                "kwargs Python entry taken as a Rust value; indirect calls cannot be proved safe",
                &target,
            );
        }
        syn::visit::visit_expr_path(self, value);
    }

    fn visit_item_macro(&mut self, item: &'ast syn::ItemMacro) {
        if item.mac.path.is_ident("macro_rules") {
            let (entry, dictionary) = self.generated_boundary(item.mac.tokens.clone());
            if entry && (dictionary || kwargs(&item.mac.tokens)) {
                self.report(item.span().start().line, "macro_rules defines a kwargs Python entry; generated declarations cannot be resolved safely", &item.ident.as_ref().map(ToString::to_string).unwrap_or_default());
            }
        }
        self.visit_macro(&item.mac);
    }

    fn visit_macro(&mut self, value: &'ast syn::Macro) {
        if pyo3_target(
            &self.resolution(),
            &path_parts(&value.path),
            "wrap_pyfunction",
        ) {
            self.registration_arguments(value.tokens.clone(), value.span().start().line);
            return;
        }
        if !value.path.is_ident("macro_rules") {
            let (entry, dictionary) = self.generated_boundary(value.tokens.clone());
            if entry && (dictionary || kwargs(&value.tokens)) {
                self.report(value.span().start().line, "macro invocation may define a kwargs Python entry; generated declarations cannot be resolved safely", &value.path.segments.last().map(|segment| segment.ident.to_string()).unwrap_or_default());
            }
        }
        self.macro_tokens(value.tokens.clone(), value.span().start().line);
    }
}
