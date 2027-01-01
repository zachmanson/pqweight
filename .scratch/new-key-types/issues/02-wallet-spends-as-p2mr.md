# 02: Wallet spends migrate to a P2MR leaf spend

**What to build:** P2WPKH, P2SH-P2WPKH, P2PKH and P2TR key-path inputs migrate to the depth-1 P2MR spend both proposals specify, for every signer, instead of the `[sig, key]` lower bound. Spec decision 3.

**Blocked by:** 01 (same assumption text, templates document, ADR and coverage reruns)

**Status:** done (2026-12-25)

- [x] All four spend types: empty scriptSig, witness `[SIG, push(KEY) OP_CHECKSIG, control block (33)]`.
- [x] Witness size change per input: +38 for the ML-DSA sets and Falcon-512, +36 for the SLH-DSA sets and SHRINCS. P2SH-P2WPKH also loses 92 WU of scriptSig, so it nets -54 or -56.
- [x] P2WPKH input at ML-DSA-44: 164 + 3,777 = 3,941 WU (was 3,903). Custom 64 / 32: 164 + 135 = 299 (was 263).
- [x] A 1-in P2TR key-path transaction with two 34-byte-script outputs migrates to the table's 1-in/2-out weight for the same signer; a test holds the two together.
- [x] The "commit to a hash of the public key" assumption is replaced. ADR 0002's lower-bound paragraph is superseded, with the reason: a specified spend now exists, and the bound is badly low for small keys.
- [x] Key exposure labels don't change: they describe the spend made today.
- [x] README examples, both Coverage samples (new dated section) and the Second calculation updated; 0 mismatches. Tests, clippy and fmt clean.

## Comments

2026-12-25: Done.

- `table` and the four templates share `p2mr_leaf_witness_size` in `migration.rs`. The test holding them together covers all nine signers under every Pricing regime.
- September sample: 21,915 inputs, +737,550 WU at ML-DSA and Falcon-512, +693,720 at SLH-DSA. April to June: 63,347 inputs, +2,165,778 and +2,039,084. Ratios rise by about 0.06. The Second calculation finds 0 mismatches for all nine signers on both samples, the Fixtures and `--table`.
- Whole samples at 64 / 32 bytes (secp256k1's sizes): 0.97x and 0.95x of today before, 1.03x and 1.00x after. Multisig and contract inputs still have the small-key fault there (the spec's open question, which blocks ticket 04).
- The new assumption is stated only when a Wallet spend is mapped, like the other spend-specific ones. "Wallet spend" is in the glossary.
- The P2PK note no longer says "no hash to swap", which rested on the replaced assumption. P2PK stays Unmapped (pq-migration ticket 11).
- For ticket 03: the Second calculation takes named signers only, so 64 / 32 is covered by a Rust test until `secp256k1` is one. A `Signer::sizes()` method would remove two hand conversions to `SignatureSizes` in `table.rs` and its tests. The test's row count (9) will change.
