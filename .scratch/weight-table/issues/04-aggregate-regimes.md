Status: done
Blocked by: 03

# `aggregate` per Pricing regime

Spec: `../spec.md`. Turns the mainnet "~8x" into a figure per regime over real blocks.

## Decisions

- `aggregate` reports migrated totals under regimes (a), (b), (c), using the library regime type from ticket 03. Each template already knows which migrated bytes are PQ signatures. For multisig and contract templates, every PQ signature counts.
- Under (c): report non-pqdata weight and pqdata bytes separately, plus blocks needed = max(weight / 4 M, pqdata / 10 MB). No fee.
- All-or-nothing migrated totals are unchanged (Fully mapped only).

## Acceptance

- Unit tests on a 1-input and a multisig transaction per regime.
- The Second calculation checks the per-regime numbers on the Fixtures and the September sample.
- Rerun both Coverage samples and add a per-regime section to each report.

## Open at implementation time

- Whether the human output shows all three regimes by default or behind a flag. Decide by how wide the table gets.

## Comments

Done 2026-12-04 (uncommitted at session end; base 92171d3, which is ticket 03's commit).

- Library: `Migration::regime_weight(regime) -> Option<RegimeWeight>` (weight, vsize, pqdata bytes; `None` unless fully mapped). The (b)/(c) rules live once, in `table::regime_weight`, shared by `TableRow::cost` and `Migration`. `PricingRegime::has_fee()`. `AggregateResult.regimes: Option<[RegimeTotals; 3]>`, summed per transaction (vsize and fee rounded per tx), `None` when nothing is fully mapped.
- Signature count per template is `migrated_signatures` in `migration.rs`: 1 for single-key templates, m for multisig, one per strict-DER stack item for contracts. Under (c) the item count is re-encoded (only matters past 252 items, unreachable in practice).
- Open question decided: the human regime table shows by default (6 columns, about 70 wide). `migrate --json` also gained per-transaction `regimes`, so the Second calculation can check each transaction and `jq` can find which ones drive a total.
- `blocks_needed` in `aggregate --json` is exact (hundred-millionths of a block); the human table rounds to 0.1.
- Second calculation: rebuilds (b)/(c) per transaction by finding the signature items it wrote, and checks the summed totals against `aggregate --json --fee-rate 10`. 0 mismatches on Fixtures, September and Q2, all six sets. First sample run found 12,282 mismatches, all a Python bug (gave all-legacy no-op transactions a witness section under (c)); the Fixtures miss that case because pay-to-anchor has no Fixture. Rust test `legacy_spend_with_no_signature_costs_the_same_under_every_regime` pins it. A mutation (single-signature templates report 0 signatures) gave 54 mismatches.
- Reports: "Pricing regimes (2026-12-04)" in both. "× today" = blocks needed ÷ the same transactions' blocks today. ML-DSA-44 September: 8.23× / 6.63× / 3.43×. SLH-DSA under (c) is bound by the pqdata area.
- Review: fixed a missing 100 kB pqdata cap note (spec asked for a footnote; on real blocks 16 to 39% of pqdata is in transactions over the cap, now tabled in both reports), added a contract regime test, `has_fee()`, renamed `SignatureBytes` to `PqSignatures { bytes, witness_bytes }`, simplified `migrate_json`. Left alone: `migrated_signatures` repeats `migrated_witness_size`'s match (drift risk, bigger refactor than this ticket); regime labels listed in several CLI places; `blocks_needed` lives in the CLI; the Python fee check uses an integer rate.
- Open: the cap is noted, not modelled. Splitting over-cap transactions would make (c) worse; modelling it needs a splitting rule nobody has proposed.
