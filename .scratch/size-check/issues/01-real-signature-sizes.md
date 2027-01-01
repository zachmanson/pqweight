Status: done

# Check every signer's sizes against real signatures

Grilled 2026-12-24.

## Problem

`ParameterSet::sizes()` and `Shrincs::sizes()` are copied or computed from specs, and the six Parameter sets were cross-checked against PQClean's `api.h`. Both sides of that check are declared numbers. Nothing in the repo measures a signature.

## Facts (measured in a throwaway crate, 2026-12-24)

Each signature was verified with its own library before it was measured.

| Signer | Crate | Signature | Public key | `sizes()` |
|---|---|---|---|---|
| ML-DSA-44 / 65 / 87 | `ml-dsa` 0.1.3 | 2,420 / 3,309 / 4,627 | 1,312 / 1,952 / 2,592 | same |
| Falcon-512 | `fn-dsa` 0.4.0 | 666 | 897 | same |
| SLH-DSA-128s / 128f (SHA2) | `slh-dsa` 0.2.0 | 7,856 / 17,088 | 32 | same |
| SHRINCS k=1 / k=5 / stateless | `shrincs` 0.2.0 | 548 / 612 / 5,777 | 48 | 1 byte more each (`hash_type`, flag) |

- The `shrincs` crate calls itself experimental. It follows `SHRINCS/shrincs-bip` at `f6ec72b`, 84 commits behind the `aba7b30` we cite. `.scratch/shrincs-scheme/research-bip-changes.md` already ran the reference Python code at `aba7b30` and got the same sizes.
- A SHRINCS key's last stateful signature is the same size as the one before it. k=5 is 596 bytes from a key that can make 5 signatures (unbalanced tree, depth 4) and 612 from one that can make 6 (depth 5).
- Time to sign, debug build: SLH-DSA-128s about 26 s, stateless SHRINCS about 15 s, the rest about 1 s or less each. With the whole spike at `opt-level = 1`: 0.24 s and 0.15 s.

## Decisions

1. **A permanent test**, not a note in the docs: generate a key, sign, verify, measure the bytes, compare with `sizes()`. It covers sizes only. It says nothing about whether the Migration templates are right, and the docs must not suggest it does.
2. **`ml-dsa`, `slh-dsa`, `fn-dsa` and `shrincs`, as dev-dependencies of `crates/pqweight`.** Rejected: `oqs`, which wraps a C library and was last released in May 2025. SLH-DSA is tested with SHA2 only; SHAKE has the same sizes.
3. **SHRINCS is included.** Compare against the library's size + 1 for both the signature and the key, with a comment that the extra bytes come from the leaf version 0xC2 draft and are not checked here. Use a key that can make at least 6 signatures.
4. **Falcon-512: assert 666 and 897 only.** `fn-dsa` pads to 666 and retries when a signature does not fit, so this shows that a real signer makes valid signatures at the padded size, not that Falcon signatures are naturally that long. The padding assumption line stays.
5. **State the SHRINCS tree condition.** The stateful sizes hold when the key can make at least k + 1 signatures. Add this to the assumption line in `shrincs.rs` and to `docs/migration-templates.md`. No number changes.
6. **`opt-level = 1` for the workspace's dev profile**, in the root `Cargo.toml`, so all nine signers run in the normal `cargo test`. Measure a clean workspace build and test run before and after. If it is noticeably worse, drop the profile change and instead mark the two slow signers `#[ignore]` with their own CI step.
7. **No new glossary term and no ADR.** Call it a "size check" in plain words. It is never an Oracle.

## Notes for the implementer

- Use fixed seeds, so a failure reproduces. `fn-dsa` takes its randomness from a `rand_core` 0.6 generator, while the RustCrypto crates use 0.10. `slh_keygen_internal` takes seeds directly but is `#[doc(hidden)]`; `SigningKey::new` with a 0.10 generator is the public route.
- The `shrincs` counter is the number of earlier signatures: k=1 is `Some(0)`, k=5 is `Some(4)`, stateless is `None`.

## Where it changes

- `Cargo.toml` (profile), `crates/pqweight/Cargo.toml`, `Cargo.lock`.
- New `crates/pqweight/tests/signature_sizes.rs`.
- `crates/pqweight/src/shrincs.rs`: the k assumption line.
- `crates/pqweight-cli/tests/cli.rs`: `SHRINCS_STATEFUL_ASSUMPTION`.
- `docs/migration-templates.md`: one sentence on the size check in the Sources paragraph, and the tree condition beside `532 + 16k`.

## Acceptance

- [x] All nine signers: a real signature verifies, and its size and its key's size match `sizes()` (SHRINCS + 1 byte each).
- [x] The test fails when a constant is changed by one byte (try one Parameter set and one SHRINCS signer, then revert).
- [x] The four crates are dev-dependencies only: `cargo tree -e normal -p pqweight` is unchanged.
- [x] Clean build and test times before and after are recorded under Comments, with the choice made in decision 6.
- [x] The tree condition is in the `shrincs-k1` and `shrincs-k5` assumptions and in the doc. No weight changes.
- [x] `cargo test`, `cargo clippy`, `cargo fmt --check` and the Second calculation are clean.

## Comments

2026-12-25: Done, with the fallback of decision 6.

Times from an empty target directory on a 12-core Windows machine, one run each, in seconds:

| | Clean build | `cargo test --workspace` | The two slow signers |
|---|---|---|---|
| Before | 73.8 | 13.8 | not there |
| New crates, `opt-level = 1` | 148.0 | 11.7 | included |
| New crates, `opt-level = 0` | 85.8 | 14.6 | 34.0 in their own run |

The profile alone adds 62 s to a clean build, more than running the two slow signers separately costs. A rebuild after touching the library takes about 6 s either way. So the root `Cargo.toml` is unchanged, SLH-DSA-128s and stateless SHRINCS are `#[ignore]`, and CI runs them in their own step: `cargo test -p pqweight --test signature_sizes -- --ignored`.

One-byte changes tried and reverted: the Falcon-512 key, the stateful SHRINCS formula and the stateless SHRINCS size. Each failed its own signer's test and no other.

Decision 5 was incomplete: "at least k + 1 signatures" only fixes the size for an unbalanced tree. A balanced tree at depth 10 makes 1,024 signatures of 693 bytes each. The code and doc now say "an unbalanced tree that can make at least k + 1 signatures". Footnote 3 of `pqweight table` had the same gap ("the k-th signature sits at depth k") and now names the exception for a key's last signature.
