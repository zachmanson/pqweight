Status: done

# Prevout check: classification against the spent output

Blocked by: 01 (reuses its block loading)

## Problem Statement

`classify()` reads only the spending side, and the Second calculation takes its Baseline spend type from pqweight, so nothing checks the classification independently. Some spends really are ambiguous from the spending side. For example, a single 64-byte witness item is a P2TR key-path spend, but it is also a valid P2WSH spend of a 64-byte witnessScript. Only the output being spent settles it, and pqweight never sees that output.

## Solution

A **Prevout check** (glossary term). For each non-coinbase input in both Coverage samples:

1. **Outer type.** The type of the spent scriptPubKey, worked out from its bytes, must be one that the input's Baseline spend type or Unmapped reason allows (table below).
2. **Commitment.** Whatever the spend reveals must hash to the spent output's commitment. This checks the explorer's bytes instead of trusting them, and it also covers the inner part of P2SH-wrapped spends, which the outer type alone can't tell apart.

Two pieces:
- `scripts/fetch-prevouts.py`: download only, stdlib, same pattern as `fetch-blocks.py`. Uses mempool.space `GET /block/:hash/txs/:start` (25 transactions per page, with prevouts, about 2,700 requests for both samples) and writes the scriptPubKey hex of every input's prevout to a local file outside the repo. It does **not** store the explorer's `scriptpubkey_type` label.
- `cargo run --example prevout-check -- <blocks file> <prevouts file>`: classifies with `pqweight::migrate`, checks with `rust-bitcoin` (its script predicates, hashes, and taproot tweak are independent of our own `sha2` code), prints a summary by spend type and every mismatch, and exits non-zero on any mismatch that isn't allow-listed. The logic is a module shared with a test.

## Decisions (grilled 2026-12-09)

1. **Outer type plus commitments**, not the explorer's label alone. Full script validation is out (that is a node's job).
2. **Bytes, not labels.** The outer type comes from the scriptPubKey bytes via `rust-bitcoin` predicates (or byte matching where it has none, e.g. pay-to-anchor `51024e73`). The explorer's `scriptpubkey_type` is never stored or read.
3. **Data source: mempool.space block pages.** Per-transaction fetches (about 67k) run into rate limits, and a pruned mainnet node is far too heavy for one check. A wrong or tampered prevout fails the commitment check for every type except those marked "type only" below.
4. **Zero mismatches**, same policy as ticket 01: a fix with a Fixture, or an allow-list entry with its reason.
5. **Example binary**, for the same reasons as ticket 01: `rust-bitcoin` stays a dev-dependency (ADR 0001).
6. **CI on Fixtures.** Each transaction Fixture records the scriptPubKey of every output it spends. Regtest Fixtures get it from `record-fixtures.ps1` (Core `getrawtransaction <txid> 2` includes `prevout`). Mainnet Fixtures (block 170, `*-mainnet`, and any others not recorded on regtest) are filled in once from the explorer, and their commitment check is what verifies them. A test runs the shared Prevout check module over every Fixture.
7. **Unmapped reasons are checked too.** A *P2WSH non-multisig* that actually spends a `v0_p2wpkh` output would be a misfiled P2WPKH, the same kind of bug ticket 04 found.
8. **Coinbase inputs** have no prevout. They are skipped and counted separately.

## Allowed outputs and commitment per spend type

