Status: done
Blocked by: 01

# `--sig-bytes` / `--pk-bytes` on `migrate` and `aggregate`

Spec: `.scratch/custom-sizes/spec.md` (decisions 3, 5, 7, 8, 9, 10).

## What

- Flag parsing, shared with `--scheme` parsing: both flags or neither, never with `--scheme`. The pair satisfies "`--scheme` is required".
- Validation: integers 1..=4,000,000. The error names the flag and the bad value. Only one flag given: the error names the missing one.
- Human label `custom (N B sig, M B pk)`. JSON `"scheme":"custom"`.
- `"signature_sizes":{"signature":N,"public_key":M}` on every `migrate --json` and `aggregate --json` result, built-in schemes included.
- Assumptions line: "signature size N bytes and public key size M bytes are user-supplied, not taken from any spec".
- Usage/help text: both flags, `--pk-bytes` described as "public key bytes as pushed on-chain".

## Acceptance

- [x] CLI test: `migrate --sig-bytes 2420 --pk-bytes 1312` gives the same weights as `migrate --scheme ml-dsa-44` (human and JSON). Only the label, `scheme` and the Assumptions line differ.
- [x] Same equivalence for `aggregate` on an existing test input.
- [x] Error tests: one half only, with `--scheme`, 0, -1, 1.5, `abc`, 4,000,001, missing value.
- [x] JSON tests updated for `signature_sizes` on built-in schemes.

## Comments

2026-12-11, notes from ticket 01:
- CLI flag parsing still returns `ParameterSet` (`parse_scheme_and_fee_rate_args`, `OptionalSchemeArgs`, `parse_scheme`). This ticket replaces that with something that yields sizes + assumption lines + a label/JSON name; `scheme_name(ParameterSet)` and `aggregate_json(.., parameter_set, ..)` are the other places keyed on `ParameterSet`.
- The CLI call sites are `pqweight::migrate(bytes, parameter_set.sizes(), &parameter_set.assumptions())` (front door loop and `migrate_bytes`) and `aggregate(lines, parameter_set.sizes(), fee_rate)`.
- `aggregate` takes no assumption lines. If `aggregate` output ever needs to print the user-supplied line, the CLI states it, not the library.

2026-12-12, done. Decided in session, beyond the text above:
- `migrate --json` / `--json-lines` had no `"scheme"` field; every object now has `"scheme"` then `"signature_sizes"` (after `"line"` in a batch), built-in schemes included.
- Human `aggregate` output names no scheme, so with custom sizes it ends with an `assumptions` section holding the user-supplied line. Built-in output is unchanged (no Falcon line there: that stays `migrate`'s). `aggregate --json` marks custom sizes by `"scheme":"custom"` + `"signature_sizes"` only, no assumptions array.
- Values are digits only (`+5` is rejected); `007` is read as 7.

For ticket 03:
- CLI type `Sizes { ParameterSet(..), UserSupplied(SignatureSizes) }` in `main.rs` has `signature_sizes()`, `assumptions()`, `label()`, `json_name()`. Parsing: `parse_optional_sizes_and_fee_rate_args` (front door) / `parse_sizes_and_fee_rate_args` (required).
- Interim: `run_compare` sends any `Some(sizes)` to `run_migrate`, so `pqweight <hex> --sig-bytes N --pk-bytes M` currently prints `migrate` output. Ticket 03 must route `Sizes::UserSupplied` to the 7-row comparison instead; `--scheme` + pair is already an error from the parser.
- The front-door `usage:` line (first line of `USAGE`) doesn't list the pair yet; the help paragraph below `USAGE` describes the flags.
- Left alone from review: `--sig-bytes --pk-bytes 1312` takes `--pk-bytes` as the value and says "--sig-bytes needs --pk-bytes too". Same as `--scheme`/`--fee-rate` have always parsed; a separate cleanup if wanted.
