# PQ weight and fee per transaction

One typical payment per transaction shape, every input spent with one PQ signer [1][2][3]. Ratio is weight over the same shape spent by P2TR key-path today. Fee at 10 sat/vB. Max txs per block counts blocks of nothing but that transaction [6].

## (a) Today: segwit weight

| Shape | Signer | Weight (WU) | vsize (vB) | Fee (sat) | Ratio | Max txs/block |
|---|---|---:|---:|---:|---:|---:|
| 1-in/1-out | ML-DSA-44 | 4,155 | 1,039 | 10,390 | 9.36x | 962 |
| 1-in/1-out | ML-DSA-65 | 5,684 | 1,421 | 14,210 | 12.80x | 703 |
| 1-in/1-out | ML-DSA-87 | 7,642 | 1,911 | 19,110 | 17.21x | 523 |
| 1-in/1-out | Falcon-512 | 1,986 | 497 | 4,970 | 4.47x | 2,014 |
| 1-in/1-out | SLH-DSA-128s | 8,307 | 2,077 | 20,770 | 18.71x | 481 |
| 1-in/1-out | SLH-DSA-128f | 17,539 | 4,385 | 43,850 | 39.50x | 228 |
| 1-in/1-out | SHRINCS stateful k=1 | 1,017 | 255 | 2,550 | 2.29x | 3,933 |
| 1-in/1-out | SHRINCS stateful k=5 | 1,081 | 271 | 2,710 | 2.43x | 3,700 |
| 1-in/1-out | SHRINCS stateless | 6,246 | 1,562 | 15,620 | 14.07x | 640 |
| 1-in/2-out | ML-DSA-44 | 4,327 | 1,082 | 10,820 | 7.02x | 924 |
| 1-in/2-out | ML-DSA-65 | 5,856 | 1,464 | 14,640 | 9.51x | 683 |
| 1-in/2-out | ML-DSA-87 | 7,814 | 1,954 | 19,540 | 12.69x | 511 |
| 1-in/2-out | Falcon-512 | 2,158 | 540 | 5,400 | 3.50x | 1,853 |
| 1-in/2-out | SLH-DSA-128s | 8,479 | 2,120 | 21,200 | 13.76x | 471 |
| 1-in/2-out | SLH-DSA-128f | 17,711 | 4,428 | 44,280 | 28.75x | 225 |
| 1-in/2-out | SHRINCS stateful k=1 | 1,189 | 298 | 2,980 | 1.93x | 3,364 |
| 1-in/2-out | SHRINCS stateful k=5 | 1,253 | 314 | 3,140 | 2.03x | 3,192 |
| 1-in/2-out | SHRINCS stateless | 6,418 | 1,605 | 16,050 | 10.42x | 623 |
| 2-in/2-out | ML-DSA-44 | 8,268 | 2,067 | 20,670 | 9.77x | 483 |
| 2-in/2-out | ML-DSA-65 | 11,326 | 2,832 | 28,320 | 13.39x | 353 |
| 2-in/2-out | ML-DSA-87 | 15,242 | 3,811 | 38,110 | 18.02x | 262 |
| 2-in/2-out | Falcon-512 | 3,930 | 983 | 9,830 | 4.65x | 1,017 |
| 2-in/2-out | SLH-DSA-128s | 16,572 | 4,143 | 41,430 | 19.59x | 241 |
| 2-in/2-out | SLH-DSA-128f | 35,036 | 8,759 | 87,590 | 41.41x | 114 |
| 2-in/2-out | SHRINCS stateful k=1 | 1,992 | 498 | 4,980 | 2.35x | 2,008 |
| 2-in/2-out | SHRINCS stateful k=5 | 2,120 | 530 | 5,300 | 2.51x | 1,886 |
| 2-in/2-out | SHRINCS stateless | 12,450 | 3,113 | 31,130 | 14.72x | 321 |

## (b) 1:6: PQ signature bytes at 4/6 WU [4]

