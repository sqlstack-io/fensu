//! Test-case types for Rust analyzer tests.

use fensu_rust::models::RustPolicy;

pub(crate) struct TestAttributeTestCase {
    pub(crate) description: &'static str,
    pub(crate) attribute: &'static str,
    pub(crate) expected_codes: &'static [&'static str],
}

pub(crate) struct TestHelperPlacementTestCase {
    pub(crate) description: &'static str,
    pub(crate) prefix: &'static str,
    pub(crate) expected_findings: &'static [(&'static str, &'static str)],
}

pub(crate) struct PyO3BoundaryTestCase {
    pub(crate) description: &'static str,
    pub(crate) repo_files: Vec<RepoFile>,
    pub(crate) expected_findings: Vec<(&'static str, usize, &'static str)>,
}

pub(crate) struct CommentTestCase {
    pub(crate) description: &'static str,
    pub(crate) source: &'static str,
    pub(crate) expected_locations: &'static [(&'static str, usize)],
}

pub(crate) struct TupleTestCase {
    pub(crate) description: &'static str,
    pub(crate) source: &'static str,
    pub(crate) max_tuple_arity: usize,
    pub(crate) expected_lines: &'static [usize],
}

#[derive(Clone)]
pub(crate) struct RepoFile {
    pub(crate) path: String,
    pub(crate) contents: String,
}

pub(crate) struct ContainerMessageTestCase {
    pub(crate) description: &'static str,
    pub(crate) repo_files: Vec<RepoFile>,
    pub(crate) expected_path: &'static str,
    pub(crate) expected_message: &'static str,
}

pub(crate) struct CrateSizeTestCase {
    pub(crate) description: &'static str,
    pub(crate) repo_files: Vec<RepoFile>,
    pub(crate) max_crate_code_lines: usize,
    pub(crate) expected_messages: Vec<&'static str>,
}

pub(crate) struct CheckRepoTestCase {
    pub(crate) description: &'static str,
    pub(crate) repo_files: Vec<RepoFile>,
    pub(crate) expected_violation_codes: Vec<&'static str>,
}

pub(crate) struct ParserConfigTestCase {
    pub(crate) description: &'static str,
    pub(crate) repo_files: Vec<RepoFile>,
    pub(crate) config: RustPolicy,
    pub(crate) expected_violation_count: usize,
    pub(crate) expected_remediation: &'static str,
}

pub(crate) struct ToolingConfigTestCase {
    pub(crate) description: &'static str,
    pub(crate) repo_files: Vec<RepoFile>,
    pub(crate) config: RustPolicy,
    pub(crate) expected_code: &'static str,
    pub(crate) expected_message: &'static str,
    pub(crate) expected_present: bool,
}

pub(crate) struct ConfigValidationTestCase {
    pub(crate) description: &'static str,
    pub(crate) config: RustPolicy,
    pub(crate) expected_is_error: bool,
}

pub(crate) struct RepositoryPolicyTestCase {
    pub(crate) description: &'static str,
    pub(crate) expected_present_code: &'static str,
    pub(crate) expected_absent_codes: Vec<&'static str>,
}
pub(crate) struct FilePlacementTestCase {
    pub(crate) description: &'static str,
    pub(crate) source: &'static str,
    pub(crate) source_path: &'static str,
    pub(crate) target: &'static str,
    pub(crate) ownership_roots: &'static [&'static str],
    pub(crate) expected_faults: usize,
}

pub(crate) struct CrateContentsTestCase {
    pub(crate) description: &'static str,
    pub(crate) entries: &'static [&'static str],
    pub(crate) options: &'static str,
    pub(crate) expected_faults: usize,
}
