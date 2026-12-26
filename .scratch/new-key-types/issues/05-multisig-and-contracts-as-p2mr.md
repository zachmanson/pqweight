# 05: Multisig and contract spends migrate to a P2MR leaf

**What to build:** P2WSH, P2SH-P2WSH and P2SH multisig, and P2WSH and P2SH-P2WSH contract inputs migrate to a depth-1 P2MR leaf spend for every signer, instead of the P2WSH layout with keys swapped in. Spec decisions 11 to 14.

**Blocked by:** None (01 to 03 are done)

**Status:** done (2026-12-26)

- [x] The templates document changes first; the Rust and the Second calculation are each written from it.
- [x] Multisig: empty scriptSig, witness `[SIG x m and (n - m) empty items, leaf, control block (33)]`, leaf `push(PK) OP_CHECKSIG`, then `push(PK) OP_CHECKSIGADD` for each other key, then `OP_m OP_NUMEQUAL`. `OP_m` keeps its encoding (`01 xx` for 17 to 20).
- [x] Contract: empty scriptSig, witness `[stack items', script', control block (33)]`. `stack items'` and `script'` are built as now. `OP_CHECKMULTISIG(VERIFY)` and its dummy are carried as they are.
- [x] 2-of-3 input weights (work them by hand in the test comment):

  | Signer | P2WSH today | Now | After |
  |---|---|---|---|
  | secp256k1 | 416 | 399 | 435 |
  | ML-DSA-44 | 416 | 8,963 | 8,999 |

  The P2SH and P2SH-P2WSH wrappers come out at the same "After" weight. The `p2wsh-multisig` Fixture at ML-DSA-44 goes from 9,129 to 9,165 WU.
- [x] Contract change per input, any signer: +34 WU for P2WSH, -106 for P2SH-P2WSH (34 less its 35-byte scriptSig at 4 WU per byte).
- [x] Assumption lines: the ones about keeping `OP_CHECKMULTISIG`'s layout, the P2WSH script limits and the P2SH witness-carried script are replaced where they no longer hold. New ones say that a contract stays one leaf, which overstates contracts that would be split, and, only when a contract uses it, that `OP_CHECKMULTISIG` stands in for the `OP_CHECKSIGADD` form.
- [x] Unchanged: classification, spend type names, Multisig thresholds, Key exposure, the signature count under each Pricing regime, and Taproot script-path templates.
- [x] ADR 0002 (why the literal swap was dropped), the glossary (Contract script, Wallet spend), README examples and both Coverage samples (new dated section; earlier ones stay as history) updated.
- [x] Second calculation: 0 mismatches on Fixtures, both samples and `--table`. Tests, clippy and fmt clean.

## Cross-check

Input weight (WU) at `secp256k1`, from a throwaway script on 2026-12-26, not from either implementation. Contract rows are the current template plus the per-input change above.

| | September now | September after | April to June now | April to June after |
|---|---|---|---|---|
| P2WSH multisig | 157,341 | 171,539 | 450,236 | 490,680 |
| P2SH-P2WSH multisig | 26,885 | 21,686 | 154,384 | 124,211 |
| P2SH multisig | 16,856 | 18,369 | 97,992 | 106,705 |
| P2WSH contract | 134,616 | 144,714 | 93,449 | 101,303 |
| P2SH-P2WSH contract | 6,411 | 5,139 | 12,702 | 10,370 |

## Comments

2026-12-26: Done.

- Every row of the cross-check table matches, now and after, on both samples. All 13 signers move by the same amount: +19,338 WU in September, +24,506 in April to June. The Second calculation finds 0 mismatches on both samples, the Fixtures and `--table`.
- The P2WSH script size assumption is gone rather than reworded: tapscript has no script size limit, and neither does the Hashstone draft's leaf version `0xc2`.
- The one-leaf line says "usually overstates", not "overstates": each extra tree level adds a 32-byte hash, so splitting off a shorter branch costs more than it saves. Ticket 04 should use the same wording.
- For ticket 04: at `secp256k1`, P2SH multisig (0.36× and 0.37×) and the P2SH-P2WSH types (about 0.8×) still come out below today. That is real, not the old fault: P2MR has no scriptSig, which costs 4 WU a byte. The Exposed in output share is over 100% there in April to June, because the hashed inputs shrink in total.
