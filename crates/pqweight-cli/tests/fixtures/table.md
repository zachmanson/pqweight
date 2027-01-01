# Weight and fee per transaction by new signature type

One typical payment per transaction shape, every input spent with one signer [1][2][3]. secp256k1 and P-521 are not post-quantum; every other signer is. Ratio is weight over the same shape spent by P2TR key-path today. Fee at 10 sat/vB. Max txs per block counts blocks of nothing but that transaction [6].

## (a) Today: segwit weight

| Shape | Signer | Weight (WU) | vsize (vB) | Fee (sat) | Ratio | Max txs/block |
|---|---|---:|---:|---:|---:|---:|
| 1-in/1-out | secp256k1 (not post-quantum) | 513 | 129 | 1,290 | 1.16x | 7,797 |
| 1-in/1-out | P-521 (not post-quantum) | 615 | 154 | 1,540 | 1.39x | 6,504 |
| 1-in/1-out | SHRINCS stateful k=1 | 1,015 | 254 | 2,540 | 2.29x | 3,940 |
| 1-in/1-out | SHRINCS stateful k=5 | 1,079 | 270 | 2,700 | 2.43x | 3,707 |
| 1-in/1-out | SHRINCS stateless | 6,244 | 1,561 | 15,610 | 14.06x | 640 |
| 1-in/1-out | P-521 + SHRINCS stateful k=1 | 1,214 | 304 | 3,040 | 2.73x | 3,294 |
| 1-in/1-out | P-521 + SHRINCS stateless | 6,443 | 1,611 | 16,110 | 14.51x | 620 |
| 1-in/1-out | ML-DSA-44 | 4,155 | 1,039 | 10,390 | 9.36x | 962 |
| 1-in/1-out | ML-DSA-65 | 5,684 | 1,421 | 14,210 | 12.80x | 703 |
| 1-in/1-out | ML-DSA-87 | 7,642 | 1,911 | 19,110 | 17.21x | 523 |
| 1-in/1-out | Falcon-512 | 1,986 | 497 | 4,970 | 4.47x | 2,014 |
| 1-in/1-out | SLH-DSA-128s | 8,307 | 2,077 | 20,770 | 18.71x | 481 |
| 1-in/1-out | SLH-DSA-128f | 17,539 | 4,385 | 43,850 | 39.50x | 228 |
| 1-in/2-out | secp256k1 (not post-quantum) | 685 | 172 | 1,720 | 1.11x | 5,839 |
| 1-in/2-out | P-521 (not post-quantum) | 787 | 197 | 1,970 | 1.28x | 5,082 |
| 1-in/2-out | SHRINCS stateful k=1 | 1,187 | 297 | 2,970 | 1.93x | 3,369 |
| 1-in/2-out | SHRINCS stateful k=5 | 1,251 | 313 | 3,130 | 2.03x | 3,197 |
| 1-in/2-out | SHRINCS stateless | 6,416 | 1,604 | 16,040 | 10.42x | 623 |
| 1-in/2-out | P-521 + SHRINCS stateful k=1 | 1,386 | 347 | 3,470 | 2.25x | 2,886 |
| 1-in/2-out | P-521 + SHRINCS stateless | 6,615 | 1,654 | 16,540 | 10.74x | 604 |
| 1-in/2-out | ML-DSA-44 | 4,327 | 1,082 | 10,820 | 7.02x | 924 |
| 1-in/2-out | ML-DSA-65 | 5,856 | 1,464 | 14,640 | 9.51x | 683 |
| 1-in/2-out | ML-DSA-87 | 7,814 | 1,954 | 19,540 | 12.69x | 511 |
| 1-in/2-out | Falcon-512 | 2,158 | 540 | 5,400 | 3.50x | 1,853 |
| 1-in/2-out | SLH-DSA-128s | 8,479 | 2,120 | 21,200 | 13.76x | 471 |
| 1-in/2-out | SLH-DSA-128f | 17,711 | 4,428 | 44,280 | 28.75x | 225 |
| 2-in/2-out | secp256k1 (not post-quantum) | 984 | 246 | 2,460 | 1.16x | 4,065 |
| 2-in/2-out | P-521 (not post-quantum) | 1,188 | 297 | 2,970 | 1.40x | 3,367 |
| 2-in/2-out | SHRINCS stateful k=1 | 1,988 | 497 | 4,970 | 2.35x | 2,012 |
| 2-in/2-out | SHRINCS stateful k=5 | 2,116 | 529 | 5,290 | 2.50x | 1,890 |
| 2-in/2-out | SHRINCS stateless | 12,446 | 3,112 | 31,120 | 14.71x | 321 |
| 2-in/2-out | P-521 + SHRINCS stateful k=1 | 2,386 | 597 | 5,970 | 2.82x | 1,676 |
| 2-in/2-out | P-521 + SHRINCS stateless | 12,844 | 3,211 | 32,110 | 15.18x | 311 |
| 2-in/2-out | ML-DSA-44 | 8,268 | 2,067 | 20,670 | 9.77x | 483 |
| 2-in/2-out | ML-DSA-65 | 11,326 | 2,832 | 28,320 | 13.39x | 353 |
| 2-in/2-out | ML-DSA-87 | 15,242 | 3,811 | 38,110 | 18.02x | 262 |
| 2-in/2-out | Falcon-512 | 3,930 | 983 | 9,830 | 4.65x | 1,017 |
| 2-in/2-out | SLH-DSA-128s | 16,572 | 4,143 | 41,430 | 19.59x | 241 |
| 2-in/2-out | SLH-DSA-128f | 35,036 | 8,759 | 87,590 | 41.41x | 114 |

