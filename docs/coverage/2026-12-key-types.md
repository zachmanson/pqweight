# Whole blocks under each key type (December 2026)

How much block space would real blocks take if every input that signs used one of the key types in the current P2MR proposals? Waystone and Hashstone are draft soft forks, so this models what they would cost, not anything Bitcoin does today.

| Every input uses | April to June | September |
|---|---|---|
| secp256k1 (not post-quantum) | 1.01× | 1.03× |
| P-521 (not post-quantum) | 1.21× | 1.23× |
| SHRINCS, first signature | 1.98× | 2.02× |
| P-521 + SHRINCS, first signature | 2.38× | 2.42× |
| SHRINCS, stateless | 12.18× | 12.37× |
| P-521 + SHRINCS, stateless | 12.57× | 12.77× |
| ML-DSA-44 (reference, in neither proposal) | 8.16× | 8.29× |

- **Moving to P2MR costs little by itself.** With today's secp256k1 keys, the blocks grow by 0.5% and 2.9%. P2WPKH and P2TR key-path spends get heavier, but P2PKH, P2SH multisig and P2SH-wrapped spends get lighter, because P2MR has no scriptSig and scriptSig bytes cost 4 WU each. April to June grows less mainly because it has more P2PKH.
- **The cheapest post-quantum run doubles the blocks.** That is SHRINCS with every key making its first signature. Adding P-521 to the same key takes it to about 2.4×.
- **Stateless SHRINCS is 12 to 13×**, more than ML-DSA-44's 8×. The stateless run is 6.1 times the first-signature one for SHRINCS alone and 5.3 times with P-521 added, so how often wallets could sign statefully matters more than whether P-521 is added.

## What each run stands for

Each run gives every key in the sample one key type.

| Run | Stands for |
|---|---|
| `secp256k1` | Hashstone with its fallback leaves unused: everyone keeps today's keys in a P2MR leaf. Waystone doesn't allow a secp256k1 key alone. |
| `p521` | Waystone's cheapest key. Hashstone allows it too. |
| `shrincs-k1` | SHRINCS alone, every key making its first signature. In both proposals. |
| `p521-shrincs-k1` | Waystone's P-521 + SHRINCS key, first signature. |
| `shrincs-stateless` | SHRINCS alone, always signing without state. In both proposals. |
| `p521-shrincs-stateless` | Waystone's P-521 + SHRINCS key, always signing without state. |
| `ml-dsa-44` | For reference only. It is in neither proposal. |

## Results

Fully mapped transactions only, on both sides of every ratio. Blocks filled is weight / 4,000,000. The 83 bytes of header and transaction count in each block are left out, which is 332 WU a block. Today's weight rules only: `pqweight aggregate` also prints two hypothetical Pricing regimes that would count signature bytes differently.

The two samples are separate measurements and are never added together.

### April to June 2026 (10 blocks)

42,128 of 42,147 transactions are Fully mapped. The other 19 weigh 21,038 WU, **0.06%** of the sample's 36,829,984 WU, and are left out. Each has one P2TR script-path input that no Migration template covers. One of the ten blocks (950000) is only about a quarter full, so today's figure is 9.20 blocks.

| Run | Post-quantum | Weight (WU) | × today | Blocks filled |
|---|---|---|---|---|
| today | no | 36,808,946 | 1.00× | 9.20 |
| `secp256k1` | no | 36,994,650 | 1.01× | 9.25 |
| `p521` | no | 44,367,570 | 1.21× | 11.09 |
| `shrincs-k1` | yes | 73,040,102 | 1.98× | 18.26 |
| `p521-shrincs-k1` | yes | 87,435,388 | 2.38× | 21.86 |
| `shrincs-stateless` | yes | 448,236,539 | 12.18× | 112.06 |
| `p521-shrincs-stateless` | yes | 462,631,825 | 12.57× | 115.66 |
| `ml-dsa-44` | yes | 300,345,720 | 8.16× | 75.09 |

By spend type, in WU, with the multiple of today in brackets:

