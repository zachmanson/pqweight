Status: done

# SHRINCS as named `--scheme` values

Decided 2026-12-14. Follows up the custom-sizes spec's out-of-scope item "SHRINCS Signers in `migrate`/the front door".

## Decisions

1. **Names match the table**: `shrincs-k1` (548), `shrincs-k5` (612), `shrincs-stateless` (5,777), key pushed as `flag || pk` (49). No `--k` flag; other k values use `--sig-bytes 532+16k --pk-bytes 49` (k ≤ 8).
2. **Shared `--scheme` parsing**, so they work in `migrate`, `aggregate` and `pqweight <tx> --scheme X`. The default front-door comparison stays the six Parameter sets.
3. **Core type `Shrincs`** (`crates/pqweight/src/shrincs.rs`), not a `ParameterSet` variant: a stateful signature grows with k (CONTEXT.md, **Signer**). The table reads its sizes from it, so the cited constants live in one place.
4. **Assumption lines**: source (draft BIP at `ab78e53`, may change), key push (`flag || pubkey`, 49 bytes, as leaf version 0xC2 reads it, in every template), and for stateful "every key makes its k-th signature (k = N)…".
5. **Second calculation** checks the three SHRINCS schemes on every fixture; its table signers now come from the same size list.

## Open

- The key-push assumption applies the 0xC2 flag byte to templates that aren't 0xC2 leaves (P2WPKH-style witnesses, multisig scripts). No spec defines SHRINCS there; this is our modelling choice, stated in the output.
- The draft BIP moves. When it changes, update `shrincs.rs`, the commit in the assumption line, `docs/migration-templates.md` and the second calculation's sizes together.

## Notes

- Review: renamed the second calculation's size dict to `SIGNER_SIZES` (SHRINCS is never a Parameter set), CONTEXT.md **Signature sizes** and **Signer** now cover `--scheme` SHRINCS runs, the stateful size is computed from k (`532 + 16k`) with one `k()` feeding both size and assumption line, plus a core unit test and an `aggregate` echo test. Left alone: SHRINCS names live in `main.rs`, `table.rs` and the Python script, as the Parameter set names already do.
- Not committed yet.
