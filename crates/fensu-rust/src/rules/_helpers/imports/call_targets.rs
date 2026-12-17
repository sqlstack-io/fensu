//! Resolve authored workspace paths without running compiler extensions.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::types::RustItemIdentity as Identity;
use crate::{constants, models};

const MODULE_FILE: &str = "mod.rs";
const TEST_CONFIGURATION: &str = "test";

pub(crate) struct Module<'a> {
    pub file: &'a models::SourceFile,
    pub path: Identity,
    pub items: &'a [syn::Item],
    roots: Rc<BTreeMap<String, String>>,
}

#[derive(Default)]
pub(crate) struct Index<'a> {
    pub modules: Vec<Module<'a>>,
    symbols: BTreeSet<Identity>,
    aliases: BTreeMap<Identity, Vec<(usize, Identity)>>,
    globs: BTreeMap<Identity, Vec<(usize, Identity)>>,
    files: BTreeMap<PathBuf, &'a models::SourceFile>,
    ancestors: BTreeSet<PathBuf>,
    pub types: BTreeMap<Identity, (usize, &'a syn::Type)>,
}

impl<'a> Index<'a> {
    pub(super) fn new(crates: &'a [models::WorkspaceCrate]) -> Self {
        let files = crates
            .iter()
            .flat_map(|package| &package.files)
            .map(|file| (file.path.clone(), file))
            .collect::<BTreeMap<_, _>>();
        let mut index = Self {
            files,
            ..Self::default()
        };
        for package in crates {
            let mut roots = package.reference_roots(crates);
            for dependency in &package.dependencies {
                roots
                    .entry(dependency.source_name.clone())
                    .or_insert_with(|| format!("external:{}", dependency.package_name));
            }
            let roots = Rc::new(roots);
            for target in &package.targets {
                if target.test {
                    continue;
                }
                let Some(&file) = index.files.get(&target.entry_path) else {
                    continue;
                };
                let Some(syntax) = file.syntax.file.as_ref() else {
                    continue;
                };
                if test_only(&syntax.attrs) {
                    continue;
                }
                let library = target.kinds.iter().any(|kind| {
                    matches!(
                        kind.as_str(),
                        "lib" | "rlib" | "cdylib" | "dylib" | "staticlib" | "proc-macro"
                    )
                });
                let root = if library {
                    package.graph_identity()
                } else {
                    format!("{}:{}", package.graph_identity(), target.name)
                };
                let module = Module {
                    file,
                    path: vec![root],
                    items: &syntax.items,
                    roots: Rc::clone(&roots),
                };
                index.add_module(module, file.path.parent().unwrap_or(Path::new("")));
            }
        }
        index
    }

    fn add_module(&mut self, module: Module<'a>, directory: &Path) {
        let id = self.modules.len();
        self.symbols.insert(module.path.clone());
        self.modules.push(module);
        let items = self.modules[id].items;
        for item in items {
            if test_only(attributes(item)) {
                continue;
            }
            match item {
                syn::Item::Use(value) => {
                    for (bound, parts) in bindings(&value.tree) {
                        let module_path = &self.modules[id].path;
                        if let Some(bound) = bound {
                            self.aliases
                                .entry(child(module_path, &bound))
                                .or_default()
                                .push((id, parts));
                        } else {
                            self.globs
                                .entry(module_path.clone())
                                .or_default()
                                .push((id, parts));
                        }
                    }
                }
                syn::Item::Mod(value) => self.add_child(id, value, directory),
                syn::Item::Type(value) => {
                    let path = child(&self.modules[id].path, &value.ident.to_string());
                    self.symbols.insert(path.clone());
                    self.types.insert(path, (id, &value.ty));
                }
                _ => {
                    if let Some(name) = item_name(item) {
                        self.symbols.insert(child(&self.modules[id].path, &name));
                    }
                }
            }
        }
    }

