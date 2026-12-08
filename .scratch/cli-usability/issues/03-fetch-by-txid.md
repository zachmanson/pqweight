Status: resolved

# Fetch by txid, with the txid check and the Paid fee rate

Spec: `../spec.md` ("Fetching"). Blocked by: 02

## Work

- Shared input resolver in `pqweight-cli`: 64 hex chars → fetch `GET {api}/tx/{txid}/hex` and `GET {api}/tx/{txid}` (for fee and weight → Paid fee rate). Otherwise, hex as today. Used by the bare form, `weight` and `migrate`. Not `--json-lines`.
- Recompute the txid from the fetched bytes. Mismatch → error naming the API.
- `ureq` + rustls in `pqweight-cli` only. The API comes from `--api <base-url>`, then `PQWEIGHT_API`, then `https://mempool.space/api`.
- Human output for a Fetched transaction gets a line like: "fetched from <api>; txid checked, witness and fee not verified". `--json` adds equivalent fields only if that doesn't change existing shapes for hex input.
- Bare form: the fee column defaults to the Paid fee rate, labelled with its source. `--fee-rate` overrides it.
- Errors: not found, network failure and non-hex all get one clear line, no panic.

## Acceptance

- Tests run a local stub HTTP server (std `TcpListener` in a thread is enough) and pass `--api`. No test touches the network.
- Stub serves correct bytes → the output equals the hex path plus the source line.
- Stub serves bytes for a different tx → the txid mismatch error.
- Stub serves a changed witness → accepted (documents the limit the source line states).
- 404 → the not-found message.
- Precedence of `--api` over `PQWEIGHT_API`.
- Decide and note whether to check that the explorer's reported weight equals ours (a cheap extra consistency check, not a verification).

## Answer

Done (uncommitted at handoff). Network code is `crates/pqweight-cli/src/fetch.rs`. `read_transaction` in `main.rs` is the one resolver, used by the bare form, `weight` and `migrate`, for an argument or stdin. New library fn `pqweight::txid()`, checked against rust-bitcoin on every Fixture. Tests: `crates/pqweight-cli/tests/fetch.rs`, a stub explorer on localhost.

Decisions (agreed with the user):

- Weight check: yes. The explorer's reported weight must equal the weight of the bytes it served, or it's a hard error. It catches an inconsistent explorer, not a dishonest one.
- Paid fee column: kept as the fraction fee/vsize. The today row is exactly the paid fee, each Parameter set row is paid × its vsize / today's vsize rounded up, and the header is "fee (sat, explorer says paid 9.17 sat/vB)".
- `--json`: stdout is byte-identical to hex input; the source line goes to stderr.
- `--api` with `--json-lines` is an error.
- Source line wording: "witness and fee not verified" only when the Paid fee rate is shown (bare form without `--fee-rate`). Otherwise "witness not verified", since no fee is used.
- `pqweight --scheme X <txid>` is exactly `migrate --scheme X`, so it has no Paid fee default.
- 30 s global timeout per request (ureq has none by default). It isn't tested, since a test would have to wait 30 s.
- ureq 3's default rustls backend uses aws-lc-rs. It builds on Windows MSVC here; switch to ring if CI ever trips on it.

Notes for 04: help needs the privacy line ("fetching reveals the txid to the server"). USAGE already shows `--api` and `<txid-or-hex>`.
