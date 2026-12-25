# 02: Wallet spends migrate to a P2MR leaf spend

**What to build:** P2WPKH, P2SH-P2WPKH, P2PKH and P2TR key-path inputs migrate to the depth-1 P2MR spend both proposals specify, for every signer, instead of the `[sig, key]` lower bound. Spec decision 3.

**Blocked by:** 01 (same assumption text, templates document, ADR and coverage reruns)

**Status:** ready-for-agent

- [ ] All four spend types: empty scriptSig, witness `[SIG, push(KEY) OP_CHECKSIG, control block (33)]`.
- [ ] Witness size change per input: +38 for the ML-DSA sets and Falcon-512, +36 for the SLH-DSA sets and SHRINCS. P2SH-P2WPKH also loses 92 WU of scriptSig, so it nets -54 or -56.
- [ ] P2WPKH input at ML-DSA-44: 164 + 3,777 = 3,941 WU (was 3,903). Custom 64 / 32: 164 + 135 = 299 (was 263).
- [ ] A 1-in P2TR key-path transaction with two 34-byte-script outputs migrates to the table's 1-in/2-out weight for the same signer; a test holds the two together.
- [ ] The "commit to a hash of the public key" assumption is replaced. ADR 0002's lower-bound paragraph is superseded, with the reason: a specified spend now exists, and the bound is badly low for small keys.
- [ ] Key exposure labels don't change: they describe the spend made today.
- [ ] README examples, both Coverage samples (new dated section) and the Second calculation updated; 0 mismatches. Tests, clippy and fmt clean.