| Spend type | Inputs | Today | `secp256k1` | `p521` | `shrincs-k1` | `p521-shrincs-k1` | `shrincs-stateless` | `p521-shrincs-stateless` | `ml-dsa-44` |
|---|---|---|---|---|---|---|---|---|---|
| P2WPKH | 50,217 | 13,626,257 | 15,014,883 (1.10×) | 20,137,017 (1.48×) | 40,223,817 (2.95×) | 50,217,000 (3.69×) | 302,808,510 (22.22×) | 312,801,693 (22.96×) | 197,905,197 (14.52×) |
| P2TR script-path single-key | 4,405 | 3,777,859 | 3,636,878 (0.96×) | 4,086,194 (1.08×) | 5,848,188 (1.55×) | 6,730,559 (1.78×) | 28,881,933 (7.65×) | 29,764,304 (7.88×) | 19,679,822 (5.21×) |
| P2PKH | 3,925 | 2,318,949 | 1,173,575 (0.51×) | 1,573,925 (0.68×) | 3,143,925 (1.36×) | 3,925,000 (1.69×) | 23,667,750 (10.21×) | 24,448,825 (10.54×) | 15,468,425 (6.67×) |
| P2TR key-path | 6,581 | 1,514,358 | 1,967,719 (1.30×) | 2,638,981 (1.74×) | 5,271,381 (3.48×) | 6,581,000 (4.35×) | 39,683,430 (26.20×) | 40,993,049 (27.07×) | 25,935,721 (17.13×) |
| P2SH-P2WPKH | 2,624 | 953,548 | 784,576 (0.82×) | 1,052,224 (1.10×) | 2,101,824 (2.20×) | 2,624,000 (2.75×) | 15,822,720 (16.59×) | 16,344,896 (17.14×) | 10,341,184 (10.84×) |
| P2WSH multisig | 1,130 | 470,724 | 490,680 (1.04×) | 759,138 (1.61×) | 1,661,250 (3.53×) | 2,188,072 (4.65×) | 13,687,950 (29.08×) | 14,214,772 (30.20×) | 10,136,684 (21.53×) |
| P2SH multisig | 241 | 292,982 | 106,705 (0.36×) | 165,997 (0.57×) | 360,231 (1.23×) | 476,744 (1.63×) | 2,959,044 (10.10×) | 3,075,557 (10.50×) | 2,239,331 (7.64×) |
| P2SH-P2WSH multisig | 290 | 159,423 | 124,211 (0.78×) | 191,313 (1.20×) | 409,533 (2.57×) | 541,266 (3.40×) | 3,332,544 (20.90×) | 3,464,277 (21.73×) | 2,536,459 (15.91×) |
| P2WSH contract | 231 | 96,755 | 101,303 (1.05×) | 141,733 (1.46×) | 295,121 (3.05×) | 374,376 (3.87×) | 2,308,286 (23.86×) | 2,387,541 (24.68×) | 1,546,753 (15.99×) |
| P2TR script-path multi-key | 115 | 50,107 | 46,422 (0.93×) | 70,188 (1.40×) | 163,388 (3.26×) | 209,767 (4.19×) | 1,381,745 (27.58×) | 1,428,124 (28.50×) | 894,772 (17.86×) |
| P2SH-P2WSH contract | 22 | 12,932 | 10,370 (0.80×) | 13,532 (1.05×) | 24,116 (1.86×) | 30,276 (2.34×) | 165,299 (12.78×) | 171,459 (13.26×) | 124,044 (9.59×) |
| coinbase | 10 | 5,428 | 5,428 (1.00×) | 5,428 (1.00×) | 5,428 (1.00×) | 5,428 (1.00×) | 5,428 (1.00×) | 5,428 (1.00×) | 5,428 (1.00×) |
| outputs and overhead | - | 13,529,624 | 13,531,900 (1.00×) | 13,531,900 (1.00×) | 13,531,900 (1.00×) | 13,531,900 (1.00×) | 13,531,900 (1.00×) | 13,531,900 (1.00×) | 13,531,900 (1.00×) |

### September 2026 (3 blocks)

All 14,692 transactions are Fully mapped, so nothing is left out (**0%** of 11,978,184 WU).

| Run | Post-quantum | Weight (WU) | × today | Blocks filled |
|---|---|---|---|---|
| today | no | 11,978,184 | 1.00× | 2.99 |
| `secp256k1` | no | 12,329,731 | 1.03× | 3.08 |
| `p521` | no | 14,764,401 | 1.23× | 3.69 |
| `shrincs-k1` | yes | 24,240,197 | 2.02× | 6.06 |
| `p521-shrincs-k1` | yes | 28,991,964 | 2.42× | 7.25 |
| `shrincs-stateless` | yes | 148,225,016 | 12.37× | 37.06 |
| `p521-shrincs-stateless` | yes | 152,976,783 | 12.77× | 38.24 |
| `ml-dsa-44` | yes | 99,287,351 | 8.29× | 24.82 |

By spend type, in WU, with the multiple of today in brackets:

