Status: resolved

# `pqweight <hex>`: all-Parameter-set comparison

Spec: `../spec.md` ("Front door"). Hex input only here. Ticket 03 adds txids and the Paid fee rate.

## Work

- A bare positional argument that isn't a subcommand name is a transaction. Hex input or stdin works the way `migrate` reads it.
- Fully mapped: one row per Parameter set: weight, vsize, × today's weight, plus fee when `--fee-rate` is given. A today row on top. A closing line pointing to `pqweight table` for Pricing regimes.
- Partially mapped: "no post-quantum total: N of M inputs unmapped (reasons)", the Unmapped notes, then per-scheme Added weight of the mapped inputs, labelled "added weight of the N mapped inputs", no fee.
- `--scheme X`: output identical to `migrate --scheme X`. `--fee-rate` is passed through.
- `--json`: an error that says to use `migrate --json`.

## Acceptance

- CLI tests on existing Fixtures: one fully mapped, one partially mapped, one with no mapped inputs.
- `pqweight --scheme ml-dsa-44 <hex>` equals `pqweight migrate --scheme ml-dsa-44 <hex>`.
- The numbers in the comparison rows equal `migrate --json` for each scheme (one test loops over all 6).

## Answer

Done (uncommitted at handoff, on top of ticket 01's uncommitted changes). `run()` sends any first argument that isn't a subcommand to `run_compare` (`crates/pqweight-cli/src/main.rs`). No args still prints the short usage error until ticket 04.

- Layout (agreed with the user): heading "post-quantum weight by parameter set, under today's rules", an aligned table (columns `weight (WU)`, `vsize (vB)`, `x today`, plus `fee (sat, R sat/vB)` with `--fee-rate`), a `today` row first, closing line "hypothetical pricing (1:6 discount, pqdata area): pqweight table".
- Partially mapped: summary line, `unmapped_notes`, then "added weight of the N mapped input(s)" per Parameter set. When no input is mapped, the added-weight table is left out.
- `--json` is an error even with `--scheme` (ticket: "`--json`: an error"). `--scheme` without `--json` hands the args to `run_migrate`, so the output is identical by construction.
- New library method `InputResult::added_weight()` (`crates/pqweight/src/migration.rs`). The CLI only sums it.
- Review left as is: a silently ignored `--fee-rate` on a partially mapped tx (the spec says no fee column there), and the `OptionalSchemeArgs` tuple alias.

Notes for 03: `run_compare` reads its input via `hex_arg_or_stdin`, as `weight` and `migrate` do. That's the one place to resolve a txid for all three. The fee column takes `Option<FeeRate>`, so the Paid fee rate can be fed in there, with its "from the explorer, unverified" label added to the header or a line under the table.
