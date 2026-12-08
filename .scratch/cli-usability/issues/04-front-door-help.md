Status: resolved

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

## Answer

Done (uncommitted at handoff; 03 was committed first as c1e2ece). Help text is `help()` in `crates/pqweight-cli/src/main.rs`; tests at the end of `crates/pqweight-cli/tests/cli.rs`.

Decisions (agreed with the user):

- `pqweight < tx.hex` (no args) still prints the help. `-` means stdin instead: `pqweight - < tx.hex`, shown in the help. `-` works wherever stdin is read (`weight`, `migrate`, `aggregate`, `split-blocks`, `--json-lines`), not for `move-cost`, which needs a snapshot file.
- `--help` / `-h` count only as the first argument. `pqweight weight --help` is "unknown flag --help".
- Any leftover argument starting with `-` (other than `-`) is "unknown flag X" plus usage, in every command.
- A front-door word (a letter, then only letters and `-`, not all hex digits) is "unknown command X" plus usage, checked before `--json`. Words made only of hex letters (`face`, `add`) are still read as hex and get the hex or parse error; real transaction hex always has digits.

## Review of 02-04 (2026-12-08, against fdbca2d~1)

fmt + clippy clean. All six fixed test-first in the 04 session:

1. Important: the explorer's `fee` is never bounds-checked. A huge fee panics in `FeeColumn::fee` (`expect`) and overflows `ratio` (`part * 100`). Fix in `fetch::fetch`: reject fee > MAX_MONEY (2.1e15 sat) with "{api} reports an impossible fee". Stub-server test.
2. Nit: `is_command_like` only allows letters and `-`, so `move_cost`, `migrate2`, `ml-dsa-44` (forgot `--scheme`) give "invalid hex". Widen it: a letter first, then letters/digits/`_`/`-`, not all hex.
3. Nit: a flag before the command name (`pqweight --api X weight <txid>`) says "unknown command weight". If the word is a known command, say "put flags after the command".
4. Nit: `--api ""` is accepted (empty `PQWEIGHT_API` is ignored). Reject it in `take_api_arg`.
5. Nit: every 404 says "transaction not found at {api}"; a base URL missing `/api` looks like a bad txid. Add "(is {api} a mempool/esplora API base?)".
6. Nit: help + README show `pqweight - < tx.hex`, which PowerShell can't do. Add `Get-Content tx.hex | pqweight -`.
