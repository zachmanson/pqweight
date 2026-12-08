Status: ready-for-agent

# CLI usability for people with a txid

Grilled 2026-12-07. Tickets in `issues/`, in order 01 → 04.

## Goal

Someone who has never seen pqweight, holding a txid or nothing at all, gets a useful answer with no reading: how much heavier and pricier their transaction would be with post-quantum signatures.

## Decisions

### Front door: `pqweight <txid-or-hex>`

- A bare positional argument runs the comparison. A 64-hex-char argument is a txid. Anything else is raw hex. These can't collide: no valid raw transaction is 32 bytes.
- Comparison: one row per Parameter set (the 6 `--scheme` accepts), under today's rules only. Columns: weight, vsize, × today's weight, fee. A closing line points to `pqweight table` for the hypothetical Pricing regimes. Regimes stay out of the front door so a stranger doesn't read hypotheticals as proposals.
- Fee column: a fetched tx defaults to its Paid fee rate, labelled as coming from the explorer and unverified. `--fee-rate` overrides it. Hex input gets no fee column unless `--fee-rate` is given.
- `--scheme X` prints exactly `migrate --scheme X`'s output. `--json` is an error that points to `migrate --json`. No new JSON shape until someone asks for one.
- Partially mapped tx: one plain line ("no post-quantum total: N of M inputs unmapped (reasons)"), the existing Unmapped notes, then per-scheme Added weight of the mapped inputs only, labelled as such, with no fee column (a fee for part of a tx means nothing).
- SHRINCS Signers are left out: `migrate()` takes a `ParameterSet` only. Add them later if wanted; that's a core change.

### Fetching

- Any `<hex>` argument (bare form, `weight`, `migrate`) can also be a txid, resolved in one shared place. `--json-lines` batch input stays hex-only, so batches don't hammer the API.
- Default source: mainnet mempool.space REST API. `--api <base-url>` or the env var `PQWEIGHT_API` overrides it (self-hosted mempool, testnet/signet, a local stub in tests). The flag beats the env var.
- Checks: recompute the txid from the fetched bytes. A mismatch is a hard error. The witness isn't covered by the txid, so the output says where the data came from and that only the txid was checked, not the witness. See Fetched transaction and Paid fee rate in `CONTEXT.md`.
- Help says in one line that fetching reveals the txid to the server.
- HTTP: `ureq` with rustls, blocking. One GET per run needs no async runtime (reqwest blocking still pulls in tokio), and rustls avoids OpenSSL on Windows. Network code lives in `pqweight-cli` only; the `pqweight` library stays I/O-free.
- Tests never touch the network: point `--api` at a local stub server.

### Other commands

- `table`: terminal-aligned output by default (the same `aligned()` style the other commands use), `--markdown` for today's output. Not TTY detection: a pasted command must print the same thing for everyone.
- No args: front-door help on stdout (one sentence on what pqweight does, `pqweight <txid>` as the first example, the command list, the privacy line), exit nonzero. `--help` / `-h`: same text, exit 0.
- Kept as is: hex input, `weight` (not merged into `migrate`), and every existing JSON shape.
