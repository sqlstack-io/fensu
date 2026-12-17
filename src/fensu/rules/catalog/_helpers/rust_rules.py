"""First-class Rust rule-pack metadata backed by the structure engine."""

from __future__ import annotations

from fensu.config.constants import RUST_RULE_PACK
from fensu.config.types import AnalyzerId
from fensu.rules.authoring.models import RuleConstraint, RuleOption, RuleSpec
from fensu.rules.authoring.types import ExecutionOwner, Family, RuleKind, Threshold

_OPT_IN_IMPLEMENTATIONS: frozenset[str] = frozenset({"RSL107"})

_IMPLEMENTATION_CODES: tuple[str, ...] = (
    "RSA103",
    "RSH001",
    "RSH002",
    "RSH003",
    "RSH004",
    "RSH005",
    "RSH006",
    "RSH007",
    "RSH008",
    "RSH010",
    "RSH011",
    "RSH012",
    "RSH013",
    "RSH901",
    "RSH902",
    "RSL001",
    "RSL002",
    "RSL101",
    "RSL102",
    "RSL103",
    "RSL104",
    "RSL105",
    "RSL106",
    "RSL107",
    "RSL110",
    "RSL301",
    "RSL302",
    "RSL303",
    "RSL304",
    "RSL305",
    "RSL306",
    "RSL307",
    "RSL901",
    "RSL902",
    "RSN001",
    "RSN002",
    "RSN003",
    "RSN004",
    "RSR001",
    "RSR002",
    "RSR003",
    "RSR004",
    "RSR101",
    "RSR102",
    "RSR103",
    "RSR104",
    "RSR201",
    "RSR202",
    "RSR204",
    "RSR205",
    "RSR301",
    "RSR302",
    "RSR303",
    "RSR304",
    "RSR305",
    "RSR306",
    "RSR307",
    "RSR308",
    "RSR309",
    "RSR310",
    "RSR311",
    "RSR312",
    "RSR401",
    "RSR402",
    "RSR403",
    "RSR404",
    "RSR405",
    "RSR406",
    "RSR502",
    "RSR503",
    "RSR601",
    "RSR602",
    "RSR701",
    "RSR702",
    "RSR703",
    "RSR704",
    "RSR705",
    "RSR706",
    "RSS001",
    "RSS002",
    "RSS003",
    "RSS010",
    "RSS011",
    "RSS012",
    "RSS101",
    "RSS102",
    "RSS110",
    "RSS120",
    "RSS130",
    "RSS131",
    "RSS201",
    "RST001",
    "RST002",
    "RST003",
    "RST004",
    "RST005",
    "RST006",
    "RST007",
    "RST008",
    "RST101",
    "RST102",
    "RST103",
    "RST104",
    "RST105",
    "RST110",
    "RST201",
    "RST202",
    "RST203",
    "RST204",
    "RST301",
    "RST302",
    "RST401",
    "RST402",
    "RST403",
    "RST404",
    "RST405",
    "RST406",
    "RST407",
    "RST408",
    "RST411",
    "RST412",
    "RST413",
    "RST414",
    "RST420",
)

_FAMILIES: dict[str, Family] = {
    "A": Family.ANNOTATIONS,
    "H": Family.HYGIENE,
    "L": Family.LAYERS,
    "N": Family.NAMING,
    "R": Family.ROLES,
    "S": Family.SHAPE,
    "T": Family.TESTS,
}

_OPTIONS: dict[str, tuple[RuleOption[object], ...]] = {
    "RSR311": (
        RuleOption.string_list(
            name="allowed_entries",
            default=(
                "Cargo.toml",
                "build.rs",
                "src/",
                "tests/",
                "benches/",
                "examples/",
                "README*",
                "LICENSE*",
            ),
        ),
    ),
    "RSR601": (RuleOption.integer(name="max_file_lines", default=2000, minimum=1),),
    "RSS010": (RuleOption.integer(name="max_arguments", default=10, minimum=1),),
    "RSS011": (RuleOption.integer(name="max_statements", default=70, minimum=1),),
    "RSS012": (RuleOption.integer(name="max_tuple_arity", default=3, minimum=1),),
    "RSS001": (RuleOption.integer(name="max_statements", default=40, minimum=1),),
    "RSS002": (RuleOption.integer(name="max_distinct_calls", default=20, minimum=1),),
    "RSS003": (RuleOption.integer(name="max_locals", default=20, minimum=1),),
    "RSR301": (RuleOption.integer(name="max_modules", default=10, minimum=1),),
    "RSR302": (RuleOption.integer(name="max_modules", default=20, minimum=1),),
    "RSL301": (RuleOption.string_list(name="forbidden_packages", default=()),),
    "RSL102": (
        RuleOption.string_list(name="packages", default=()),
        RuleOption.string_list(name="restricted_paths", default=("rules",)),
        RuleOption.string(
            name="remediation", default="consume shared fact models instead of parser or AST types"
        ),
    ),
    "RSL304": (RuleOption.string_list(name="crate_names", default=()),),
    "RSL305": (
        RuleOption.string_list(name="domain_paths", default=()),
        RuleOption.string_list(name="role_paths", default=()),
        RuleOption.string_list(name="intentional_layout_paths", default=()),
    ),
}

