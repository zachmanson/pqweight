Status: done

# Weight differential over both Coverage samples

## Problem Statement

Today's Weight is checked three ways (our parser, `rust-bitcoin`, the Oracle) on about 20 Fixtures only. Both Coverage samples (3 blocks from September 2026, 10 from April to June 2026, about 67k transactions) are parsed by our code alone. Their bytes are trustworthy, since `parse_block` checks the merkle root and witness commitment, but nothing checks our arithmetic at that scale. Every Added weight figure and the headline ratios are built from per-input **Input weight**, which no Fixture test compares against a second parser at all.

## Solution

A Rust example, `cargo run --example weight-differential -- <blocks file>`, that reads the blocks file `scripts/fetch-blocks.py` writes (one block hex per line), parses every block with both pqweight and `rust-bitcoin`, compares the values below, prints a summary and every mismatch, and exits non-zero on any mismatch that isn't allow-listed. The comparison logic is a module shared with a normal test, so CI exercises it on Fixtures.

## Decisions (grilled 2026-12-09)

1. **What is compared.** Per block: Block weight, and how the block splits into transactions (same count, same bytes per transaction). Per transaction: Weight, stripped size, total size, txid, wtxid. Per input: **Input weight** (from `rust-bitcoin`'s per-input base and total sizes, built independently, not from pqweight's helpers). The Input weight check is the one that matters most: a bug that moves bytes between an input and transaction overhead would pass every whole-transaction check.
2. **Data: both existing Coverage samples, nothing new.** The block hashes are in `docs/coverage/2026-09-sample.md` and `docs/coverage/2026-q2-sample.md`. The hex stays out of the repo. A bigger sample would add download time without adding new transaction shapes.
3. **Zero mismatches.** Each one is investigated and becomes either a fix (with a Fixture that reproduces it) or an allow-list entry with its reason in the code. The same policy as the Second calculation's pay-to-anchor entry.
4. **Example binary, not a CLI command or an ignored test.** Examples may use dev-dependencies, so `rust-bitcoin` stays dev-only (ADR 0001). The output is a report for the coverage docs, which an ignored test only shows with `--nocapture`. Not run in CI against samples (network access, about 30 MB of hex).
5. **CI: Input weight on Fixtures.** Whole-transaction weight is already compared in `tests/fixtures.rs` and `tests/block.rs`. Add the per-input Input weight comparison against `rust-bitcoin` there (transaction and block Fixtures), using the same shared module as the example, so the comparison code never runs only by hand.
6. **No new glossary term.** This is ADR 0001's three-way check at sample scale, minus Core. `rust-bitcoin` is still not an Oracle.

## Acceptance

- [ ] Shared comparison module plus a Fixture test for Input weight, passing in CI.
- [ ] `weight-differential` example, which exits non-zero on a mismatch.
- [ ] Run on both samples. Results recorded in each coverage doc (blocks, transactions, inputs compared, mismatches found and what happened to each), with the commands to reproduce.

## Out of Scope

- Classification: ticket 02 (Prevout check).
- Migrated weight: the Second calculation already covers it.

## Comments

### 2026-12-09: implemented

- Shared module `crates/pqweight/tests/differential/mod.rs` (measure each side into one struct, then compare). Used by `tests/fixtures.rs`, `tests/block.rs` and `examples/weight-differential.rs` (via `#[path]`).
- rust-bitcoin's Input weight is `3 x base_size + total_size` in a segwit-serialized transaction and `4 x base_size` in a legacy one: `TxIn::total_size` counts one byte for an empty witness even when no witness is serialized. This isn't an allow-list entry, it's how the bytes are serialized.
- **wtxid is not compared.** pqweight has no public wtxid, and a wtxid is the double SHA-256 of the full bytes, which the per-transaction same-bytes check already compares. Both sides also check the witness commitment, which is built from wtxids.
- **No allow-list yet.** Both samples gave 0 mismatches, so no allow-list was written (no speculative code). The first mismatch that turns out to be a real disagreement rather than a bug adds one to the example, with its reason.
- Results: September 3 blocks / 14,692 tx / 25,156 inputs; Q2 10 blocks / 42,147 tx / 69,810 inputs; 0 mismatches. The ticket's "about 67k transactions" was really about 57k transactions (95k inputs).
