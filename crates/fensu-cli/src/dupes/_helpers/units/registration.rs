//! Recognise declarative PyO3 module registration, without hiding executable logic.

use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::{Block, Expr, FnArg, GenericArgument, Pat, PathArguments, Signature, Stmt, Token, Type};

use crate::dupes::constants::{
    PYO3_BOUND_TYPE, PYO3_MODULE_TYPE, PYO3_PYTHON_TYPE, PYO3_WRAP_FUNCTION,
    REGISTRATION_ARGUMENT_COUNT,
};

/// Only skip complete registration lists ending in `Ok(())`.
pub(crate) fn is_module_registration(signature: &Signature, block: &Block) -> bool {
    let Some((Stmt::Expr(Expr::Call(result), None), registrations)) = block.stmts.split_last()
    else {
        return false;
    };
    if !matches!(result.func.as_ref(), Expr::Path(path) if path.path.is_ident("Ok"))
        || !matches!(result.args.first(), Some(Expr::Tuple(tuple)) if tuple.elems.is_empty())
        || result.args.len() != 1
        || registrations.is_empty()
    {
        return false;
    }
    let mut modules: Vec<&syn::Ident> = Vec::new();
    let mut contexts: Vec<&syn::Ident> = Vec::new();
    for argument in &signature.inputs {
        let FnArg::Typed(argument) = argument else {
            continue;
        };
        let Pat::Ident(binding) = argument.pat.as_ref() else {
            continue;
        };
        if is_module_type(&argument.ty) {
            modules.push(&binding.ident);
            contexts.push(&binding.ident);
        } else if matches!(argument.ty.as_ref(), Type::Path(path) if path.path.segments.last().is_some_and(|segment| segment.ident == PYO3_PYTHON_TYPE))
        {
            contexts.push(&binding.ident);
        }
    }
    !modules.is_empty()
        && registrations
            .iter()
            .all(|statement| is_registration(statement, &modules, &contexts))
}

fn is_module_type(ty: &Type) -> bool {
    let ty = match ty {
        Type::Reference(reference) => reference.elem.as_ref(),
        ty => ty,
    };
    let Type::Path(path) = ty else {
        return false;
    };
    let Some(segment) = path.path.segments.last() else {
        return false;
    };
    if segment.ident == PYO3_MODULE_TYPE {
        return matches!(segment.arguments, PathArguments::None);
    }
    let PathArguments::AngleBracketed(arguments) = &segment.arguments else {
        return false;
    };
    segment.ident == PYO3_BOUND_TYPE
        && arguments.args.iter().any(|argument| {
            matches!(argument, GenericArgument::Type(Type::Path(path)) if path.path.segments.last().is_some_and(|segment| segment.ident == PYO3_MODULE_TYPE))
        })
}

fn is_registration(statement: &Stmt, modules: &[&syn::Ident], contexts: &[&syn::Ident]) -> bool {
    let Stmt::Expr(Expr::Try(propagation), Some(_)) = statement else {
        return false;
    };
    match propagation.expr.as_ref() {
        Expr::MethodCall(call) if is_parameter(&call.receiver, modules) => {
            match call.method.to_string().as_str() {
                "add_function" if call.turbofish.is_none() && call.args.len() == 1 => {
                    is_wrapped_function(&call.args[0], contexts)
                }
                "add_class" if call.args.is_empty() => {
                    call.turbofish.as_ref().is_some_and(|arguments| {
                        matches!(
                            arguments.args.first(),
                            Some(GenericArgument::Type(Type::Path(_)))
                        ) && arguments.args.len() == 1
                    })
                }
                "add_submodule" if call.turbofish.is_none() && call.args.len() == 1 => {
                    let argument = match &call.args[0] {
                        Expr::Reference(reference) => reference.expr.as_ref(),
                        argument => argument,
                    };
                    is_plain_path(argument)
                }
                _ => false,
            }
        }
        Expr::Call(call)
            if call.args.len() == REGISTRATION_ARGUMENT_COUNT
                && is_parameter(&call.args[0], modules) =>
        {
            matches!(call.func.as_ref(), Expr::Path(path) if path.path.segments.last().is_some_and(|segment| segment.ident == "add_functions" && matches!(segment.arguments, PathArguments::None)))
                && matches!(&call.args[1], Expr::Array(array) if !array.elems.is_empty() && array.elems.iter().all(|element| is_wrapped_function(element, contexts)))
        }
        _ => false,
    }
}

fn is_wrapped_function(expression: &Expr, contexts: &[&syn::Ident]) -> bool {
    let Expr::Try(propagation) = expression else {
        return false;
    };
    let Expr::Macro(wrapped) = propagation.expr.as_ref() else {
        return false;
    };
    if wrapped
        .mac
        .path
        .segments
        .last()
        .is_none_or(|segment| segment.ident != PYO3_WRAP_FUNCTION)
    {
        return false;
    }
    let Ok(arguments) =
        Punctuated::<Expr, Token![,]>::parse_terminated.parse2(wrapped.mac.tokens.clone())
    else {
        return false;
    };
    arguments.len() == REGISTRATION_ARGUMENT_COUNT
        && is_plain_path(&arguments[0])
        && is_parameter(&arguments[1], contexts)
}

fn is_parameter(expression: &Expr, parameters: &[&syn::Ident]) -> bool {
    matches!(expression, Expr::Path(path) if path.qself.is_none() && parameters.iter().any(|parameter| path.path.is_ident(*parameter)))
}

fn is_plain_path(expression: &Expr) -> bool {
    matches!(expression, Expr::Path(path) if path.qself.is_none() && path.path.segments.iter().all(|segment| matches!(segment.arguments, PathArguments::None)))
}
