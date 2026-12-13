Status: done

# Core: `migrate()` takes Signature sizes

Spec: `.scratch/custom-sizes/spec.md` (decision 4).

## What

- Add `SignatureSizes { signature: u64, public_key: u64 }` to the `pqweight` library, documented as the **Signature sizes** term in `CONTEXT.md`.
- `ParameterSet::sizes() -> SignatureSizes`. The cited constants and their doc comments stay where they are.
- `migrate()` (and whatever `aggregate` calls) takes `SignatureSizes` plus the extra assumption lines that come with them, in place of `ParameterSet`. The Falcon padding line moves from the `parameter_set == Falcon512` check in `assumptions()` to whatever the caller passes for `--scheme falcon-512`.
- `Migration::assumptions` changes from `Vec<&'static str>` to owned strings (or `Cow`), so ticket 02 can state user-supplied numbers.

## Acceptance

- [x] No visible change: every existing test in `crates/pqweight/tests` and `crates/pqweight-cli/tests` passes unchanged, apart from updating call sites to pass `set.sizes()`.
- [x] The Falcon-512 Assumptions line still appears for `--scheme falcon-512` only.
- [x] `cargo clippy` and `cargo fmt --check` clean.

## Comments

2026-12-11, done. Interface as built (agreed in session):
- `migrate(bytes, sizes: SignatureSizes, sizes_assumptions: &[String])`. The extra lines go after the base assumptions, before the spend-type ones (same slot the Falcon line had).
- `ParameterSet::assumptions() -> Vec<String>`: the Falcon padding line for `Falcon512`, empty otherwise. Callers pass `set.sizes(), &set.assumptions()`.
- `aggregate()` / `aggregate_blocks()` take `SignatureSizes` only and pass no lines to `migrate`, because nothing in aggregate reads `Migration::assumptions`.
- New CLI test `migrate_command_states_falcon_padding_for_falcon_512_only`; mutation-checked (dropping the lines in the CLI makes it fail).