| Shape | Signer | Weight (WU) | vsize (vB) | Fee (sat) | Ratio | Max txs/block |
|---|---|---:|---:|---:|---:|---:|
| 1-in/1-out | ML-DSA-44 | 3,349 | 838 | 8,380 | 7.54x | 1,194 |
| 1-in/1-out | ML-DSA-65 | 4,581 | 1,146 | 11,460 | 10.32x | 873 |
| 1-in/1-out | ML-DSA-87 | 6,100 | 1,525 | 15,250 | 13.74x | 655 |
| 1-in/1-out | Falcon-512 | 1,764 | 441 | 4,410 | 3.97x | 2,267 |
| 1-in/1-out | SLH-DSA-128s | 5,689 | 1,423 | 14,230 | 12.81x | 703 |
| 1-in/1-out | SLH-DSA-128f | 11,843 | 2,961 | 29,610 | 26.67x | 337 |
| 1-in/1-out | SHRINCS stateful k=1 | 834 | 209 | 2,090 | 1.88x | 4,796 |
| 1-in/1-out | SHRINCS stateful k=5 | 877 | 220 | 2,200 | 1.98x | 4,561 |
| 1-in/1-out | SHRINCS stateless | 4,320 | 1,080 | 10,800 | 9.73x | 925 |
| 1-in/2-out | ML-DSA-44 | 3,521 | 881 | 8,810 | 5.72x | 1,136 |
| 1-in/2-out | ML-DSA-65 | 4,753 | 1,189 | 11,890 | 7.72x | 841 |
| 1-in/2-out | ML-DSA-87 | 6,272 | 1,568 | 15,680 | 10.18x | 637 |
| 1-in/2-out | Falcon-512 | 1,936 | 484 | 4,840 | 3.14x | 2,066 |
| 1-in/2-out | SLH-DSA-128s | 5,861 | 1,466 | 14,660 | 9.51x | 682 |
| 1-in/2-out | SLH-DSA-128f | 12,015 | 3,004 | 30,040 | 19.50x | 332 |
| 1-in/2-out | SHRINCS stateful k=1 | 1,006 | 252 | 2,520 | 1.63x | 3,976 |
| 1-in/2-out | SHRINCS stateful k=5 | 1,049 | 263 | 2,630 | 1.70x | 3,813 |
| 1-in/2-out | SHRINCS stateless | 4,492 | 1,123 | 11,230 | 7.29x | 890 |
| 2-in/2-out | ML-DSA-44 | 6,655 | 1,664 | 16,640 | 7.87x | 601 |
| 2-in/2-out | ML-DSA-65 | 9,120 | 2,280 | 22,800 | 10.78x | 438 |
| 2-in/2-out | ML-DSA-87 | 12,158 | 3,040 | 30,400 | 14.37x | 329 |
| 2-in/2-out | Falcon-512 | 3,486 | 872 | 8,720 | 4.12x | 1,147 |
| 2-in/2-out | SLH-DSA-128s | 11,335 | 2,834 | 28,340 | 13.40x | 352 |
| 2-in/2-out | SLH-DSA-128f | 23,644 | 5,911 | 59,110 | 27.95x | 169 |
| 2-in/2-out | SHRINCS stateful k=1 | 1,626 | 407 | 4,070 | 1.92x | 2,460 |
| 2-in/2-out | SHRINCS stateful k=5 | 1,712 | 428 | 4,280 | 2.02x | 2,336 |
| 2-in/2-out | SHRINCS stateless | 8,598 | 2,150 | 21,500 | 10.16x | 465 |

## (c) pqdata area: PQ signatures outside the 4 M WU limit [5]

| Shape | Signer | Weight (WU) | vsize (vB) | pqdata (bytes) | Fee | Ratio | Max txs/block |
|---|---|---:|---:|---:|---|---:|---:|
| 1-in/1-out | ML-DSA-44 | 1,732 | 433 | 2,423 | not defined | 3.90x | 2,309 |
| 1-in/1-out | ML-DSA-65 | 2,372 | 593 | 3,312 | not defined | 5.34x | 1,686 |
| 1-in/1-out | ML-DSA-87 | 3,012 | 753 | 4,630 | not defined | 6.78x | 1,328 |
| 1-in/1-out | Falcon-512 | 1,317 | 330 | 669 | not defined | 2.97x | 3,037 |
| 1-in/1-out | SLH-DSA-128s | 448 | 112 | 7,859 | not defined | 1.01x | 1,272 |
| 1-in/1-out | SLH-DSA-128f | 448 | 112 | 17,091 | not defined | 1.01x | 585 |
| 1-in/1-out | SHRINCS stateful k=1 | 465 | 117 | 552 | not defined | 1.05x | 8,602 |
| 1-in/1-out | SHRINCS stateful k=5 | 465 | 117 | 616 | not defined | 1.05x | 8,602 |
| 1-in/1-out | SHRINCS stateless | 465 | 117 | 5,781 | not defined | 1.05x | 1,729 |
| 1-in/2-out | ML-DSA-44 | 1,904 | 476 | 2,423 | not defined | 3.09x | 2,100 |
| 1-in/2-out | ML-DSA-65 | 2,544 | 636 | 3,312 | not defined | 4.13x | 1,572 |
| 1-in/2-out | ML-DSA-87 | 3,184 | 796 | 4,630 | not defined | 5.17x | 1,256 |
| 1-in/2-out | Falcon-512 | 1,489 | 373 | 669 | not defined | 2.42x | 2,686 |
| 1-in/2-out | SLH-DSA-128s | 620 | 155 | 7,859 | not defined | 1.01x | 1,272 |
| 1-in/2-out | SLH-DSA-128f | 620 | 155 | 17,091 | not defined | 1.01x | 585 |
| 1-in/2-out | SHRINCS stateful k=1 | 637 | 160 | 552 | not defined | 1.03x | 6,279 |
| 1-in/2-out | SHRINCS stateful k=5 | 637 | 160 | 616 | not defined | 1.03x | 6,279 |
| 1-in/2-out | SHRINCS stateless | 637 | 160 | 5,781 | not defined | 1.03x | 1,729 |
| 2-in/2-out | ML-DSA-44 | 3,422 | 856 | 4,846 | not defined | 4.04x | 1,168 |
| 2-in/2-out | ML-DSA-65 | 4,702 | 1,176 | 6,624 | not defined | 5.56x | 850 |
| 2-in/2-out | ML-DSA-87 | 5,982 | 1,496 | 9,260 | not defined | 7.07x | 668 |
| 2-in/2-out | Falcon-512 | 2,592 | 648 | 1,338 | not defined | 3.06x | 1,543 |
| 2-in/2-out | SLH-DSA-128s | 854 | 214 | 15,718 | not defined | 1.01x | 636 |
| 2-in/2-out | SLH-DSA-128f | 854 | 214 | 34,182 | not defined | 1.01x | 292 |
| 2-in/2-out | SHRINCS stateful k=1 | 888 | 222 | 1,104 | not defined | 1.05x | 4,504 |
| 2-in/2-out | SHRINCS stateful k=5 | 888 | 222 | 1,232 | not defined | 1.05x | 4,504 |
| 2-in/2-out | SHRINCS stateless | 888 | 222 | 11,562 | not defined | 1.05x | 864 |

