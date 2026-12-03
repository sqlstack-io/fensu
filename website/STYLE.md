# Documentation style guide

User-facing documentation under `website/src/content/docs/` documents what a user
does, sees, and must decide. Never leak internal implementation mechanics or
version-history prose into user docs.

## Core rules

- **Task first.** Open each page with two sentences stating what the user does and
  gets, followed by the normal-path command, configuration, or example. Put rare
  caveats in a short list near the end.
- **No internal mechanics.** Omit cache internals, hashing layouts, thread/process
  mechanics, and internal schema details unless the user must act on them (for
  example a `.gitignore` entry or a flag to force a fresh run).
- **No version history.** Describe Fensu as it works today. Never write phrases
  such as "earlier versions", "previously", "formerly", "legacy", "replaces the
  former", or "added in v...". History belongs in `CHANGELOG.md`.
- **Keep concept and CLI pages distinct.** Concept pages own mental models,
  configuration, and workflows; CLI pages own command usage, flags, exit codes,
  and output format. Link between them instead of repeating rules.
- **Edit into shape.** Update the section and table a new fact belongs to and
  remove what is no longer true. Never bolt a paragraph onto the bottom of a page.
- **Keep pages focused.** Target under 450 lines per page. Split pages that mix
  two distinct workflows instead of nesting deeper headings.
- **Use tables for structured facts.** Put options, config keys with defaults,
  rules, and exit codes in tables with concise cells.
- **Keep `<Card>` descriptions scannable.** Keep navigation card descriptions to
  one short phrase of at most 90 characters.
- **Preserve `#anchor` links.** Before renaming or deleting a heading, search
  `website/src/` for references to its anchor and update every caller.

## Automated checks

`website/scripts/check_docs_style.py` enforces page length limits, `<Card>`
description length, and banned version-history phrasing. Run it with:

```bash
cd website && npm run check:style
```

It also runs automatically during `npm test` and website CI.
