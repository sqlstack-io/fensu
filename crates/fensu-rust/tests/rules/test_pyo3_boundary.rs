//! Python dictionary entries stay outside the Rust call graph.

use crate::{helpers, test_types};

#[test]
fn given_python_boundaries_when_checking_then_references_fail_without_rejecting_typed_calls() {
    let test_cases = [
test_types::PyO3BoundaryTestCase {
        description: "resolve aliases across Cargo dependencies and pub-use chains",
        expected_findings: vec![("crates/entries/src/lib.rs", 13, "Rust call to a kwargs Python entry: entries::receive"),
("crates/example/src/lib.rs", 4, "Rust call to a kwargs Python entry: entries::receive"),
("crates/example/src/lib.rs", 5, "Rust call to a kwargs Python entry: entries::receive"),
("crates/example/src/lib.rs", 6, "Rust call to a kwargs Python entry: entries::variadic")],
        repo_files: vec![
            test_types::RepoFile { path: "Cargo.toml".into(), contents: "[workspace]\nmembers = ['crates/*']\nresolver = '2'\n".into() },
            test_types::RepoFile { path: "crates/example/Cargo.toml".into(), contents: "[package]\nname = 'example'\nversion = '0.1.0'\nedition = '2021'\n[dependencies]\nbridge = { package = 'entries', path = '../entries' }\n".into() },
            test_types::RepoFile { path: "crates/entries/Cargo.toml".into(), contents: "[package]\nname = 'entries'\nversion = '0.1.0'\nedition = '2021'\n".into() },
            test_types::RepoFile { path: "crates/entries/src/lib.rs".into(), contents: r##"
use pyo3::{pyfunction as exported, types::PyDict as Dictionary};
type Arguments<'a> = Option<Bound<'a, Dictionary>>;
mod entries {
    use super::{exported, Arguments};
    #[exported]
    pub fn receive(args: Arguments<'_>) { typed(7); }
    #[exported]
    #[pyo3(signature = (**values))]
    pub fn variadic(values: OtherType) { typed(8); }
    #[exported]
    pub fn typed(value: usize) {}
    pub fn local() { self::receive(None); }
}
pub use entries::{receive as first, variadic, typed};
pub mod forwarding { pub use super::first as second; }
pub use forwarding::*;
"##.into() },
            test_types::RepoFile { path: "crates/example/src/lib.rs".into(), contents: r##"
use bridge::{second as renamed, variadic, typed};
fn caller() {
    renamed(None);
    bridge::first(None);
    variadic(None);
    typed(4);
    pyo3::wrap_pyfunction!(renamed, module);
}
mod other { pub fn renamed(value: usize) {} }
fn distinct() { other::renamed(3); }
"##.into() },
        ],
},
test_types::PyO3BoundaryTestCase {
        description: "fail closed for function values and opaque macro references",
        expected_findings: vec![("crates/example/src/lib.rs", 7, "kwargs Python entry taken as a Rust value; indirect calls cannot be proved safe: receive"),
("crates/example/src/lib.rs", 8, "kwargs Python entry taken as a Rust value; indirect calls cannot be proved safe: receive"),
("crates/example/src/lib.rs", 9, "macro tokens reference a kwargs Python entry; expansion cannot be proved safe: receive"),
("crates/example/src/lib.rs", 10, "macro tokens reference a kwargs Python entry; expansion cannot be proved safe: receive"),
("crates/example/src/lib.rs", 13, "macro_rules defines a kwargs Python entry; generated declarations cannot be resolved safely: generated"),
("crates/example/src/lib.rs", 20, "macro_rules defines a kwargs Python entry; generated declarations cannot be resolved safely: dictionary_only"),
("crates/example/src/lib.rs", 23, "macro tokens reference a kwargs Python entry; expansion cannot be proved safe: receive"),
("crates/example/src/lib.rs", 26, "macro_rules defines a kwargs Python entry; generated declarations cannot be resolved safely: generated")],
        repo_files: vec![test_types::RepoFile {
            path: "crates/example/src/lib.rs".into(),
            contents: r##"
use pyo3::{pyfunction, types::PyDict, wrap_pyfunction};
#[pyfunction]
fn receive(args: &PyDict) { typed(1); }
fn typed(value: usize) {}
fn caller() {
    let op = receive;
    consume(receive);
    invoke!(receive, args);
    nested!(invoke!(crate::receive, args));
    wrap_pyfunction!(receive, module);
}
macro_rules! generated {
    ($name:ident) => {
        #[pyfunction]
        #[pyo3(signature = (**args))]
        fn $name(args: Option<&PyDict>) { typed(1); }
    };
}
macro_rules! dictionary_only {
    ($name:ident) => { #[pyfunction] fn $name(args: &PyDict) {} };
}
macro_rules! call_inside { () => { receive(None); }; }
macro_rules! register { () => { wrap_pyfunction!(receive, module) }; }
macro_rules! text { () => { "#[pyfunction] fn receive(args: PyDict)" }; }
mod qualified { macro_rules! generated { ($name:ident) => { #[pyo3::pyfunction] fn $name(args: &pyo3::types::PyDict) {} }; } }
"##
            .into(),
        }],
},
test_types::PyO3BoundaryTestCase {
        description: "lexical bindings, test modules and typed wrappers remain allowed",
        expected_findings: vec![("crates/example/src/lib.rs", 14, "Rust call to a kwargs Python entry: receive"),
("crates/example/src/lib.rs", 15, "Rust call to a kwargs Python entry: receive"),
("crates/example/src/lib.rs", 16, "Rust call to a kwargs Python entry: receive")],
        repo_files: vec![
            test_types::RepoFile { path: "crates/example/src/lib.rs".into(), contents: r##"
use pyo3::prelude::*;
use pyo3::types::PyDict;
#[pyfunction]
fn receive(args: Option<&PyDict>) { typed(1); }
fn typed(value: usize) {}
fn caller() {
    { let receive = || (); receive(); }
    { fn receive() {} receive(); }
    let closure = |receive: fn()| receive();
    match Some(typed) { Some(receive) => receive(2), _ => () }
    for receive in [typed] { receive(3); }
    if let Some(receive) = Some(typed) { receive(4); }
    { use crate::receive as local; local(None); }
    { use crate::*; receive(None); }
    receive(None);
}
fn parameter(receive: fn()) { receive(); }
struct Local;
impl Local { fn parameter(receive: fn()) { receive(); } }
#[cfg(test)] mod tests;
#[cfg(test)] mod inline { fn test() { super::receive(None); } }
mod nested { #[cfg(test)] fn test() { super::receive(None); } }
mod safe { struct PyDict; #[pyo3::pyfunction] fn receive(args: PyDict) {} fn local() { receive(PyDict); } }
"##.into() },
            test_types::RepoFile { path: "crates/example/src/tests.rs".into(), contents: "fn calls() { crate::receive(None); }".into() },
            test_types::RepoFile { path: "crates/example/tests/integration.rs".into(), contents: "fn calls() { example::receive(None); }".into() },
        ],
},
test_types::PyO3BoundaryTestCase {
        description: "macro expressions and lexical PyO3 imports preserve boundary enforcement",
        expected_findings: vec![
("crates/example/src/lib.rs", 10, "macro tokens reference a kwargs Python entry; expansion cannot be proved safe: receive"),
("crates/example/src/lib.rs", 11, "macro tokens reference a kwargs Python entry; expansion cannot be proved safe: receive"),
("crates/example/src/lib.rs", 15, "Rust call to a kwargs Python entry: nested"),
("crates/example/src/lib.rs", 19, "macro invocation may define a kwargs Python entry; generated declarations cannot be resolved safely: emit")],
        repo_files: vec![test_types::RepoFile {
            path: "crates/example/src/lib.rs".into(),
            contents: r##"
use pyo3::{pyfunction, types::PyDict};
#[pyfunction]
fn receive(args: &PyDict) {}
fn caller() {
    #[cfg(test)] receive(None);
    #[cfg(test)] { receive(None); }
    use pyo3::wrap_pyfunction as register;
    register!(receive, py);
    register!(receive, { receive(None); py });
    invoke!(pyo3::wrap_pyfunction!(receive, { receive(None); py }));
    {
        use pyo3::{pyfunction as entry, types::PyDict as Dictionary};
        #[entry] fn nested(args: &Dictionary) {}
        nested(None);
    }
}
macro_rules! emit { ($item:item) => { $item }; }
emit! { #[pyfunction] fn generated(args: &PyDict) {} }
"##.into(),
        }],
},
test_types::PyO3BoundaryTestCase {
        description: "test-only statements cannot hide production calls and lexical globs resolve aliases",
        expected_findings: vec![
("crates/example/src/lib.rs", 8, "Rust call to a kwargs Python entry: receive"),
("crates/example/src/lib.rs", 14, "Rust call to a kwargs Python entry: nested"),
("crates/example/src/lib.rs", 16, "registration arguments may define a kwargs Python entry; generated declarations cannot be resolved safely: wrap_pyfunction")],
        repo_files: vec![test_types::RepoFile {
            path: "crates/example/src/lib.rs".into(),
            contents: r##"
use pyo3::{pyfunction, types::PyDict};
#[pyfunction]
fn receive(args: &PyDict) {}
fn caller() {
    #[cfg(test)] invoke!(receive);
    #[cfg(test)] fn receive() {}
    receive(None);
    use pyo3 as binding;
    use binding::*;
    wrap_pyfunction!(receive, py);
    use binding::types::PyDict as Dictionary;
    #[pyfunction] fn nested(args: &Dictionary) {}
    nested(None);
    macro_rules! emit { ($item:item) => { $item }; }
    wrap_pyfunction!(receive, { emit! { #[pyfunction] fn generated(args: &Dictionary) {} } py });
}
"##.into(),
        }],
},
    ];
    for test_case in test_cases {
        let fixture = test_types::CheckRepoTestCase {
            description: test_case.description,
            repo_files: test_case.repo_files,
            expected_violation_codes: vec!["RSL107"],
        };
        let root = helpers::write_temp_repo_verbatim(&fixture);
        let violations = helpers::check_repository(&root);
        let actual = violations
            .iter()
            .filter(|violation| violation.code == "RSL107")
            .map(|violation| {
                (
                    violation.path.to_str().expect("UTF-8 fixture path"),
                    violation.line.expect("located finding"),
                    violation.message.as_str(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(
            actual, test_case.expected_findings,
            "{}",
            test_case.description
        );
        std::fs::remove_dir_all(root).expect("fixture cleanup");
    }
}
