//! Naming contract rule behavior over fixture repositories.

use crate::helpers;
use crate::test_types;

#[test]
fn given_naming_fixtures_when_checking_then_reports_expected_codes() {
    let test_cases = [
        test_types::CheckRepoTestCase {
            description: "validator returning a value is reported",
            repo_files: vec![test_types::RepoFile {
                path: "crates/example/src/reading/_helpers/loading.rs".to_owned(),
                contents: "fn validate_input(value: usize) -> usize {\n    value\n}\n".to_owned(),
            }],
            expected_violation_codes: vec!["RSN001"],
        },
        test_types::CheckRepoTestCase {
            description: "predicate not returning bool is reported",
            repo_files: vec![test_types::RepoFile {
                path: "crates/example/src/reading/_helpers/loading.rs".to_owned(),
                contents: "fn is_ready(value: usize) -> usize {\n    value\n}\n".to_owned(),
            }],
            expected_violation_codes: vec!["RSN002"],
        },
        test_types::CheckRepoTestCase {
            description: "converter returning nothing is reported",
            repo_files: vec![test_types::RepoFile {
                path: "crates/example/src/reading/_helpers/loading.rs".to_owned(),
                contents: "fn to_display(value: usize) {\n    let _ = value;\n}\n".to_owned(),
            }],
            expected_violation_codes: vec!["RSN003"],
        },
        test_types::CheckRepoTestCase {
            description: "converter explicitly returning unit is reported",
            repo_files: vec![test_types::RepoFile {
                path: "crates/example/src/reading/_helpers/loading.rs".to_owned(),
                contents: "fn to_display(value: usize) -> () {\n    let _ = value;\n}\n"
                    .to_owned(),
            }],
            expected_violation_codes: vec!["RSN003"],
        },
        test_types::CheckRepoTestCase {
            description: "getter prefix is reported",
            repo_files: vec![test_types::RepoFile {
                path: "crates/example/src/reading/_helpers/loading.rs".to_owned(),
                contents: "fn get_value() -> usize {\n    1\n}\n".to_owned(),
            }],
            expected_violation_codes: vec!["RSN003"],
        },
        test_types::CheckRepoTestCase {
            description: "trait getter declarations remain checked while overrides keep their names",
            repo_files: vec![test_types::RepoFile {
                path: "crates/example/src/reading/_helpers/loading.rs".to_owned(),
                contents: r#"trait Lookup {
    fn get_value(&self) -> Option<usize> { None }
    fn get_count(&self) -> usize;
}
struct Record;
impl Lookup for Record {
    fn get_value(&self) -> Option<usize> { Some(7) }
    fn get_count(&self) -> usize { 1 }
}
"#
                .to_owned(),
            }],
            expected_violation_codes: vec!["RSN003", "RSN003"],
        },
        test_types::CheckRepoTestCase {
            description: "qualified trait getter signatures are accepted",
            repo_files: vec![test_types::RepoFile {
                path: "crates/example/src/reading/_helpers/loading.rs".to_owned(),
                contents: r#"struct Record;
impl<T> contracts::Lookup<T> for Record {
    fn get_value(&self, value: T) -> T { value }
}
"#
                .to_owned(),
            }],
            expected_violation_codes: vec![],
        },
        test_types::CheckRepoTestCase {
            description: "inherent getters remain checked after a trait implementation",
            repo_files: vec![test_types::RepoFile {
                path: "crates/example/src/reading/_helpers/loading.rs".to_owned(),
                contents: r#"struct Record;
impl contracts::Lookup for Record {
    fn get_value(&self) -> usize { 7 }
}
impl Record {
    fn get_value(&self) -> usize { 8 }
}
"#
                .to_owned(),
            }],
            expected_violation_codes: vec!["RSN003"],
        },
        test_types::CheckRepoTestCase {
            description: "nested declarations stay checked without losing the outer trait context",
            repo_files: vec![test_types::RepoFile {
                path: "crates/example/src/reading/_helpers/loading.rs".to_owned(),
                contents: r#"struct Record;
impl contracts::Lookup for Record {
    fn get_value(&self) -> usize {
        fn get_nested() -> usize { 1 }
        trait Local { fn get_local(&self) -> usize; }
        struct Inner;
        impl Inner { fn get_inner(&self) -> usize { 2 } }
        get_nested() + Inner.get_inner()
    }
    fn get_count(&self) -> usize { 3 }
}
fn get_after() -> usize { 4 }
"#
                .to_owned(),
            }],
            expected_violation_codes: vec!["RSN003", "RSN003", "RSN003", "RSN003"],
        },
        test_types::CheckRepoTestCase {
            description: "trait implementations retain all other naming contracts",
            repo_files: vec![test_types::RepoFile {
                path: "crates/example/src/reading/_helpers/loading.rs".to_owned(),
                contents: r#"struct Record;
impl contracts::Query for Record {
    fn validate_value(&self) -> usize { 1 }
    fn is_ready(&self) -> usize { 2 }
    fn to_value(&self) {}
    fn iter_values(&self) -> usize { 3 }
}
"#
                .to_owned(),
            }],
            expected_violation_codes: vec!["RSN001", "RSN002", "RSN003", "RSN004"],
        },
        test_types::CheckRepoTestCase {
            description: "iterator name without an iterator is reported",
            repo_files: vec![test_types::RepoFile {
                path: "crates/example/src/reading/_helpers/loading.rs".to_owned(),
                contents: "fn iter_values() -> usize {\n    1\n}\n".to_owned(),
            }],
            expected_violation_codes: vec!["RSN004"],
        },
        test_types::CheckRepoTestCase {
            description: "result with unit error is not a validator result",
            repo_files: vec![test_types::RepoFile {
                path: "crates/example/src/reading/_helpers/loading.rs".to_owned(),
                contents: "fn validate_input() -> Result<String, ()> {\n    Ok(String::new())\n}\n"
                    .to_owned(),
            }],
            expected_violation_codes: vec!["RSN001"],
        },
        test_types::CheckRepoTestCase {
            description: "trait predicate contract is checked",
            repo_files: vec![test_types::RepoFile {
                path: "crates/example/src/reading/_helpers/loading.rs".to_owned(),
                contents: "trait Readiness {\n    fn is_ready(&self) -> usize;\n}\n".to_owned(),
            }],
            expected_violation_codes: vec!["RSN002"],
        },
        test_types::CheckRepoTestCase {
            description: "honored contracts report nothing",
            repo_files: vec![test_types::RepoFile {
                path: "crates/example/src/reading/_helpers/loading.rs".to_owned(),
                contents: "fn is_ready(value: usize) -> bool {\n    value > 0\n}\n\nfn validate_input(value: usize) -> () {\n    let _ = value;\n}\n\nfn enforce_input() -> std::result::Result<(), Error> {\n    Ok(())\n}\n\nfn iter_values() -> impl Iterator<Item = usize> {\n    [1].into_iter()\n}\n"
                    .to_owned(),
            }],
            expected_violation_codes: vec![],
        },
    ];

    for test_case in &test_cases {
        let repo_root = helpers::write_temp_repo(test_case);
        let actual_codes = helpers::collect_violation_codes(&repo_root);
        helpers::remove_temp_repo(&repo_root);

        assert_eq!(
            actual_codes, test_case.expected_violation_codes,
            "case failed: {}",
            test_case.description
        );
    }
}
