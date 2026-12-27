"""Evaluate one Rust or Svelte rule case through the native Fensu command."""

from __future__ import annotations

import inspect
import json
import math
import os
import shutil
import subprocess
import sys
from collections.abc import Mapping
from pathlib import Path
from typing import cast

from fensu.config.models import Config
from fensu.config.types import AnalyzerId
from fensu.rules.authoring.models import Fault, RuleSpec
from fensu.rules.testing.constants import (
    CARGO_MANIFEST_NAME,
    FENSU_EXECUTABLE_NAME,
    HARNESS_CONFIG_NAME,
    HARNESS_RESPONSE_ENVIRONMENT_VARIABLE,
    HARNESS_RULES_DIRECTORY,
    HARNESS_TARGET_NAME,
    LOCAL_SCOPE_NAME_PART,
    WINDOWS_EXECUTABLE_SUFFIX,
    WINDOWS_OS_NAME,
)
from fensu.rules.testing.exceptions import RuleHarnessError
from fensu.rules.testing.models import RuleCase, RuleResult

_SUCCESS_EXIT_CODES: frozenset[int] = frozenset({0, 1})


def evaluate_hosted_rule(
    *,
    rule: RuleSpec,
    test_case: RuleCase,
    config: Config,
    analyzer: AnalyzerId,
    rule_options: Mapping[str, object] | None,
    directory: Path,
) -> RuleResult:
    """Run `fensu check` on a synthetic repository and return the rule's own findings."""

    repo_root: Path = directory / "repository"
    response_path: Path = directory / "response.json"
    if analyzer is AnalyzerId.RUST and not any(
        support.path == CARGO_MANIFEST_NAME for support in test_case.files
    ):
        (repo_root / CARGO_MANIFEST_NAME).write_text(
            '[package]\nname = "fensu-harness"\nversion = "0.1.0"\nedition = "2021"\n\n'
            f"[lib]\npath = {_toml_value(value=test_case.path)}\n",
            encoding="utf-8",
        )
    target: dict[str, object] = {
        "analyzer": analyzer.value,
        "roots": list(config.roots),
        "tests": list(config.tests),
        "tooling": list(config.tooling),
        "rule_paths": [_copy_rule_source(rule=rule, repo_root=repo_root)],
        "select": [rule.code],
        **dict(test_case.config or {}),
    }
    if rule_options is not None:
        target["rule_options"] = {rule.code: dict(rule_options)}
    (repo_root / HARNESS_CONFIG_NAME).write_text(
        f"[targets.{HARNESS_TARGET_NAME}]\n"
        + "".join(
            f"{json.dumps(key)} = {_toml_value(value=value)}\n" for key, value in target.items()
        ),
        encoding="utf-8",
    )
    completed: subprocess.CompletedProcess[str] = subprocess.run(
        [
            _fensu_executable(),
            "check",
            "--target",
            HARNESS_TARGET_NAME,
            "--no-cache",
            "--no-color",
            "--warn",
        ],
        cwd=repo_root,
        env={
            **os.environ,
            "FENSU_PYTHON": sys.executable,
            "PYTHONPATH": os.pathsep.join(str(Path(entry).resolve()) for entry in sys.path),
            HARNESS_RESPONSE_ENVIRONMENT_VARIABLE: str(response_path),
        },
        capture_output=True,
        text=True,
        check=False,
    )
    if completed.returncode not in _SUCCESS_EXIT_CODES or not response_path.is_file():
        raise RuleHarnessError(
            f"fensu check could not evaluate the {analyzer} rule case "
            f"(exit {completed.returncode}):\n{completed.stdout}{completed.stderr}"
        )
    response: dict[str, object] = json.loads(response_path.read_text(encoding="utf-8"))
    payload: object = response.get("payload")
    if response.get("error") is not None or not isinstance(payload, dict):
        raise RuleHarnessError(f"The {analyzer} rule host failed: {response.get('error')}")
    findings: list[dict[str, object]] = cast(
        "list[dict[str, object]]", cast("dict[str, object]", payload)["findings"]
    )
    return RuleResult(
        faults=tuple(
            Fault(
                code=str(finding["code"]),
                path=Path(str(finding["path"])),
                message=str(finding["message"]),
                line=_optional_integer(value=finding.get("line")),
                column=_optional_integer(value=finding.get("column")),
                remediation=_optional_string(value=finding.get("remediation")),
            )
            for finding in findings
        ),
        dependencies=(),
    )


def _copy_rule_source(*, rule: RuleSpec, repo_root: Path) -> str:
    source: str | None = None
    qualified_name: str = str(getattr(rule.check, "__qualname__", ""))
    if rule.check is not None and LOCAL_SCOPE_NAME_PART not in qualified_name:
        source = inspect.getsourcefile(rule.check)
    if source is None:
        raise RuleHarnessError(
            f"Rust and Svelte rule cases load {rule.code} from its source file; "
            "define the rule at module level in a Python file."
        )
    relative_path: str = f"{HARNESS_RULES_DIRECTORY}/{Path(source).name}"
    (repo_root / HARNESS_RULES_DIRECTORY).mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, repo_root / relative_path)
    return relative_path


def _fensu_executable() -> str:
    suffix: str = WINDOWS_EXECUTABLE_SUFFIX if os.name == WINDOWS_OS_NAME else ""
    candidate: Path = Path(sys.executable).with_name(FENSU_EXECUTABLE_NAME + suffix)
    if candidate.is_file():
        return str(candidate)
    found: str | None = shutil.which(FENSU_EXECUTABLE_NAME)
    if found is None:
        raise RuleHarnessError(
            "Rust and Svelte rule cases run the fensu command from the fensu-cli package, "
            "which was not found."
        )
    return found


def _toml_value(*, value: object) -> str:
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, int) or (isinstance(value, float) and math.isfinite(value)):
        return json.dumps(value)
    if isinstance(value, str):
        return json.dumps(value, ensure_ascii=False).replace("\x7f", "\\u007f")
    if isinstance(value, Mapping):
        entries: str = ", ".join(
            f"{json.dumps(str(key))} = {_toml_value(value=item)}" for key, item in value.items()
        )
        return "{" + entries + "}"
    if isinstance(value, list | tuple):
        return "[" + ", ".join(_toml_value(value=item) for item in value) + "]"
    raise RuleHarnessError(f"RuleCase config value cannot be written to fensu.toml: {value!r}.")


def _optional_integer(*, value: object) -> int | None:
    return value if isinstance(value, int) and not isinstance(value, bool) else None


def _optional_string(*, value: object) -> str | None:
    return value if isinstance(value, str) else None
