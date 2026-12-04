Status: done (2026-12-04, tickets 01-04)

# PQ weight/fee table and the gaps it exposed

Grilled 2026-12-04 after an audit of the sizes and layouts pqweight uses. Tickets in `issues/`.

## Outcome

- `pqweight table [--json]` prints every Transaction shape × Signer × Pricing regime. `aggregate` and `migrate --json` report totals per regime. The Second calculation checks both in CI.
- Headline, ML-DSA-44, September sample, blocks needed ÷ today: 8.23× (a), 6.63× (b), 3.43× (c).
- Every fixed size reproduced against FIPS 204 Table 2 and FIPS 205 Table 2, read directly. SHRINCS sizes reproduce from the draft BIP at `ab78e53`.
- Left open on purpose:
  - ajtowns' 100 kB per-tx pqdata cap is noted, not modelled. 16-39% of real pqdata sits over it; any model would need a splitting rule nobody has proposed, and the cap only makes (c) worse.
  - SHRINCS stays table-only.
  - SLH-DSA-128f fits no PQ leaf spec that exists.
  - `migrated_signatures` repeats `migrated_witness_size`'s match. A comment links the two, and the Second calculation catches drift.

## Goal

Two things:

1. A weight/fee table: what one typical transaction weighs and costs per PQ parameter set, under today's rules and under hypothetical pricing regimes.
2. Update pqweight for what the audit found missing or wrong in general, not only what the table needs.

## Ground rule

No source, author or earlier decision of ours is authoritative. Every size and layout is justified by a primary spec at a stated version, and every number is reproduced before it is cited. When a source's numbers don't reproduce, raise it as a question, not a correction.

## Decisions

### Sources and parameter sets

- Fixed-size sets ML-DSA-65 (1,952 / 3,309), ML-DSA-87 (2,592 / 4,627) and SLH-DSA-128f (32 / 17,088) join `ParameterSet`, so every command gets them (FIPS 204 Table 2, FIPS 205 Table 2).
- SHRINCS rows are table-only: its signature size depends on k, which does not fit `ParameterSet`. Sizes come from the draft BIP (`SHRINCS/shrincs-bip`, `SHRINCS.md`, last commit 2026-11-30), not jonasnick's 2025 announcement formula, because it is the newest primary spec. pk 48 bytes pushed as `flag || pk` (49) in a 0xC2 leaf per `leaf-version-0xC2.mediawiki`. Rows: stateful k=1 (548), stateful k=5 (612), stateless (5,777). Cite the BIP commit, since the draft moves.
- Falcon-512 stays padded 666; fix the code comment that calls 666 `CRYPTO_BYTES` (it's the padded `sbytelen`; PQClean unpadded max is 752).

### Spend layout

- BIP 360 (0.12.1) makes depth-zero script trees anyone-can-spend since 0.12.0 (2026-06-18). The cheapest valid P2MR spend is depth 1: control block 33 bytes (control byte + one 32-byte sibling).
- The existing P2TR script-path template maps depth-0 leaves to a 1-byte control block, which is anyone-can-spend under the current BIP. That's a bug; ticket 01 fixes it.
- Table rows spend a depth-1 P2MR leaf: `[sig, <push pk> OP_CHECKSIG, cb(33)]`. Plain key push for every scheme except SHRINCS (no BIP defines a flag byte for the others).
- `migrate`'s `[sig, pk]` key-path templates stay as they are, labelled in ADR 0002 and the reports as a lower bound: the smallest any hash-committed PQ output could be. No BIP specifies that layout. Switching only P2TR key-path to P2MR would mix two assumptions in one aggregate.
- Outputs: 34-byte scriptPubKey (P2MR `OP_2 <32>` is the same size as P2TR).
- Every PQ signature exceeds tapscript's 520-byte stack element limit, and SLH-DSA-128f (17,088) also exceeds the SHRINCS leaf BIP's 6,000. The table footnotes that every row assumes a leaf version whose limits admit these sizes, and that 128f fits no PQ leaf spec that exists.

### Pricing regimes

- **(a) Today:** segwit Weight.
- **(b) 1:6 signature bytes:** each PQ signature byte weighs 4/6 WU. The length prefix and the pk stay at 1 WU. Round up once per transaction (sipa allows per-txin or per-tx). This is ajtowns' hypothetical example, not a proposal, and is labelled so. The 32 WU per-input witness-style commitment is left out, with a footnote citing sipa's −8 vB offset.
- **(c) pqdata area:** signatures move to a separate area. The pk stays in the witness (ajtowns). The pqdata area does not count toward 4 M WU. Max txs per block = min(4,000,000 / non-pqdata weight, 10,000,000 / pqdata bytes). 10 MB is labelled "ajtowns' sizing", not a proposal. The fee is "not defined": no proposal prices pqdata. Footnote ajtowns' 100 kB per-tx pqdata cap.

### Table

- Transaction shapes: 1-in/1-out, 1-in/2-out, 2-in/2-out.
- Columns per regime: weight, vsize, fee at 10 sat/vB (one stated rate), ratio vs the same shape spent by P2TR key-path today, max txs per block.
- `pqweight table` prints markdown, plus `--json`. Code in a library module with unit tests.
- Checked by the Second calculation: Python rebuilds every row from a new "Transaction shape" section in `docs/migration-templates.md`, and CI compares it with `pqweight table --json`.

## Tickets

1. `01-p2mr-depth-one.md`: depth-zero fix, ADR 0002 lower-bound label, rerun both samples.
2. `02-more-parameter-sets.md`: ML-DSA-65/87, SLH-DSA-128f, Falcon comment.
3. `03-pricing-regimes-table.md`: Pricing regime type, `pqweight table`, Second calculation check.
4. `04-aggregate-regimes.md`: `aggregate` per regime, rerun on both samples.

Order: 01 first (it's a bug), then 02, 03, 04.

## Out of scope

- SHRINCS in `migrate`/`aggregate` (k-dependent size).
- Pricing the pqdata area (no proposal does).
- Large consolidation shapes (the 1-in vs 2-in difference already shows per-input cost).
- Conduition's transaction "extensions" weighting: no cost function is specified yet.
