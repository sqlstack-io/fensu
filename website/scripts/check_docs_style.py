"""Enforce user-facing documentation style rules from website/STYLE.md."""

from __future__ import annotations

import re
import sys
from pathlib import Path

DOCS_ROOT = Path(__file__).resolve().parents[1] / "src" / "content" / "docs" / "docs"
MAX_LINES = 450
MAX_CARD_CHARS = 90

HISTORY_PATTERNS: tuple[tuple[re.Pattern[str], str], ...] = (
    (re.compile(r"\bearlier versions?\b", re.I), "earlier version(s)"),
    (re.compile(r"\bearlier releases?\b", re.I), "earlier release(s)"),
    (re.compile(r"\bprevious versions?\b", re.I), "previous version(s)"),
    (re.compile(r"\bpreviously\b", re.I), "previously"),
    (re.compile(r"\bformerly\b", re.I), "formerly"),
    (re.compile(r"\breplaces the former\b", re.I), "replaces the former"),
    (re.compile(r"\brelease note\b", re.I), "release note"),
    (re.compile(r"\bupgrade note\b", re.I), "upgrade note"),
    (re.compile(r"\bnew in v?\d", re.I), "new in <version>"),
    (re.compile(r"\badded in v?\d", re.I), "added in <version>"),
    (re.compile(r"\bintroduced in v?\d", re.I), "introduced in <version>"),
    (re.compile(r"\blegacy\b", re.I), "legacy"),
)

CARD_RE = re.compile(r"<Card\b[^>]*>(.*?)</Card>", re.S)


def check_file(path: Path) -> list[str]:
    text = path.read_text(encoding="utf-8")
    lines = text.splitlines()
    rel = path.relative_to(DOCS_ROOT).as_posix()
    errors: list[str] = []

    if len(lines) > MAX_LINES:
        errors.append(
            f"{rel}: {len(lines)} lines exceeds the {MAX_LINES}-line limit (split or condense)"
        )

    in_fence = False
    for line_no, line in enumerate(lines, start=1):
        stripped = line.lstrip()
        if stripped.startswith(("```", "~~~")):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        for pattern, label in HISTORY_PATTERNS:
            if pattern.search(line):
                errors.append(
                    f"{rel}:{line_no}: version-history or legacy phrasing ({label!r}); "
                    "describe current behavior instead"
                )

    for match in CARD_RE.finditer(text):
        body = " ".join(match.group(1).split())
        if len(body) > MAX_CARD_CHARS:
            line_no = text[: match.start()].count("\n") + 1
            errors.append(
                f"{rel}:{line_no}: <Card> description is {len(body)} chars (max {MAX_CARD_CHARS})"
            )

    return errors


def main() -> int:
    files = sorted(DOCS_ROOT.rglob("*.mdx"))
    errors: list[str] = []
    for path in files:
        errors.extend(check_file(path))

    for error in errors:
        print(error)
    print(f"Checked {len(files)} docs pages: {len(errors)} style issues")
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
