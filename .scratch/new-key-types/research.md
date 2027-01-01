# Waystone and Hashstone: what they would change here (checked 2026-12-25)

Decisions and scope: `spec.md`.

Both are draft soft forks adding P2MR (BIP 360) plus P-521 Schnorr and SHRINCS keys. No activation date for either.

| | Waystone (Wuille, Corallo, Poinsot and others, 2026-12-17) | Hashstone (O'Beirne, Black, Voskuil, 2026-12-19) |
|---|---|---|
| Written spec | proposal text only; no BIP draft of its own found | `bitcoin-hashstone/bips` PR #4, head `621d3bb8e3ccf8643a1313177a997361cb538d52` (2026-12-22), open, under review |
| secp256k1 alone in P2MR | no | yes |
| Hybrid keys (one key, concatenated) | yes: P-521+SHRINCS, and any of the three with secp256k1 added | none; combine keys in script |
| Key type chosen by | 1 prefix byte, as in CHECKSIGMUX (values unassigned) | key length: 32 / 48 / 66, no prefix |
| `hash_type` byte | optional (Wuille's byte count) | optional (`bip-tapscript-c2.md`, "Signature check") |
| P-521 key / signature | 66 / 131, encoding not specified | 66 / 132 (`bip-p521-schnorr.md`: 66-byte R, 66-byte s) |
| SHRINCS key / signature | 48 / 548 to 4,615 stateful, 5,777 stateless | same |

- Hashstone's own summary says 131 bytes in one place and 132 in another; its BIP draft says 132.
- P-521 is NOT post-quantum: Shor's algorithm breaks it (`bip-tapscript-c2.md`, Motivation).
- Leaf version 0xc2 is claimed by both the Hashstone draft and CHECKSIGMUX, with different rules.
- Neither includes ML-DSA, Falcon or SLH-DSA.

## Weights, 1-in/2-out, today's rules, no `hash_type`

Witness = 1 + item(SIG) + item(push(KEY) + OP_CHECKSIG) + item(control block); weight = 550 + witness. P2TR key path = 616. Same arithmetic gives the repo's 1,189 for `shrincs-k1` and 4,327 for ML-DSA-44.

| Key | SIG | KEY | Depth 1 | Ratio | Depth 0 |
|---|---|---|---|---|---|
| secp256k1 alone (Hashstone only) | 64 | 32 | 685 | 1.11x | 653 |
| P-521, Hashstone | 132 | 66 | 787 | 1.28x | 755 |
| P-521, Waystone | 131 | 1+66 | 787 | 1.28x | 755 |
| P-521 + secp256k1, Waystone | 195 | 1+98 | 884 | 1.44x | 852 |
| SHRINCS k=1, Hashstone / Waystone | 548 | 48 / 1+48 | 1,187 / 1,188 | 1.93x | 1,155 / 1,156 |
| P-521 + SHRINCS k=1, Waystone | 679 | 1+114 | 1,386 | 2.25x | 1,354 |
| P-521 + SHRINCS k=1 + secp256k1, Waystone | 743 | 1+146 | 1,482 | 2.41x | 1,450 |
| SHRINCS stateless, Hashstone / Waystone | 5,777 | 48 / 1+48 | 6,416 / 6,417 | 10.42x | 6,384 / 6,385 |
| P-521 + SHRINCS stateless, Waystone | 5,908 | 1+114 | 6,615 | 10.74x | 6,583 |

## What is already out of date in this repo

1. **Depth zero.** BIP 360 0.13.0 (2026-12-04) restores normal execution of depth-zero leaves; 0.12.0 had made them anyone-can-spend. Our "depth 1 is the cheapest valid spend" reason is now false, and the k = 0 script-path template adds 32 WU per input for nothing. Places: `migration.rs` (assumption string, ~847), `tests/migrate.rs`, `main.rs` table note 1 and its fixture, `docs/migration-templates.md`, ADR 0002, `scripts/second-calculation.py`, both coverage samples.
2. **SHRINCS rows** carry a flag byte and a mandatory `hash_type` from CHECKSIGMUX (`ae38afd`, still its HEAD). Neither proposal requires both. Effect: 1 to 2 WU per input.
3. **SHRINCS citation.** Now BIP 363, `bitcoin/bips` PR #2407, head `19e39029f73ff8a1b096ec67798d8d9675955406`. Sizes for k <= 8 and stateless are unchanged; the leaf index is capped at 4 bytes, so the maximum is 4,615 instead of 4,619.

## Decided 2026-12-25 (grilling, round 1)

1. Depth-zero fix is its own ticket, first. k = 0 script-path spends stay at depth 0 (1-byte control block). The table stays at depth 1, because a realistic output has a second, fallback leaf.
2. Add as Signers, to `table` and `--scheme`: P-521, P-521 + SHRINCS (k = 1 and stateless), secp256k1 alone. Hybrids that add secp256k1 are out of scope for now. Hashstone sizes cite its draft BIP; Waystone rows are labelled as coming from the proposal text.
3. P-521 and secp256k1 rows are marked "not post-quantum", and the tool's wording widens from "post-quantum signatures" to "new signature types".
4. SHRINCS rows switch to Hashstone's encoding: 48-byte key, no flag, no `hash_type` (548 / 612 / 5,777).
