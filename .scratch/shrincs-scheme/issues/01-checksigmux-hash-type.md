Status: done

# SHRINCS rows follow the current 0xC2 draft: add the `hash_type` byte

Background and line-by-line evidence: `.scratch/shrincs-scheme/research-bip-changes.md`. Decided 2026-12-16 (grilling).

## Facts

- No SHRINCS size changed. `SHRINCS/shrincs-bip` `SHRINCS.md` at `aba7b302fbd97059a52f06c3feb2acde9d3f56e0` (2026-12-13): key 48, stateful 532 + 16k (k ≤ 8), stateless 5,777.
- The leaf version 0xC2 spec moved to `pqc-workgroup/CHECKSIGMUX`, `leaf-version-0xc2.mediawiki` at `ae38afd094107eb123dd9c947f541d47a7c3be413029e9520d0975c62ff2df18` (2026-12-14). It is now a generic CHECKSIG multiplexer with the same key format `flag || pubkey_data` and the same 6,000-byte stack element limit. It assigns no flag value to SHRINCS (no document does), and it **requires every non-empty signature to be `signature_data || hash_type`**, with `hash_type` as the last byte (SIGHASH_DEFAULT 0x00 not allowed).

## Decisions

1. **Follow the current 0xC2 draft, for SHRINCS only** (option B). The other signers stay as they are: no flag, no sighash byte. State that the flag and `hash_type` bytes come from the leaf format, not from SHRINCS, so SHRINCS rows carry 2 bytes the others don't. Rejected: staying on the pinned text (superseded), applying 0xC2 to every signer (both SLH-DSA sets exceed its 6,000 limit; churns every total for a few bytes), a neutral leaf (drops the only leaf spec written with SHRINCS in mind).
2. **`hash_type` is part of the signature** (CONTEXT.md, **Signature sizes**, updated). SHRINCS `SIG` = 549 / 613 / 5,778. In `shrincs.rs` it is its own named constant, `HASH_TYPE + stateful_size(k)` style, the way `KEY_PUSH = 1 + 48` is, so the `SHRINCS.md` numbers stay visible. No change to the weight or regime code: regime (b) discounts it with the signature, regime (c) moves it with the signature item.
3. **One `hash_type` per SHRINCS signature in every template** (migrate, aggregate, table), like the flag byte. Say so in the key-push assumption line (or a sibling line).
4. **Cite both current commits**: sizes from `SHRINCS.md` at `aba7b30` (2026-12-13), flag, `hash_type` and the 6,000 limit from `pqc-workgroup/CHECKSIGMUX` at `ae38afd` (2026-12-14). Say no document assigns SHRINCS a flag value yet. Stop calling 0xC2 "the SHRINCS leaf version". Leave `.scratch/weight-table/issues/03-pricing-regimes-table.md` (historical record of `ab78e53`) alone.
5. **SLH-DSA-128s fix**: footnote 2 and `docs/migration-templates.md` say only SLH-DSA-128f exceeds 0xC2's 6,000-byte limit. Both SLH-DSA sets do (7,856 and 17,088).
6. **README**: the custom-size example becomes `--sig-bytes 549 --pk-bytes 49` (still equal to `--scheme shrincs-k1`); the custom-sizes text says to count a sighash byte if the scheme's encoding has one, as it already says for a flag byte.
7. Posted numbers outside the repo stay as they are (1 WU per input off, right for the draft they cited).

## Expected numbers (check in tests)

- Table, k=1, 1-in/2-out: (a) 1,189 WU (was 1,188), vsize 298, fee 2,980, 4,000,000 / 1,189 = 3,364 per block. (b) 1,189 − 549 + ⌈2,196 / 6⌉ = 640 + 366 = 1,006 (unchanged). (c) weight 637 (unchanged), pqdata 552.
- Table, stateless, 1-in/2-out: (c) pqdata 5,781, 10,000,000 / 5,781 = 1,729 per block (was 1,730). Update `pqdata_bytes_keep_each_signature_items_length_prefix` accordingly.
- Recompute every SHRINCS row of `crates/pqweight-cli/tests/fixtures/table.md` from the program and check a few by hand. Non-SHRINCS rows must not change.

## Where it changes (from the research note, section B plus A)

- `crates/pqweight/src/shrincs.rs`: constant, doc comments/source note, assumption strings, unit test.
- `crates/pqweight/tests/table.rs` (SHRINCS worked check and comments).
- `crates/pqweight-cli/src/main.rs` footnotes 2 and 3; `crates/pqweight-cli/tests/fixtures/table.md`; `crates/pqweight-cli/tests/cli.rs` (assumption strings, SHRINCS sizes).
- `docs/migration-templates.md`: Sizes table and sources, the "There is no separate sighash byte" sentence (SHRINCS exception), Signers table and its paragraph, the 6,000-limit sentence.
- `scripts/second-calculation.py`: `SIGNER_SIZES` and its comment; it must still agree (run `--fixtures`, a sample, and `--table`).
- `README.md` scheme line (548/612/5,777 sizes) and the custom-size example.

## Acceptance

- [x] `Shrincs::sizes()` gives (549, 49), (613, 49), (5,778, 49), with `hash_type` a separate named constant.
- [x] Table, CLI fixture and `--scheme shrincs-*` outputs use the new sizes; the numbers above hold; non-SHRINCS rows unchanged.
- [x] Every citation points at `aba7b30` and `ae38afd`; nothing calls 0xC2 the SHRINCS leaf version; the SLH-DSA-128s omission is fixed.
- [x] Second calculation: 0 mismatches on Fixtures, a Coverage sample and `--table`.
- [x] `cargo test`, `cargo clippy`, `cargo fmt --check` clean. Grep the diff for forum mentions before committing.

## Comments

2026-12-23: Done. Every expected number above holds. The Coverage sample run was block 950000 (639 transactions, all nine signers, 0 mismatches). Footnote 2 now says neither SLH-DSA signature fits the 0xC2 leaf; the wider "fits no PQ leaf spec that exists" was dropped, since it wasn't checked for 128s. `crates/pqweight-cli/tests/fetch.rs` keeps `--sig-bytes 548`: there it is only an arbitrary custom size. Both drafts still move, so recheck them before citing the numbers again.
