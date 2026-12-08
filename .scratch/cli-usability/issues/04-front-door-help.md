Status: ready-for-agent

# No-args front door and `--help`

Spec: `../spec.md` ("Other commands"). Blocked by: 03 (help describes txids and the privacy line).

## Work

- No args: help to stdout, exit nonzero. `--help` / `-h`: same text, exit 0.
- Text: one sentence on what pqweight does; `pqweight <txid>` as the first example; `pqweight <hex>`; the command list (the current usage lines); one line saying a txid fetch reveals the txid to the API server, and `--api` / `PQWEIGHT_API` to use your own.
- Unknown subcommand or bad flags keep the short usage error on stderr.
- README: lead with `pqweight <txid>`.

## Acceptance

- CLI tests for no args (stdout, nonzero), `--help` and `-h` (exit 0, same text).

## Notes from 02

- `pqweight < tx.hex` (no args at all) prints usage, while `pqweight --fee-rate 10 < tx.hex` reads stdin. That follows this ticket's "no args: help", but the usage line `pqweight [--scheme <scheme>] [--fee-rate <rate>] [<hex>]` suggests stdin alone works. Say so in the help text, or decide it differently.
- A mistyped subcommand is read as a transaction: `pqweight wieght` gives "invalid hex at position 0", and `pqweight wieght <hex>` gives the full usage. The same goes for unknown flags (`pqweight --json-lines` gives "invalid hex"). The bullet "Unknown subcommand or bad flags keep the short usage error" is not met today for these cases. Consider "unknown command or invalid hex: <arg>" when the first positional isn't hex.