| Spend type | Inputs | Today | `secp256k1` | `p521` | `shrincs-k1` | `p521-shrincs-k1` | `shrincs-stateless` | `p521-shrincs-stateless` | `ml-dsa-44` |
|---|---|---|---|---|---|---|---|---|---|
| P2WPKH | 18,203 | 4,936,589 | 5,442,697 (1.10×) | 7,299,403 (1.48×) | 14,580,603 (2.95×) | 18,203,000 (3.69×) | 109,764,090 (22.23×) | 113,386,487 (22.97×) | 71,738,023 (14.53×) |
| P2TR key-path | 2,015 | 463,891 | 602,485 (1.30×) | 808,015 (1.74×) | 1,614,015 (3.48×) | 2,015,000 (4.34×) | 12,150,450 (26.19×) | 12,551,435 (27.06×) | 7,941,115 (17.12×) |
| P2PKH | 662 | 391,245 | 197,938 (0.51×) | 265,462 (0.68×) | 530,262 (1.36×) | 662,000 (1.69×) | 3,991,860 (10.20×) | 4,123,598 (10.54×) | 2,608,942 (6.67×) |
| P2SH-P2WPKH | 1,035 | 376,148 | 309,465 (0.82×) | 415,035 (1.10×) | 829,035 (2.20×) | 1,035,000 (2.75×) | 6,241,050 (16.59×) | 6,447,015 (17.14×) | 4,078,935 (10.84×) |
| pay-to-anchor | 2,229 | 365,739 | 365,739 (1.00×) | 365,739 (1.00×) | 365,739 (1.00×) | 365,739 (1.00×) | 365,739 (1.00×) | 365,739 (1.00×) | 365,739 (1.00×) |
| P2WSH multisig | 397 | 164,433 | 171,539 (1.04×) | 265,063 (1.61×) | 578,697 (3.52×) | 762,001 (4.63×) | 4,761,897 (28.96×) | 4,945,201 (30.07×) | 3,529,187 (21.46×) |
| P2TR script-path single-key | 209 | 149,898 | 143,196 (0.96×) | 164,514 (1.10×) | 248,114 (1.66×) | 289,705 (1.93×) | 1,340,975 (8.95×) | 1,382,566 (9.22×) | 904,300 (6.03×) |
| P2WSH contract | 297 | 139,603 | 144,714 (1.04×) | 205,168 (1.47×) | 438,754 (3.14×) | 557,303 (3.99×) | 3,497,719 (25.05×) | 3,616,268 (25.90×) | 2,304,192 (16.51×) |
| P2SH multisig | 42 | 50,103 | 18,369 (0.37×) | 28,469 (0.57×) | 61,711 (1.23×) | 81,564 (1.63×) | 506,176 (10.10×) | 526,029 (10.50×) | 381,697 (7.62×) |
| P2SH-P2WSH multisig | 50 | 27,777 | 21,686 (0.78×) | 33,522 (1.21×) | 72,200 (2.60×) | 95,467 (3.44×) | 589,871 (21.24×) | 613,138 (22.07×) | 447,528 (16.11×) |
| P2SH-P2WSH contract | 12 | 6,532 | 5,139 (0.79×) | 6,839 (1.05×) | 12,295 (1.88×) | 15,613 (2.39×) | 85,501 (13.09×) | 88,819 (13.60×) | 66,365 (10.16×) |
| coinbase | 3 | 1,146 | 1,146 (1.00×) | 1,146 (1.00×) | 1,146 (1.00×) | 1,146 (1.00×) | 1,146 (1.00×) | 1,146 (1.00×) | 1,146 (1.00×) |
| P2TR script-path multi-key | 2 | 1,058 | 994 (0.94×) | 1,402 (1.33×) | 3,002 (2.84×) | 3,802 (3.59×) | 23,918 (22.61×) | 24,718 (23.36×) | 15,558 (14.71×) |
| outputs and overhead | - | 4,904,022 | 4,904,624 (1.00×) | 4,904,624 (1.00×) | 4,904,624 (1.00×) | 4,904,624 (1.00×) | 4,904,624 (1.00×) | 4,904,624 (1.00×) | 4,904,624 (1.00×) |

"Outputs and overhead" is what belongs to no input. It grows slightly because a transaction with no witness today gains the 2-byte segwit marker and flag. Outputs themselves are unchanged.

## Limits