## (b) 1:6: PQ signature bytes at 4/6 WU [4]

| Shape | Signer | Weight (WU) | vsize (vB) | Fee (sat) | Ratio | Max txs/block |
|---|---|---:|---:|---:|---:|---:|
| 1-in/1-out | secp256k1 (not post-quantum) | 513 | 129 | 1,290 | 1.16x | 7,797 |
| 1-in/1-out | P-521 (not post-quantum) | 615 | 154 | 1,540 | 1.39x | 6,504 |
| 1-in/1-out | SHRINCS stateful k=1 | 833 | 209 | 2,090 | 1.88x | 4,801 |
| 1-in/1-out | SHRINCS stateful k=5 | 875 | 219 | 2,190 | 1.97x | 4,571 |
| 1-in/1-out | SHRINCS stateless | 4,319 | 1,080 | 10,800 | 9.73x | 926 |
| 1-in/1-out | P-521 + SHRINCS stateful k=1 | 988 | 247 | 2,470 | 2.23x | 4,048 |
| 1-in/1-out | P-521 + SHRINCS stateless | 4,474 | 1,119 | 11,190 | 10.08x | 894 |
| 1-in/1-out | ML-DSA-44 | 3,349 | 838 | 8,380 | 7.54x | 1,194 |
| 1-in/1-out | ML-DSA-65 | 4,581 | 1,146 | 11,460 | 10.32x | 873 |
| 1-in/1-out | ML-DSA-87 | 6,100 | 1,525 | 15,250 | 13.74x | 655 |
| 1-in/1-out | Falcon-512 | 1,764 | 441 | 4,410 | 3.97x | 2,267 |
| 1-in/1-out | SLH-DSA-128s | 5,689 | 1,423 | 14,230 | 12.81x | 703 |
| 1-in/1-out | SLH-DSA-128f | 11,843 | 2,961 | 29,610 | 26.67x | 337 |
| 1-in/2-out | secp256k1 (not post-quantum) | 685 | 172 | 1,720 | 1.11x | 5,839 |
| 1-in/2-out | P-521 (not post-quantum) | 787 | 197 | 1,970 | 1.28x | 5,082 |
| 1-in/2-out | SHRINCS stateful k=1 | 1,005 | 252 | 2,520 | 1.63x | 3,980 |
| 1-in/2-out | SHRINCS stateful k=5 | 1,047 | 262 | 2,620 | 1.70x | 3,820 |
| 1-in/2-out | SHRINCS stateless | 4,491 | 1,123 | 11,230 | 7.29x | 890 |
| 1-in/2-out | P-521 + SHRINCS stateful k=1 | 1,160 | 290 | 2,900 | 1.88x | 3,448 |
| 1-in/2-out | P-521 + SHRINCS stateless | 4,646 | 1,162 | 11,620 | 7.54x | 860 |
| 1-in/2-out | ML-DSA-44 | 3,521 | 881 | 8,810 | 5.72x | 1,136 |
| 1-in/2-out | ML-DSA-65 | 4,753 | 1,189 | 11,890 | 7.72x | 841 |
| 1-in/2-out | ML-DSA-87 | 6,272 | 1,568 | 15,680 | 10.18x | 637 |
| 1-in/2-out | Falcon-512 | 1,936 | 484 | 4,840 | 3.14x | 2,066 |
| 1-in/2-out | SLH-DSA-128s | 5,861 | 1,466 | 14,660 | 9.51x | 682 |
| 1-in/2-out | SLH-DSA-128f | 12,015 | 3,004 | 30,040 | 19.50x | 332 |
| 2-in/2-out | secp256k1 (not post-quantum) | 984 | 246 | 2,460 | 1.16x | 4,065 |
| 2-in/2-out | P-521 (not post-quantum) | 1,188 | 297 | 2,970 | 1.40x | 3,367 |
| 2-in/2-out | SHRINCS stateful k=1 | 1,623 | 406 | 4,060 | 1.92x | 2,464 |
| 2-in/2-out | SHRINCS stateful k=5 | 1,708 | 427 | 4,270 | 2.02x | 2,341 |
| 2-in/2-out | SHRINCS stateless | 8,595 | 2,149 | 21,490 | 10.16x | 465 |
| 2-in/2-out | P-521 + SHRINCS stateful k=1 | 1,934 | 484 | 4,840 | 2.29x | 2,068 |
| 2-in/2-out | P-521 + SHRINCS stateless | 8,906 | 2,227 | 22,270 | 10.53x | 449 |
| 2-in/2-out | ML-DSA-44 | 6,655 | 1,664 | 16,640 | 7.87x | 601 |
| 2-in/2-out | ML-DSA-65 | 9,120 | 2,280 | 22,800 | 10.78x | 438 |
| 2-in/2-out | ML-DSA-87 | 12,158 | 3,040 | 30,400 | 14.37x | 329 |
| 2-in/2-out | Falcon-512 | 3,486 | 872 | 8,720 | 4.12x | 1,147 |
| 2-in/2-out | SLH-DSA-128s | 11,335 | 2,834 | 28,340 | 13.40x | 352 |
| 2-in/2-out | SLH-DSA-128f | 23,644 | 5,911 | 59,110 | 27.95x | 169 |