| Baseline spend type / Unmapped reason | Spent output must be | Commitment checked |
|---|---|---|
| P2WPKH | P2WPKH | HASH160(witness pubkey) = program |
| P2SH-P2WPKH | P2SH | HASH160(redeem script) = script hash, and HASH160(witness pubkey) = the redeem script's 20-byte program |
| P2PKH | P2PKH | HASH160(scriptSig pubkey) = key hash |
| P2WSH multisig, P2WSH contract | P2WSH | SHA256(witnessScript) = program |
| P2SH-P2WSH multisig, P2SH-P2WSH contract | P2SH | HASH160(redeem script) = script hash, and SHA256(witnessScript) = the redeem script's 32-byte program |
| P2SH multisig | P2SH | HASH160(redeem script) = script hash |
| P2TR key-path | P2TR | type only (a key-path spend reveals no key) |
| P2TR script-path single-key, multi-key | P2TR | output key = internal key tweaked with the Merkle root built from the leaf and control block path, parity matching the control block |
| Pay-to-anchor | pay-to-anchor, or a bare script that leaves true on an empty stack (`OP_TRUE`, `OP_1` to `OP_16`) | type only |
| Unmapped: P2TR script-path | P2TR | as script-path above, when the control block and leaf parse; otherwise type only |
| Unmapped: P2TR key-path annex | P2TR | type only |
| Unmapped: P2WSH non-multisig | P2WSH | SHA256(last witness item) = program |
| Unmapped: P2SH-wrapped segwit non-multisig | P2SH | HASH160(redeem script) = script hash |
| Unmapped: P2SH non-multisig | P2SH | HASH160(last push) = script hash |
| Unmapped: P2PK | P2PK | type only (the spend reveals only a signature) |
| Unmapped: bare multisig | bare multisig | type only |
| Unmapped: legacy other | any non-segwit output (a segwit output can't be spent with a non-empty scriptSig) | none |
| Unmapped: unknown | any | none, reported as a breakdown by output type |

The last two rows were not grilled explicitly. They follow from those reasons naming only a shape ("names what was seen"). Revisit if the sample shows something surprising.

## Acceptance

- [x] Fixtures carry their prevout scriptPubKeys. Shared module plus a Fixture test passing in CI.
- [x] `scripts/fetch-prevouts.py` (not tested, not in CI, like `fetch-blocks.py`).
- [x] `prevout-check` example, which exits non-zero on a mismatch.
- [x] Run on both samples. Results recorded in each coverage doc: inputs checked by spend type, how many got a commitment check vs type only, mismatches found and what happened to each, and the commands to reproduce.

## Out of Scope

- Verifying signatures or P2TR key-path spends beyond the output type.
- Changing `classify()` to use prevouts: pqweight keeps reading the spending side only. This ticket checks it; it doesn't replace it. If the check finds misclassifications, they are fixed in `classify()`.

## Comments

### 2026-12-10: implemented

- Shared module `crates/pqweight/tests/prevout/mod.rs`: one `Row` per line of the table above (label, allowed outputs, commitment rule). `check_transaction` / `check_block` take each transaction's prevouts. Used by `tests/prevout_check.rs` and `examples/prevout-check.rs` (via `#[path]`).
- **Fixture prevouts.** Regtest chains are thrown away after recording, so every regtest Fixture and the regtest block Fixture were **re-recorded** with prevouts (`gettransaction ... verbose` for transaction Fixtures, which works without broadcasting so it covers the annex Fixture too; `getblock <hash> 3` for the block). All Oracle weights came out the same except `p2wpkh` (436 to 437: the old signature was a rare 70-byte one) and `many-outputs` (different coins picked). About 20 hand-derived numbers in `tests/aggregate.rs`, `tests/migrate.rs`, `pqweight-cli/tests/cli.rs` and `fetch.rs` moved by that 1 WU; the fee-rounding test now uses 1.25 sat/vB, since at 1.5 the new vsize 110 rounds exactly and no longer shows the undercount. Mainnet Fixtures (and block 170) got prevouts once from mempool.space `/api/tx/:txid`.
- **A missing prevout is an error**, not a silent skip: a non-coinbase input with `null`, or a coinbase input with a prevout, fails `check_transaction`.
- **The example matches prevouts to blocks by the hash pqweight computes and checks every txid**, so a prevouts file for another block or out of order fails loudly rather than producing mismatches.
- **No allow-list.** Both samples gave 0 mismatches (same policy as ticket 01: the first real disagreement adds one, with its reason).
- Results: September 25,153 inputs (20,909 commitment-checked, 4,244 type only: P2TR key-path and pay-to-anchor); Q2 69,800 (63,219 / 6,581, all 19 Unmapped P2TR script-path inputs commitment-checked). Unmapped rows with no Fixture or sample input (P2WSH non-multisig, P2SH-wrapped segwit non-multisig, legacy other, unknown, pay-to-anchor) are covered by synthetic tests.

