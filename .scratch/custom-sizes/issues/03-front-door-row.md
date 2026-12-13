Status: done
Blocked by: 02

# Front door: a seventh row for custom sizes

Spec: `.scratch/custom-sizes/spec.md` (decision 6).

## What

- `pqweight <txid-or-hex> --sig-bytes N --pk-bytes M` prints the usual 6-row comparison plus a row `custom (N B sig, M B pk)` after the built-in ones. Same columns, same fee rules (Paid fee rate default for a fetched tx, `--fee-rate` override, no fee column for hex without `--fee-rate`).
- Partially mapped: the custom row joins the per-scheme Added weight list.
- `--scheme` with the custom flags is an error, as on `migrate`. `--json` stays an error.
- The custom Assumptions line is printed once, below the table.
- README: a short section on the flags. It explains what `--pk-bytes` means (as pushed) and gives one example (e.g. SHRINCS stateful k=1 as `--sig-bytes 548 --pk-bytes 49`).

## Acceptance

- [x] CLI test: fully mapped hex with custom sizes, 7 rows, and the custom row matches ticket 02's `migrate` weight for the same sizes.
- [x] CLI test: partially mapped hex, with the custom row in the Added weight list.
- [x] CLI test: fetched tx (local stub) with the custom row having a fee.
- [x] Front-door help mentions the flags.

## Comments

2026-12-13, done. Decided in session, beyond the text above:
- Nothing mapped (e.g. P2PK): no custom row and no user-supplied Assumptions line, because no number in the output uses the sizes. Locked in by `bare_hex_with_custom_sizes_and_no_mapped_input_states_no_user_supplied_sizes`.
- The Assumptions section goes between the table (or the Added weight list) and the `pqweight table` pointer, in `migrate`'s `assumptions` / `  - ...` format.
- README: also brought ticket 02's leftovers up to date (usage block lists the pair, the `migrate --json` example has `"scheme"` and `"signature_sizes"`, `--json-lines` example starts `{"line":1,"scheme":...}`).
- Left alone from review: front-door `--json` with the pair still hints `migrate --json --scheme <scheme>` (cosmetic, still right). The `custom` label / `"scheme":"custom"` sit near CONTEXT.md's avoided "custom scheme", but spec decision 7 chose them; code names use "user-supplied".
