"""Custom-rule harness path conventions."""

from fensu.config.types import AnalyzerId

CARGO_MANIFEST_NAME: str = "Cargo.toml"
CURRENT_PATH_PART: str = "."
FALLBACK_RUNTIME_ROOT: str = ".fensu-harness/runtime"
FENSU_EXECUTABLE_NAME: str = "fensu"
HARNESS_CONFIG_NAME: str = "fensu.toml"
HARNESS_RESPONSE_ENVIRONMENT_VARIABLE: str = "FENSU_INTERNAL_RULE_HARNESS_RESPONSE"
HARNESS_RULES_DIRECTORY: str = ".fensu-harness/rules"
HARNESS_TARGET_NAME: str = "harness"
HOSTED_ANALYZER_BY_SUFFIX: tuple[tuple[str, AnalyzerId], ...] = (
    (".rs", AnalyzerId.RUST),
    (".svelte", AnalyzerId.SVELTE),
)
HOSTED_UNSUPPORTED_CONFIG_KEYS: frozenset[str] = frozenset({"rule_exceptions", "rule_ignores"})
LOCAL_SCOPE_NAME_PART: str = "<locals>"
MINIMUM_SOURCE_PATH_PARTS: int = 3
PARENT_PATH_PART: str = ".."
PYTHON_FILE_SUFFIX: str = ".py"
SOURCE_PATH_PART: str = "src"
TEST_PATH_PART: str = "tests"
TOOLING_PATH_PART: str = "scripts"
WINDOWS_EXECUTABLE_SUFFIX: str = ".exe"
WINDOWS_OS_NAME: str = "nt"
WINDOWS_PATH_SEPARATOR: str = "\\"