_MESSAGES: dict[str, str] = {
    "RSR311": "Cargo package directories contain only allowed entries",
    "RSR312": "_helpers/ containers hold a bounded number of buckets",
    "RSR602": "workspace crates stay below the configured code-line limit",
    "RSL106": "embedded file paths are literal and remain inside the including source domain",
    "RSL107": "Rust callers use typed functions instead of kwargs Python entries",
    "RSH002": "non-doc comments are not allowed",
    "RSS012": "tuple types keep a bounded number of positional elements",
    "RSL104": "underscore-prefixed Rust main entries remain inside their owning domain",
    "RSL105": "publicly named Rust main entries have an external consumer",
    "RSL902": "cargo runs, so that Rust analysis can read the workspace",
}

_REMEDIATIONS: dict[str, str] = {
    "RSR311": (
        "Move data into its owning source domain or configure allowed_entries "
        "for justified package entries."
    ),
    "RSR312": (
        "Split the owning module by area or move cohesive groups into their own module or "
        "crate. A bucket is a subdirectory of _helpers/ that holds at least one non-test Rust "
        "module; empty and asset-only directories do not count. Direct modules are limited "
        "separately by FPRSR301."
    ),
    "RSR602": (
        "Split the crate into crates by area. Code lines are the lines of the crate's non-test "
        "Rust sources that hold a token other than a comment; blank lines, comments, and doc "
        "comments do not count, and tests/ targets, inline test trees, and top-level "
        "#[cfg(test)] items are excluded."
    ),
    "RSL106": (
        "Embed an existing file using a literal path within the including source domain; "
        "source-root files cannot embed resources."
    ),
    "RSL107": (
        "Call a typed Rust function directly and keep dictionary unpacking in the Python entry "
        "wrapper. Rust calls and value references to kwargs/PyDict pyfunctions are forbidden. "
        "Macro tokens referencing one and macro_rules defining one fail closed because "
        "their expansions cannot be proved safe. PyO3 wrap_pyfunction! registration is allowed."
    ),
    "RSH002": "Use clear names or move lasting explanation into docs or tests.",
    "RSS012": "Replace the tuple with a named struct whose fields name each position.",
    "RSL104": (
        "Keep private main entry filenames prefixed with '_' and restrict their module visibility "
        "to the owning domain; remove the prefix only when publishing the entry."
    ),
    "RSL105": (
        "Prefix the filename with '_' and restrict its visibility until another domain consumes "
        "it, or keep the public name crate-visible."
    ),
    "RSL902": (
        "Install the Rust toolchain, for example as rust-toolchain.toml pins it, and put cargo "
        "on PATH or set CARGO. fensu check exits 2 until cargo runs."
    ),
}

_THRESHOLDS: dict[str, tuple[Threshold, ...]] = {
    "RSR312": (Threshold.MAX_HELPERS_CONTAINER_BUCKETS,),
    "RSR602": (Threshold.MAX_CRATE_CODE_LINES,),
}

_CONSTRAINTS: dict[str, tuple[RuleConstraint, ...]] = {
    "RSL104": (
        RuleConstraint(
            name="private Rust main entry convention",
            description="Filename and visibility forms for domain-private main entries",
            values=("_*.rs", "pub(super)", "pub(in crate::<domain>)"),
        ),
    ),
    "RSL105": (
        RuleConstraint(
            name="public Rust main entry convention",
            description="Filename and visibility forms for externally consumable main entries",
            values=("*.rs without a leading underscore", "pub(crate)", "pub"),
        ),
    ),
}


def rust_rules() -> tuple[RuleSpec, ...]:
    """Return Rust pack identities for every structure-engine implementation."""

    return tuple(
        RuleSpec(
            code=f"FP{implementation}",
            family=_FAMILIES[implementation[2]],
            slug=f"rust-{implementation.lower()}",
            message=_MESSAGES.get(implementation, "Rust workspace structure policy violation."),
            remediation=_REMEDIATIONS.get(
                implementation,
                "Run fensu check for the diagnostic's rule-specific remediation.",
            ),
            analyzers=(AnalyzerId.RUST,),
            execution_owner=ExecutionOwner.PROJECT,
            kind=RuleKind.PACK,
            pack=RUST_RULE_PACK,
            implementation_code=implementation,
            enabled_by_default=implementation not in _OPT_IN_IMPLEMENTATIONS,
            options=_OPTIONS.get(implementation, ()),
            constraints=_CONSTRAINTS.get(implementation, ()),
            thresholds=_THRESHOLDS.get(implementation, ()),
            configuration_inputs=("ownership_roots",),
        )
        for implementation in _IMPLEMENTATION_CODES
    )
