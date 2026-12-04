Status: ready-for-agent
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