## (c) pqdata area: PQ signatures outside the 4 M WU limit [5]

| Shape | Signer | Weight (WU) | vsize (vB) | pqdata (bytes) | Fee | Ratio | Max txs/block |
|---|---|---:|---:|---:|---|---:|---:|
| 1-in/1-out | secp256k1 (not post-quantum) | 513 | 129 | 0 | not defined | 1.16x | 7,797 |
| 1-in/1-out | P-521 (not post-quantum) | 615 | 154 | 0 | not defined | 1.39x | 6,504 |
| 1-in/1-out | SHRINCS stateful k=1 | 464 | 116 | 551 | not defined | 1.05x | 8,620 |
| 1-in/1-out | SHRINCS stateful k=5 | 464 | 116 | 615 | not defined | 1.05x | 8,620 |
| 1-in/1-out | SHRINCS stateless | 464 | 116 | 5,780 | not defined | 1.05x | 1,730 |
| 1-in/1-out | P-521 + SHRINCS stateful k=1 | 532 | 133 | 682 | not defined | 1.20x | 7,518 |
| 1-in/1-out | P-521 + SHRINCS stateless | 532 | 133 | 5,911 | not defined | 1.20x | 1,691 |
| 1-in/1-out | ML-DSA-44 | 1,732 | 433 | 2,423 | not defined | 3.90x | 2,309 |
| 1-in/1-out | ML-DSA-65 | 2,372 | 593 | 3,312 | not defined | 5.34x | 1,686 |
| 1-in/1-out | ML-DSA-87 | 3,012 | 753 | 4,630 | not defined | 6.78x | 1,328 |
| 1-in/1-out | Falcon-512 | 1,317 | 330 | 669 | not defined | 2.97x | 3,037 |
| 1-in/1-out | SLH-DSA-128s | 448 | 112 | 7,859 | not defined | 1.01x | 1,272 |
| 1-in/1-out | SLH-DSA-128f | 448 | 112 | 17,091 | not defined | 1.01x | 585 |
| 1-in/2-out | secp256k1 (not post-quantum) | 685 | 172 | 0 | not defined | 1.11x | 5,839 |
| 1-in/2-out | P-521 (not post-quantum) | 787 | 197 | 0 | not defined | 1.28x | 5,082 |
| 1-in/2-out | SHRINCS stateful k=1 | 636 | 159 | 551 | not defined | 1.03x | 6,289 |
| 1-in/2-out | SHRINCS stateful k=5 | 636 | 159 | 615 | not defined | 1.03x | 6,289 |
| 1-in/2-out | SHRINCS stateless | 636 | 159 | 5,780 | not defined | 1.03x | 1,730 |
| 1-in/2-out | P-521 + SHRINCS stateful k=1 | 704 | 176 | 682 | not defined | 1.14x | 5,681 |
| 1-in/2-out | P-521 + SHRINCS stateless | 704 | 176 | 5,911 | not defined | 1.14x | 1,691 |
| 1-in/2-out | ML-DSA-44 | 1,904 | 476 | 2,423 | not defined | 3.09x | 2,100 |
| 1-in/2-out | ML-DSA-65 | 2,544 | 636 | 3,312 | not defined | 4.13x | 1,572 |
| 1-in/2-out | ML-DSA-87 | 3,184 | 796 | 4,630 | not defined | 5.17x | 1,256 |
| 1-in/2-out | Falcon-512 | 1,489 | 373 | 669 | not defined | 2.42x | 2,686 |
| 1-in/2-out | SLH-DSA-128s | 620 | 155 | 7,859 | not defined | 1.01x | 1,272 |
| 1-in/2-out | SLH-DSA-128f | 620 | 155 | 17,091 | not defined | 1.01x | 585 |
| 2-in/2-out | secp256k1 (not post-quantum) | 984 | 246 | 0 | not defined | 1.16x | 4,065 |
| 2-in/2-out | P-521 (not post-quantum) | 1,188 | 297 | 0 | not defined | 1.40x | 3,367 |
| 2-in/2-out | SHRINCS stateful k=1 | 886 | 222 | 1,102 | not defined | 1.05x | 4,514 |
| 2-in/2-out | SHRINCS stateful k=5 | 886 | 222 | 1,230 | not defined | 1.05x | 4,514 |
| 2-in/2-out | SHRINCS stateless | 886 | 222 | 11,560 | not defined | 1.05x | 865 |
| 2-in/2-out | P-521 + SHRINCS stateful k=1 | 1,022 | 256 | 1,364 | not defined | 1.21x | 3,913 |
| 2-in/2-out | P-521 + SHRINCS stateless | 1,022 | 256 | 11,822 | not defined | 1.21x | 845 |
| 2-in/2-out | ML-DSA-44 | 3,422 | 856 | 4,846 | not defined | 4.04x | 1,168 |
| 2-in/2-out | ML-DSA-65 | 4,702 | 1,176 | 6,624 | not defined | 5.56x | 850 |
| 2-in/2-out | ML-DSA-87 | 5,982 | 1,496 | 9,260 | not defined | 7.07x | 668 |
| 2-in/2-out | Falcon-512 | 2,592 | 648 | 1,338 | not defined | 3.06x | 1,543 |
| 2-in/2-out | SLH-DSA-128s | 854 | 214 | 15,718 | not defined | 1.01x | 636 |
| 2-in/2-out | SLH-DSA-128f | 854 | 214 | 34,182 | not defined | 1.01x | 292 |

