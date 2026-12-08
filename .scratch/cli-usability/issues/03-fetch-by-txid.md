Status: ready-for-agent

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