    fn add_child(&mut self, parent: usize, value: &'a syn::ItemMod, directory: &Path) {
        let name = value.ident.to_string();
        let path = child(&self.modules[parent].path, &name);
        let roots = Rc::clone(&self.modules[parent].roots);
        self.symbols.insert(path.clone());
        if let Some((_, items)) = &value.content {
            self.add_module(
                Module {
                    file: self.modules[parent].file,
                    path,
                    items,
                    roots,
                },
                &directory.join(name),
            );
            return;
        }
        let explicit = value.attrs.iter().find_map(|attribute| {
            if !attribute.path().is_ident("path") {
                return None;
            }
            let syn::Meta::NameValue(meta) = &attribute.meta else {
                return None;
            };
            let syn::Expr::Lit(literal) = &meta.value else {
                return None;
            };
            let syn::Lit::Str(value) = &literal.lit else {
                return None;
            };
            Some(directory.join(value.value()))
        });
        let candidates = explicit.map_or_else(
            || {
                vec![
                    directory.join(format!("{name}.rs")),
                    directory.join(&name).join("mod.rs"),
                ]
            },
            |path| vec![path],
        );
        for candidate in candidates {
            let Ok(candidate) = candidate.canonicalize() else {
                continue;
            };
            let Some(&file) = self.files.get(&candidate) else {
                continue;
            };
            let Some(syntax) = file.syntax.file.as_ref() else {
                continue;
            };
            if test_only(&syntax.attrs) || !self.ancestors.insert(candidate.clone()) {
                continue;
            }
            let directory = if file.file_name() == MODULE_FILE {
                candidate.parent().unwrap_or(directory).to_path_buf()
            } else {
                candidate.with_extension("")
            };
            self.add_module(
                Module {
                    file,
                    path: path.clone(),
                    items: &syntax.items,
                    roots: Rc::clone(&roots),
                },
                &directory,
            );
            self.ancestors.remove(&candidate);
        }
    }

    pub(super) fn resolve(&self, module: &Module<'_>, parts: &[String]) -> BTreeSet<Identity> {
        Resolver {
            index: self,
            seen: BTreeSet::new(),
        }
        .resolve_seen(module, parts)
    }
}

struct Resolver<'a, 'b> {
    index: &'a Index<'b>,
    seen: BTreeSet<Identity>,
}

impl Resolver<'_, '_> {
    fn resolve_seen(&mut self, module: &Module<'_>, parts: &[String]) -> BTreeSet<Identity> {
        let Some(first) = parts.first() else {
            return BTreeSet::new();
        };
        if first.starts_with("external:") || self.index.symbols.contains(&parts[..1]) {
            return self.follow(parts);
        }
        let absolute = match first.as_str() {
            "crate" => [module.path[..1].to_vec(), parts[1..].to_vec()].concat(),
            "self" => [module.path.clone(), parts[1..].to_vec()].concat(),
            "super" => {
                let count = parts
                    .iter()
                    .take_while(|part| part.as_str() == constants::SUPER_PATH_ROOT)
                    .count();
                [
                    module.path[..module.path.len().saturating_sub(count).max(1)].to_vec(),
                    parts[count..].to_vec(),
                ]
                .concat()
            }
            _ => {
                let local = self.follow(&[module.path.clone(), parts.to_vec()].concat());
                if !local.is_empty() {
                    return local;
                }
                let root = module
                    .roots
                    .get(first)
                    .cloned()
                    .unwrap_or_else(|| format!("external:{first}"));
                [vec![root], parts[1..].to_vec()].concat()
            }
        };
        self.follow(&absolute)
    }

