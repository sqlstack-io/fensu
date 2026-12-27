"""Test case types for Rust and Svelte rule cases."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Any

from fensu import RuleCase


@dataclass(frozen=True)
class HostedRuleTestCase:
    """A Rust or Svelte rule case and the faults its native analyzer must produce."""

    description: str
    rule: Any
    rule_case: RuleCase
    expected_lines: tuple[int, ...]
    expected_messages: tuple[str, ...]
