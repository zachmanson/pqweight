Status: resolved

# `table`: aligned by default, `--markdown` for today's output

Spec: `../spec.md` ("Other commands").

## Work

- `pqweight table` prints terminal-aligned columns using `aligned()` (`crates/pqweight-cli/src/main.rs`), with the same footnotes.
- `pqweight table --markdown` prints exactly what `table` prints today. `--json` is unchanged.
- Update the usage string and README examples that show `table` output.

## Acceptance

- CLI test: `table --markdown` matches today's output byte for byte. Capture it before changing anything.
- CLI test: the default output has no `|` table syntax and the columns line up.

## Answer

Done (uncommitted at handoff). `table` prints `table_aligned()`; `table --markdown` prints `table_markdown()`, checked byte for byte against `crates/pqweight-cli/tests/fixtures/table.md` (captured from e81efbb before any edit).

Notes for later tickets:
- `aligned()` now delegates to `aligned_left(rows, indent, text_columns)`, which left-aligns the first N columns. Use it for 02's per-Parameter-set comparison if a text column sits next to the label.
- `.gitattributes` pins `crates/pqweight-cli/tests/fixtures/*.md` to LF: core.autocrlf would otherwise break byte-for-byte golden tests on checkout. Put any new golden CLI output there.
- Footnotes in the aligned output keep their markdown backticks (same text as `--markdown`); left as is on purpose.
