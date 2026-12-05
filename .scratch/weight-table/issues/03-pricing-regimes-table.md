Status: done
Blocked by: 01, 02

# Pricing regimes and `pqweight table`

Spec: `../spec.md` ("Spend layout", "Pricing regimes", "Table"). Glossary: Pricing regime, Transaction shape.

## Decisions

- Library type for a Pricing regime: (a) today, (b) PQ signature bytes at 4/6 WU, rounded up once per tx, (c) signatures in a separate pqdata area of 10,000,000 bytes, not counted in 4 M WU. Exact rules are in the spec.
- Transaction shapes: 1-in/1-out, 1-in/2-out, 2-in/2-out. Inputs are depth-1 P2MR leaf spends `[sig, <push pk> OP_CHECKSIG, cb(33)]`. Outputs are 34-byte scriptPubKeys.
- Rows: shape × {ML-DSA-44/65/87, Falcon-512, SLH-DSA-128s/128f, SHRINCS stateful k=1 (548), k=5 (612), stateless (5,777)}. SHRINCS uses `flag || pk` (49) in a 0xC2 leaf. Its sizes are table-only constants that cite `SHRINCS/shrincs-bip` at its 2026-11-30 commit (record the hash).
- Columns per regime: weight, vsize, fee at 10 sat/vB, ratio vs the same shape spent by P2TR key-path today, max txs per block. Under (c), max txs = min(4,000,000 / non-pqdata weight, 10,000,000 / pqdata bytes), and the fee is "not defined".
- `pqweight table` prints markdown with footnotes (1:6 is ajtowns' example; 10 MB is ajtowns' sizing; the 32 WU commitment is left out per sipa's −8 vB; stack element limits; 128f exceeds the SHRINCS leaf's 6,000; 100 kB per-tx pqdata cap). `--json` gives the same data.
- `docs/migration-templates.md` gains a "Transaction shape" section: byte layout of each shape and each regime's rule.

## Acceptance

- Unit tests: one hand-worked row per regime, checked against arithmetic written out in the test. The P2TR key-path 1-in/1-out baseline equals the `p2tr-keypath` Fixture's 396 WU.
- The Second calculation rebuilds every row from `migration-templates.md` only. A CI step compares it with `pqweight table --json`: 0 mismatches.

## Comments

Done 2026-12-04 (uncommitted at session end).

- Baseline: the `p2tr-keypath` Fixture pays to a 22-byte P2WPKH output, so the 34-byte-output baseline is 444 WU, not 396. Decided: test asserts 444 = Oracle 396 + 4 × 12.
- Regime (c): the whole signature item (signature plus its 3-byte length prefix) leaves the witness; pqdata bytes count the signature only. Decided this session, written in `migration-templates.md`. **Reversed 2026-12-05:** the prefix was dropped from both counts; pqdata bytes now count the whole item (prefix + signature), since sipa's styled witness keeps the witness encoding. Only change in the table: SHRINCS stateless 1-in/2-out 1,731 → 1,730 per block.
- SHRINCS: `SHRINCS/shrincs-bip` at `ab78e53e09736576adc53a76a0e6aa0efbc8b6b7` (2026-11-30). Stateful = 532 + 16k for k ≤ 8 (leaf index grows past k = 8); 548/612/5,777 reproduce from its formulas; 0xC2 leaf limit 6,000.
- Library: `table()`, `TableRow::cost(PricingRegime)`, `RegimeCost`, `TABLE_FEE_RATE` (integer 10), `PQDATA_AREA_BYTES`. Reuses `MAX_BLOCK_WEIGHT`.
- Ratio is weight ÷ baseline in hundredths, rounded half up (integer math, so the Python check reproduces it exactly). Under (c) it uses the non-pqdata weight.
- Second calculation: `--table` mode, separate CI step. 27 rows, 0 mismatches; a mutated SHRINCS size was caught (3 mismatches).
- Review: fixed a wrong sum in the doc's baseline line (4 × 104 → 4 × 94), a misplaced footnote marker, duplicated `RegimeCost` construction, a local copy of the block weight limit, escaped-string JSON (now raw strings like the rest), and added a `ratio()` unit test. Left alone: signer display names live in the library (SHRINCS rows have no CLI enum), extra JSON fields, footnote 6.
- Open items closed 2026-12-04: Signer is now a glossary term in CONTEXT.md; FIPS 204/205 tables read directly (ticket 02 Comments).
