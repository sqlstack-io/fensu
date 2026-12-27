"""Integration tests for Rust and Svelte rule cases evaluated through the native CLI."""

from __future__ import annotations

import pytest

from fensu import RuleCase, RuleResult, evaluate_rule
from tests.integration.src.fensu.rules.testing.hosted._test_types import HostedRuleTestCase
from tests.integration.src.fensu.rules.testing.hosted.helpers import (
    rust_declarations,
    svelte_functions,
)


@pytest.mark.parametrize(
    "test_case",
    [
        HostedRuleTestCase(
            description="a custom rule on a Rust target runs over native Rust facts",
            rule=rust_declarations,
            rule_case=RuleCase(
                description="Rust declarations",
                path="src/lib.rs",
                source="pub struct Total;\n\npub fn total() -> u32 { 2 }\n",
                expected_fault_count=2,
            ),
            expected_lines=(1, 3),
            expected_messages=("Rust struct Total", "Rust function total"),
        ),
        HostedRuleTestCase(
            description="a custom rule on a Svelte target runs over native Svelte facts",
            rule=svelte_functions,
            rule_case=RuleCase(
                description="Svelte functions",
                path="src/routes/+page.svelte",
                source=(
                    '<script lang="ts">\n'
                    "  const label: string = 'total';\n"
                    "  function total(): number { return 2; }\n"
                    "</script>\n"
                    "<p>{label} {total()}</p>\n"
                ),
                expected_fault_count=1,
            ),
            expected_lines=(3,),
            expected_messages=("Svelte function total",),
        ),
    ],
    ids=lambda case: case.description,
)
def test_given_rust_or_svelte_case_when_evaluating_rule_then_runs_native_analyzer(
    test_case: HostedRuleTestCase,
) -> None:
    result: RuleResult = evaluate_rule(rule=test_case.rule, test_case=test_case.rule_case)

    assert result.fault_count == test_case.rule_case.expected_fault_count
    assert tuple(fault.line for fault in result.faults) == test_case.expected_lines
    assert tuple(fault.message for fault in result.faults) == test_case.expected_messages
    assert {fault.path.as_posix() for fault in result.faults} == {test_case.rule_case.path}
