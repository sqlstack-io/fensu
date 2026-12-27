"""Custom rules on Rust and Svelte targets exercised through the public harness."""

from __future__ import annotations

from fensu import (
    AnalyzerId,
    Family,
    Fault,
    File,
    RuleContext,
    RustFileFacts,
    WebFileFacts,
    rule,
)


@rule(
    code="XRH001",
    family=Family.CUSTOM,
    slug="rust-declarations",
    message="Rust declaration",
    analyzers=(AnalyzerId.RUST,),
)
def rust_declarations(*, file: File, ctx: RuleContext) -> list[Fault]:
    """Report every Rust declaration the native analyzer found."""

    facts: RustFileFacts | None = ctx.rust.file(file)
    assert facts is not None
    return [
        ctx.fault_at(location=item.location, message=f"Rust {item.kind.value} {item.name}")
        for item in facts.items
    ]


@rule(
    code="XSH001",
    family=Family.CUSTOM,
    slug="svelte-functions",
    message="Svelte function",
    analyzers=(AnalyzerId.SVELTE,),
)
def svelte_functions(*, file: File, ctx: RuleContext) -> list[Fault]:
    """Report every function the native analyzer found in a Svelte component."""

    facts: WebFileFacts | None = ctx.web.file(file)
    assert facts is not None
    assert facts.svelte is not None
    return [
        ctx.fault_at(location=function.location, message=f"Svelte function {function.name}")
        for function in facts.functions
    ]
