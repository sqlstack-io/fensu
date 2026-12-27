"""Hand one custom-rule host response to the public rule-testing harness."""

from __future__ import annotations

import json
import os
from collections.abc import Mapping
from pathlib import Path

from fensu.rules.testing.constants import HARNESS_RESPONSE_ENVIRONMENT_VARIABLE


def record_harness_response(*, response: Mapping[str, object]) -> None:
    """Copy the response to the harness-owned file when `evaluate_rule` started the check."""

    destination: str | None = os.environ.get(HARNESS_RESPONSE_ENVIRONMENT_VARIABLE)
    if destination:
        Path(destination).write_text(json.dumps(response, sort_keys=True), encoding="utf-8")