## Notes

1. Every input spends a depth-1 P2MR leaf: witness `[sig, <push key> OP_CHECKSIG, control block]`, control block 33 bytes (control byte plus one 32-byte sibling). Depth 1 because a realistic output has a second, fallback leaf. A single-leaf output is valid too (BIP 360 0.13.0) and spends 32 WU cheaper per input. Every output is a 34-byte scriptPubKey. The P2TR key-path baseline spends a 64-byte Schnorr signature: 444 WU at 1-in/1-out.
2. Every PQ signature here, and the ML-DSA and Falcon public keys (897 to 2,592 bytes), exceed tapscript's 520-byte stack element limit; the SLH-DSA and SHRINCS keys do not. Every row assumes a leaf version whose limits admit its sizes. Both SLH-DSA signatures (7,856 and 17,088 bytes) also exceed the 6,000-byte limit of the leaf version 0xC2 draft (footnote 3), so neither fits that leaf.
3. Sizes: ML-DSA from FIPS 204 Table 2, SLH-DSA from FIPS 205 Table 2, Falcon-512 at its padded 666-byte signature. SHRINCS from the draft BIP `SHRINCS/shrincs-bip` at commit aba7b30 (2026-12-13): public key 48 bytes, stateful signature 548 at k=1 and 612 at k=5, stateless 5,777. SHRINCS rows follow the generic leaf version 0xC2 draft, `pqc-workgroup/CHECKSIGMUX` at commit ae38afd (2026-12-14): the key is pushed as `flag || pk` (49) and the signature ends in a `hash_type` byte (549, 613 and 5,778). Those 2 bytes come from the leaf format, not from SHRINCS, and the other rows don't carry them; no document assigns SHRINCS a flag value yet. The k rows are the k-th signature of an unbalanced tree (UXMSS), where the k-th signature sits at depth k, except a key's last one, which sits at depth k − 1. A balanced tree (BXMSS) signs at a fixed depth instead: 693 bytes at depth 10 (1,024 signatures), 694 with `hash_type`. The other signers push the plain key: no BIP defines a flag byte for them.
4. (b) is ajtowns' hypothetical 1:6 example, not a proposal. Signature bytes weigh 4/6 WU, their length prefixes and the keys 1 WU, rounded up once per transaction. The 32 WU per-input witness-style commitment of that example is left out, per sipa's -8 vB offset.
5. (c) moves each signature, with its length prefix, out of the witness into the pqdata area, which counts both; keys stay in the witness. As in (b), the 32 WU per-input commitment is left out. The 10,000,000-byte pqdata area per block is ajtowns' sizing, not a proposal. Max txs per block = min(4,000,000 / weight, 10,000,000 / pqdata bytes). The fee is not defined: no proposal prices pqdata. ajtowns also suggests a 100 kB per-transaction pqdata cap; every row here is under it.
6. Max txs per block is rounded down and assumes a block of nothing but that row's transaction.