    fn follow(&mut self, path: &[String]) -> BTreeSet<Identity> {
        if !self.seen.insert(path.to_vec()) {
            return BTreeSet::new();
        }
        let index = self.index;
        let mut found: BTreeSet<Identity> = BTreeSet::new();
        if index.symbols.contains(path)
            || path
                .first()
                .is_some_and(|root| root.starts_with("external:"))
        {
            found.insert(path.to_vec());
        }
        for length in (1..=path.len()).rev() {
            if let Some(aliases) = index.aliases.get(&path[..length]) {
                for (owner, alias) in aliases {
                    for target in self.resolve_seen(&index.modules[*owner], alias) {
                        if length == path.len() {
                            found.insert(target);
                        } else {
                            found.extend(self.follow(&[target, path[length..].to_vec()].concat()));
                        }
                    }
                }
            }
        }
        if let Some((name, parent)) = path.split_last() {
            if let Some(globs) = index.globs.get(parent) {
                for (owner, target) in globs {
                    for target in self.resolve_seen(&index.modules[*owner], target) {
                        found.extend(self.follow(&child(&target, name)));
                    }
                }
            }
        }
        found
    }
}

pub(super) fn child(parent: &[String], name: &str) -> Identity {
    [parent.to_vec(), vec![name.to_owned()]].concat()
}

pub(super) fn path_parts(path: &syn::Path) -> Identity {
    path.segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect()
}

pub(super) fn bindings(tree: &syn::UseTree) -> Vec<(Option<String>, Identity)> {
    fn collect(
        tree: &syn::UseTree,
        prefix: Identity,
        output: &mut Vec<(Option<String>, Identity)>,
    ) {
        match tree {
            syn::UseTree::Path(value) => collect(
                &value.tree,
                child(&prefix, &value.ident.to_string()),
                output,
            ),
            syn::UseTree::Name(value) if value.ident == constants::SELF_PATH_ROOT => {
                output.push((prefix.last().cloned(), prefix))
            }
            syn::UseTree::Name(value) => output.push((
                Some(value.ident.to_string()),
                child(&prefix, &value.ident.to_string()),
            )),
            syn::UseTree::Rename(value) => {
                let path = if value.ident == constants::SELF_PATH_ROOT {
                    prefix
                } else {
                    child(&prefix, &value.ident.to_string())
                };
                output.push((Some(value.rename.to_string()), path));
            }
            syn::UseTree::Group(value) => {
                for item in &value.items {
                    collect(item, prefix.clone(), output);
                }
            }
            syn::UseTree::Glob(_) => output.push((None, prefix)),
        }
    }
    let mut output: Vec<(Option<String>, Identity)> = Vec::new();
    collect(tree, Vec::new(), &mut output);
    output
}

pub(super) fn test_only(attributes: &[syn::Attribute]) -> bool {
    attributes.iter().any(|attribute| {
        attribute.path().is_ident("test")
            || (attribute.path().is_ident("cfg")
                && attribute
                    .meta
                    .require_list()
                    .is_ok_and(|list| list.tokens.to_string() == TEST_CONFIGURATION))
    })
}

pub(super) fn attributes(item: &syn::Item) -> &[syn::Attribute] {
    match item {
        syn::Item::Fn(value) => &value.attrs,
        syn::Item::Mod(value) => &value.attrs,
        syn::Item::Impl(value) => &value.attrs,
        syn::Item::Macro(value) => &value.attrs,
        syn::Item::Use(value) => &value.attrs,
        syn::Item::Const(value) => &value.attrs,
        syn::Item::Static(value) => &value.attrs,
        syn::Item::Type(value) => &value.attrs,
        _ => &[],
    }
}

fn item_name(item: &syn::Item) -> Option<String> {
    Some(match item {
        syn::Item::Fn(value) => value.sig.ident.to_string(),
        syn::Item::Struct(value) => value.ident.to_string(),
        syn::Item::Enum(value) => value.ident.to_string(),
        syn::Item::Const(value) => value.ident.to_string(),
        syn::Item::Static(value) => value.ident.to_string(),
        syn::Item::Union(value) => value.ident.to_string(),
        syn::Item::Trait(value) => value.ident.to_string(),
        _ => return None,
    })
}