## Notes

1. Every input spends a depth-1 P2MR leaf: witness `[sig, <push key> OP_CHECKSIG, control block]`, control block 33 bytes (control byte plus one 32-byte sibling). Depth 1 because a realistic output has a second, fallback leaf. A single-leaf output is valid too (BIP 360 0.13.0) and spends 32 WU cheaper per input. Every output is a 34-byte scriptPubKey. The P2TR key-path baseline spends a 64-byte Schnorr signature: 444 WU at 1-in/1-out.
2. Every signature here except secp256k1's and P-521's, and the ML-DSA and Falcon public keys (897 to 2,592 bytes), exceed tapscript's 520-byte stack element limit; the other keys do not. Those rows assume a leaf version whose limits admit their sizes. Both SLH-DSA signatures (7,856 and 17,088 bytes) also exceed the 6,000-byte limit of the Hashstone draft's leaf version 0xc2 (footnote 3), so neither fits that leaf.
3. Sizes, signature / key as pushed. secp256k1 (64 / 32) and P-521 (132 / 66) from the Hashstone draft, `bitcoin-hashstone/bips` PR 4 at commit 621d3bb (2026-12-22); Waystone's own P-521 key is 131 / 67, the same weight here. SHRINCS from draft BIP 363, `bitcoin/bips` PR 2407 at commit 19e3902 (2026-12-18): 548 at k=1, 612 at k=5 and 5,777 stateless, with a 48-byte key pushed plain, as in the Hashstone draft. P-521 + SHRINCS (131 + 548 or 131 + 5,777 / 1 + 66 + 48) from Waystone's proposal text (2026-12-17) only: no BIP draft of it was found. No signature carries a `hash_type` byte, which both proposals make optional. The k rows are the k-th signature of an unbalanced tree (UXMSS), where the k-th signature sits at depth k, except a key's last one, which sits at depth k − 1. A balanced tree (BXMSS) signs at a fixed depth instead: 693 bytes at depth 10 (1,024 signatures). The other signers are in neither proposal: ML-DSA from FIPS 204 Table 2, SLH-DSA from FIPS 205 Table 2, Falcon-512 at its padded 666-byte signature from the Falcon round-3 spec, Table 3.3.
4. (b) is ajtowns' hypothetical 1:6 example, not a proposal. It and (c) price post-quantum signatures only: secp256k1 and P-521 signatures stay at full weight in the witness, and a P-521 + SHRINCS signature is one item, priced whole. Signature bytes weigh 4/6 WU, their length prefixes and the keys 1 WU, rounded up once per transaction. The 32 WU per-input witness-style commitment of that example is left out, per sipa's -8 vB offset.
5. (c) moves each post-quantum signature, with its length prefix, out of the witness into the pqdata area, which counts both; keys stay in the witness. As in (b), the 32 WU per-input commitment is left out. The 10,000,000-byte pqdata area per block is ajtowns' sizing, not a proposal. Max txs per block = min(4,000,000 / weight, 10,000,000 / pqdata bytes). The fee is not defined: no proposal prices pqdata. ajtowns also suggests a 100 kB per-transaction pqdata cap; every row here is under it.
6. Max txs per block is rounded down and assumes a block of nothing but that row's transaction.