- **secp256k1 and P-521 are not post-quantum.** Shor's algorithm breaks both, so the two smallest runs are not quantum-safe.
- **A secp256k1 leaf spend is open to a Short-exposure attack once broadcast.** P2MR hides the key until then, but the spend reveals it. The same goes for a P-521 leaf.
- **The k = 1 runs assume every key's first signature.** A stateful SHRINCS signature grows by 16 bytes with each earlier one, so keys that sign more than once cost more than shown.
- **Real use would be a mix, and no mix is modelled.** Any split between key types would be a number we made up.
- **A contract is priced as one leaf.** That usually overstates a contract whose branches would be split into separate leaves.
- **Spends with no script tree today are priced at depth one**, with one 32-byte sibling hash for a fallback leaf. A larger tree would cost more. P2TR script-path spends keep the depth they have.
- **The encodings are Hashstone's, except for P-521 + SHRINCS.** Waystone puts a type byte before each key, so its SHRINCS costs 1 WU more per key. Its P-521 signature is 1 byte shorter, so P-521 weighs the same in a Wallet spend and 1 WU more for each key that doesn't sign.
- **Thirteen blocks are a small sample**, and today's spends say nothing about how people would behave if spending cost more.
- **Both proposals are drafts and may change.** Waystone has no BIP draft that we found, so its sizes come from its proposal text (2026-12-17).

The layout of every migrated spend is in [`docs/migration-templates.md`](../migration-templates.md), and the reasons are in [ADR 0002](../adr/0002-templates-as-stated-assumptions.md).

## Sources and checks

Rechecked on 2026-12-26. No size had changed.

| Source | Version |
|---|---|
| Hashstone drafts | `bitcoin-hashstone/bips` PR #4 at `621d3bb` |
| SHRINCS (BIP 363) | `bitcoin/bips` PR #2407 at `19e3902` |
| P2MR (BIP 360) | `bitcoin/bips` at `1520e17`. Changes since 0.13.0 only reword it. |
| Waystone | proposal text, 2026-12-17 |

- The Second calculation finds **0 mismatches** on both samples, for every signer: each migrated input and each fully mapped transaction.
- For all seven runs, the migrated totals of the filtered samples below equal those of the full samples, and today's weights differ by exactly the partially mapped weight.
- pqweight recomputes each block's hash from its bytes and checks its merkle root and witness commitment.

## To reproduce

Run with the code at `559f97a`. `aggregate`'s totals already leave out partially mapped transactions, but its spend type split also counts their mapped inputs, so the samples are filtered first.

```sh
# April to June: heights 943000 to 955600, every 1,400
python scripts/fetch-blocks.py \
  00000000000000000000b4644da0b48256b69c3c50339c9970bf9e8459072492 \
  000000000000000000006c8c4e2292fc88ce9a68e1b4863110aab5dc12011cc8 \
  00000000000000000001f6d305f8449ca5e4f3d1c735a95089b6a379b48699eb \
  0000000000000000000110410e55bce6673ae494fc93430d1e900edde53e8380 \
  000000000000000000021c123d619d38860c90d11623b6b5cf2b3cf677f9b80d \
  000000000000000000010b93c9ea1c29fea277383f0f7d1f26de8b5802e885ff \
  000000000000000000011461eb9d250379c6ee29b69e62bce9880b524498ddb6 \
  00000000000000000000cbc4e840341ab4dd2e34e63dc4467be880a99e640119 \
  000000000000000000005fa7516dc0fe391e7c9c6904525631b6708fda71ff36 \
  0000000000000000000096a4825988f376713b46283185a71b79f0f6db2fff45 > q2.blocks

# September: heights 968211, 967209, 964185
python scripts/fetch-blocks.py \
  00000000000000000000116e273b1b0c7015a66630bc7a766477fd372ce85c6a \
  000000000000000000002e97fdfd7a01cf23b43cbde7e5383bfbcffb75f88769 \
  0000000000000000000131919206decda50cc26cbeedf725befecebe42d901f1 > sep.blocks

for s in q2 sep; do
  pqweight split-blocks $s.blocks > $s.txt
  # Which transactions are Fully mapped doesn't depend on the signer.
  pqweight migrate --scheme p521 --json-lines $s.txt > $s.jsonl
  python -c '
import json, sys
for tx, result in zip(open(sys.argv[1]), open(sys.argv[2])):
    if json.loads(result)["migrated"]:
        sys.stdout.write(tx)
' $s.txt $s.jsonl > $s.mapped.txt

  for k in secp256k1 p521 shrincs-k1 p521-shrincs-k1 shrincs-stateless p521-shrincs-stateless ml-dsa-44; do
    pqweight aggregate --scheme $k --json $s.mapped.txt > $s.$k.json
  done
  python scripts/second-calculation.py <path to pqweight> $s.txt
done
```

The tables add up the JSON's `breakdown` rows by `spend_type`, so multisig thresholds share a row. The dates and transaction counts of the blocks are in the two Coverage sample reports, [April to June](2026-q2-sample.md) and [September](2026-09-sample.md).
