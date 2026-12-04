Status: ready-for-agent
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
