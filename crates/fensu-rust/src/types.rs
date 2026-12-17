//! Rust source roles and caller-supplied threshold resolution.

/// Cargo package identity followed by an authored Rust item path.
pub(crate) type RustItemIdentity = Vec<String>;

/// Resolve one threshold by name for one repository-relative path; `None` keeps the policy value.
pub trait ThresholdLookup: std::fmt::Debug {
    fn threshold(&self, name: &str, path: &str) -> Option<usize>;
}

/// The structural role a checked file plays inside its crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    LibraryRoot,
    BinAdapter,
    ModRoot,
    ModuleFile,
    TestHarness,
    TestTypes,
    TestHelpers,
    TestTopic,
}
