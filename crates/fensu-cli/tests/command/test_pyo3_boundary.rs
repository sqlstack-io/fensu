//! Kwargs boundary enforcement is a native, explicitly selected policy.

use crate::helpers::{run_check_with, write};
use crate::test_types::RustCustomPolicyTestCase;

#[test]
fn given_kwargs_entries_when_selecting_policy_then_only_explicit_selection_enforces_the_boundary() {
    let test_cases = [
        RustCustomPolicyTestCase {
            description: "Rust prefix does not enable the opt-in rule",
            selection: "select = ['FPRS']\n",
            policy: "",
            arguments: &["--cache"],
            expected_exit_code: 1,
            expected_present: "Found ",
            expected_absent: "FPRSL107 ",
        },
        RustCustomPolicyTestCase {
            description: "exact selection reports calls, values and macros",
            selection: "select = ['FPRSL107']\n",
            policy: "",
            arguments: &["--cache"],
            expected_exit_code: 1,
            expected_present: "Found 4 faults",
            expected_absent: "Found 0 faults",
        },
        RustCustomPolicyTestCase {
            description: "normal path policy scopes the opt-in rule",
            selection: "select = ['FPRSL107']\n",
            policy: "[[targets.rust.rule_ignores]]\nrules = ['FPRSL107']\npaths = ['src/**']\nreason = 'Generated adapter scope.'\n",
            arguments: &["--cache"],
            expected_exit_code: 0,
            expected_present: "Found 0 faults",
            expected_absent: "FPRSL107 ",
        },
    ];
    for test_case in test_cases {
        let repository = tempfile::tempdir().expect("temporary Cargo repository");
        let root = repository.path();
        write(root.join("Cargo.toml"), "[package]\nname = 'example'\nversion = '0.1.0'\nedition = '2021'\n[dependencies]\npython_binding = { package = 'pyo3', path = 'dependency' }\n");
        write(
        root.join("dependency/Cargo.toml"),
        "[package]\nname = 'pyo3'\nversion = '0.1.0'\nedition = '2021'\n[lib]\nproc-macro = true\n",
    );
        write(
            root.join("dependency/src/lib.rs"),
            "compile_error!(\"consumer macros must not compile\");\n",
        );
        write(root.join("build.rs"), "fn main() { std::fs::write(\"build-executed\", \"\").unwrap(); panic!(\"must not run\"); }\n");
        write(
            root.join("src/lib.rs"),
            r#"
use python_binding::{pyfunction, types::PyDict, wrap_pyfunction};
#[pyfunction]
fn receive(kwargs: Option<&PyDict>) { typed(7); }
fn typed(value: usize) {}
fn caller() {
    receive(None);
    let operation = receive;
    invoke!(receive, None);
    wrap_pyfunction!(receive, module);
}
macro_rules! generated {
    ($name:ident) => { #[pyfunction] fn $name(args: &PyDict) {} };
}
"#,
        );
        let config = "[targets.rust]\nanalyzer = 'rust'\nroots = ['src']\nrule_packs = ['rust']\n";
        write(
            root.join("fensu.toml"),
            &format!("{config}{}{}", test_case.selection, test_case.policy),
        );
        let selected = run_check_with(root, test_case.arguments);
        let stdout = String::from_utf8_lossy(&selected.stdout);
        assert_eq!(
            selected.status.code(),
            Some(test_case.expected_exit_code),
            "{}: {stdout}{}",
            test_case.description,
            String::from_utf8_lossy(&selected.stderr)
        );
        assert!(
            stdout.contains(test_case.expected_present),
            "{}: {stdout}",
            test_case.description
        );
        assert!(
            !stdout.contains(test_case.expected_absent),
            "{}: {stdout}",
            test_case.description
        );
        assert!(
            !root.join("build-executed").exists(),
            "{}",
            test_case.description
        );
    }
}
