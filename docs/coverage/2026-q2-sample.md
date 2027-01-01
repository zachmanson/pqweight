# Coverage check: April to June 2026 mainnet sample (31 March to 27 June)

The second Coverage sample, from ticket 08 (`.scratch/pq-migration/issues/08-second-coverage-sample.md`). Every earlier number came from one sample, `2026-09-sample.md`, which had a known skew: 160 of its 189 inscriptions were in one block. This sample checks whether that skew changes any conclusion, and counts the rare shapes that several backlog tickets were waiting on.

Measured with the code as of ticket 07 (slices 1 to 7). The September numbers below are that report's "After slice 7" numbers, which come from the same code.

## Sample

**Rule, fixed before any block was fetched:** 10 blocks at heights 943000 to 955600, every 1,400 blocks. That is roughly 3 months (the first block falls on 31 March, the rest in April to June), ending 2 months before the September sample begins, so a burst in any one week weighs against nine other blocks.

| Height | Hash | Time | Transactions |
|---|---|---|---|
| 943000 | `00000000000000000000b4644da0b48256b69c3c50339c9970bf9e8459072492` | 2026-03-31 01:41 UTC | 4257 |
| 944400 | `000000000000000000006c8c4e2292fc88ce9a68e1b4863110aab5dc12011cc8` | 2026-04-09 23:07 UTC | 3921 |
| 945800 | `00000000000000000001f6d305f8449ca5e4f3d1c735a95089b6a379b48699eb` | 2026-04-19 16:15 UTC | 3149 |
| 947200 | `0000000000000000000110410e55bce6673ae494fc93430d1e900edde53e8380` | 2026-04-29 21:26 UTC | 5654 |
| 948600 | `000000000000000000021c123d619d38860c90d11623b6b5cf2b3cf677f9b80d` | 2026-05-09 10:06 UTC | 5316 |
| 950000 | `000000000000000000010b93c9ea1c29fea277383f0f7d1f26de8b5802e885ff` | 2026-05-18 21:54 UTC | 639 |
| 951400 | `000000000000000000011461eb9d250379c6ee29b69e62bce9880b524498ddb6` | 2026-05-28 10:33 UTC | 4718 |
| 952800 | `00000000000000000000cbc4e840341ab4dd2e34e63dc4467be880a99e640119` | 2026-06-08 04:28 UTC | 3757 |
| 954200 | `000000000000000000005fa7516dc0fe391e7c9c6904525631b6708fda71ff36` | 2026-06-18 07:04 UTC | 4652 |
| 955600 | `0000000000000000000096a4825988f376713b46283185a71b79f0f6db2fff45` | 2026-06-27 03:54 UTC | 6084 |

Block 950000 is only about a quarter full (891,735 WU). The rule keeps it: it's a real block the rule picked.

To reproduce:

```
python scripts/fetch-blocks.py <the ten hashes> | pqweight split-blocks > sample.txt
pqweight aggregate --scheme ml-dsa-44 sample.txt
python scripts/shape-census.py <path to pqweight> sample.txt
```

The hex isn't committed (about 33 MB).

Checks on the sample itself:

- All 42,147 transactions parsed (0 parse errors). Per-block transaction counts match mempool.space's `tx_count`.
- The summed baseline Weight is 36,829,984. The ten blocks' reported weights sum to 36,833,304. The 3,320 WU difference is exactly 10 × (80-byte header + 3-byte transaction count) × 4.

### Verified blocks

Ticket 14 (`.scratch/pq-migration/issues/14-block-parsing.md`). Re-run with the ticket 14 code from the raw blocks, so each block is checked rather than assumed: its transactions hash to the header's merkle root and its coinbase's witness commitment matches. Every block passed, the hashes computed from the blocks' own bytes are the hashes listed above, and the transaction count, baseline and migrated Weight and partially mapped baseline weight equal this report's, as does `aggregate` on the same blocks split one transaction per line.

```
python scripts/fetch-blocks.py <the ten hashes> > blocks.txt
pqweight aggregate --scheme ml-dsa-44 --blocks blocks.txt
```

| Height | Hash computed from the block's bytes | Transactions | Block weight | Migrated Block weight (ML-DSA-44) | × the 4,000,000 WU limit |
|---|---|---|---|---|---|
| 943000 | `00000000000000000000b4644da0b48256b69c3c50339c9970bf9e8459072492` | 4,257 | 3,993,518 | - (2 partially mapped) | - |
| 944400 | `000000000000000000006c8c4e2292fc88ce9a68e1b4863110aab5dc12011cc8` | 3,921 | 3,993,489 | - (7 partially mapped) | - |
| 945800 | `00000000000000000001f6d305f8449ca5e4f3d1c735a95089b6a379b48699eb` | 3,149 | 3,993,541 | - (9 partially mapped) | - |
| 947200 | `0000000000000000000110410e55bce6673ae494fc93430d1e900edde53e8380` | 5,654 | 3,993,678 | 34,030,127 | 8.5× |
| 948600 | `000000000000000000021c123d619d38860c90d11623b6b5cf2b3cf677f9b80d` | 5,316 | 3,993,577 | - (6 partially mapped) | - |
| 950000 | `000000000000000000010b93c9ea1c29fea277383f0f7d1f26de8b5802e885ff` | 639 | 891,735 | 4,603,646 | 1.2× |
| 951400 | `000000000000000000011461eb9d250379c6ee29b69e62bce9880b524498ddb6` | 4,718 | 3,993,893 | - (28 partially mapped) | - |
| 952800 | `00000000000000000000cbc4e840341ab4dd2e34e63dc4467be880a99e640119` | 3,757 | 3,993,800 | - (15 partially mapped) | - |
| 954200 | `000000000000000000005fa7516dc0fe391e7c9c6904525631b6708fda71ff36` | 4,652 | 3,993,414 | - (7 partially mapped) | - |
| 955600 | `0000000000000000000096a4825988f376713b46283185a71b79f0f6db2fff45` | 6,084 | 3,992,659 | - (2 partially mapped) | - |

A block's migrated weight is its header and transaction count plus every transaction's migrated weight. A block with any partially mapped transaction has none (the all-or-nothing rule), which is why most rows show `-`. Over the limit means these transactions wouldn't fit in one block after migration, not that the block is invalid. The Block weights sum to the blocks' reported weights above.

## Thresholds, set before the run

Written into ticket 08 (decision 4) before any block was fetched, so the numbers couldn't move the bar. (The decisions were committed to git in the same session as the results, so history alone doesn't prove the order.)

- **Ticket 18 (positional signatures), ticket 20 (P2SH misfiled as P2PK), the annex rule (ticket 05, decision 6):** any occurrence in either sample reopens the ticket.
- **Ticket 09 (`multi_a` and other multi-key leaves), ticket 16 (bare P2SH non-multisig):** reopen if the shape reaches 0.5% of Input weight in either sample. Below that, it stays in the backlog.

One clarification, made when the census was written: ticket 18 is about the single-key template choosing the signature by size, so its count is only for leaves with **one** signature check. A two-key leaf has two 64-byte signatures on its stack legitimately, and it's Unmapped for its leaf shape, not because of the size rule. Read literally ("script-path stacks with more than one 64 or 65-byte item"), September has 2 such inputs: its two two-key leaves.

## Coverage, side by side

| | September 2026 (3 blocks) | April to June 2026 (10 blocks) |
|---|---|---|
| Transactions | 14,692 | 42,147 |
| Mapped inputs | 25,154 of 25,156 (99.99%) | 69,676 of 69,810 (99.81%) |
| Mapped Input weight | 7,073,104 of 7,074,162 WU (99.985%) | 23,229,215 of 23,296,294 WU (99.71%) |
| Unmapped Input weight | 1,058 WU (0.015%) | 67,079 WU (0.29%) |
| Fully mapped transactions | 14,690 (99.99%) | 42,071 (99.82%) |
| Partially mapped baseline weight | 3,613 WU (0.03%) | 118,182 WU (0.32%) |

Unmapped is P2TR script-path only in both samples: 2 inputs in September, 134 here. No other Unmapped reason occurred. The all-or-nothing migrated-total rule still leaves out almost nothing (0.32% of baseline Weight, well under the 5% the September report set for revisiting it).

### Mapped and Unmapped, by Baseline spend type

Share of each sample's Input weight, largest first in the new sample:

| Baseline spend type | Sept inputs | Sept % of Input weight | Apr-Jun inputs | Apr-Jun % of Input weight | Growth at ML-DSA-44 (Apr-Jun) |
|---|---|---|---|---|---|
| P2WPKH | 18,203 | 69.8% | 50,217 | 58.5% | 14.4× |
| P2TR script-path single-key | 209 | 2.1% | 4,405 | 16.2% | 5.2× |
| P2PKH | 662 | 5.5% | 3,925 | 10.0% | 6.6× |
| P2TR key-path | 2,015 | 6.6% | 6,581 | 6.5% | 17.0× |
| P2SH-P2WPKH | 1,035 | 5.3% | 2,624 | 4.1% | 11.0× |
| All multisig | 489 (10 thresholds) | 3.4% | 1,661 (11 thresholds) | 4.0% | 16.1× |
| P2WSH contract | 297 | 2.0% | 231 | 0.4% | 15.9× |
| P2SH-P2WSH contract | 12 | 0.1% | 22 | 0.1% | 9.8× |
| pay-to-anchor | 2,229 | 5.2% | 0 | 0.0% | - |
| coinbase | 3 | 0.0% | 10 | 0.0% | 1.0× |
| Unmapped: P2TR script-path | 2 | 0.0% | 134 | 0.3% | - |

2-of-3 is again the most common multisig threshold (1,241 of 1,661 inputs across all three wrappers), followed by 2-of-2 (248).

### Fully mapped totals

| Parameter set | Sept ratio | Apr-Jun migrated weight | Apr-Jun baseline weight of the same transactions | Apr-Jun ratio |
|---|---|---|---|---|
| ML-DSA-44 | 8.23× | 297,094,263 | 36,711,802 | 8.09× |
| Falcon-512 | 3.92× | 141,381,600 | 36,711,802 | 3.85× |
| SLH-DSA-128s | 16.40× | 592,008,079 | 36,711,802 | 16.13× |

At ML-DSA-44 the ten blocks would fill about 74. **The headline ratio moved by less than 2% between samples**, even though the mix underneath changed a lot (below). The ratios are the most stable result the project has.

### Key exposure and Added weight

ML-DSA-44:

| Key exposure | Sept share of Added weight | Apr-Jun mapped inputs | Apr-Jun baseline Input weight | Apr-Jun migrated Input weight | Apr-Jun Added weight | Apr-Jun share | Apr-Jun Unmapped inputs (weight) |
|---|---|---|---|---|---|---|---|
| Exposed in output | 9.4% | 10,986 | 5,292,217 | 45,365,465 | 40,073,248 | 15.4% | 134 (67,079) |
| Hashed until spend | 90.6% | 58,680 | 17,931,570 | 238,357,871 | 220,426,301 | 84.6% | 0 |
| No key | 0.0% | 10 | 5,428 | 5,428 | 0 | 0.0% | 0 |
| Undetermined | - | 0 | 0 | 0 | 0 | - | 0 |

Added weight of the Exposed in output row at each parameter set:

| Parameter set | Sept Exposed in output | Sept all inputs | Sept share | Apr-Jun Exposed in output | Apr-Jun all inputs | Apr-Jun share |
|---|---|---|---|---|---|---|
| ML-DSA-44 | 8,155,056 | 86,537,177 | 9.4% | 40,073,248 | 260,499,549 | 15.4% |
| Falcon-512 | 3,331,200 | 34,921,229 | 9.5% | 16,244,614 | 104,715,309 | 15.5% |
| SLH-DSA-128s | 17,393,208 | 184,410,309 | 9.4% | 85,700,348 | 555,550,403 | 15.4% |

**The exposed-first result is not stable.** Migrating only Exposed in output inputs takes the ten blocks from 36.8 million WU to about 76.9 million (19.2 blocks' worth), against 74 if everything migrates. That's about 15% of the full cost here, against 9.4% in September. The reason is P2TR script-path single-key: 22.8% of today's mapped Input weight is Exposed in output here, against 8.7% in September, almost all of it data-envelope leaves. Because those carry their data unchanged, the exposed group grows only 8.6× here (against 13.3× for Hashed until spend), where in September it grew slightly faster than the rest. Treat "migrating exposed keys first costs about a tenth" as one sample's answer. Across these two samples it's between a tenth and a sixth, and it tracks envelope activity.

## Census

`scripts/shape-census.py` on both samples. Bucket membership comes from `pqweight migrate --json`. In both samples its Unmapped P2TR script-path row matches `aggregate` exactly (2 inputs, 1,058 WU; 134 inputs, 67,079 WU), and its total Input weight matches the sum of `aggregate`'s rows.

| Shape (deciding ticket) | Sept inputs | Sept Input weight | Apr-Jun inputs | Apr-Jun Input weight | Apr-Jun % of Input weight |
|---|---|---|---|---|---|
| `multi_a` leaves, `CHECKSIGADD` (09) | 0 | 0 | 109 | 46,933 | 0.20% |
| Other multi-key leaves (09) | 2 | 1,058 | 25 | 20,146 | 0.09% |
| Bare P2SH non-multisig (16) | 0 | 0 | 0 | 0 | 0% |
| One-check leaf with more than one 64 or 65-byte stack item (18) | 0 | 0 | 0 | 0 | 0% |
| Taproot spend with an annex (05, decision 6) | 0 | 0 | 0 | 0 | 0% |
| P2PK whose spent output is P2SH (20) | 0 | 0 | 0 | 0 | 0% |

Every Unmapped P2TR script-path input in both samples is a multi-key leaf. The 18 row counts only leaves with one signature check (see Thresholds). The annex and 18 rows look only at inputs pqweight files as a taproot spend. No input was filed P2PK in either sample, so ticket 20's check had nothing to look up.

## Verdicts

- **Ticket 09: stays in the backlog.** `multi_a` and other multi-key leaves together are 0.29% of Input weight here, below 0.5%. It is the only deciding shape that turned up, and it grew from 2 inputs to 134, so it's the one to watch in a third sample.
- **Ticket 16: stays in the backlog.** No bare P2SH non-multisig spend in either sample.
- **Ticket 18: stays wontfix.** No one-check leaf with more than one 64 or 65-byte item. The only stacks matching the literal wording are multi-key leaves, which ticket 09 covers.
- **Ticket 20: stays wontfix.** No occurrence.
- **Annex rule (ticket 05, decision 6): unchanged.** No annex in either sample.

## What differs from September

- **No pay-to-anchor at all.** September's 2,229 were mostly rune-mint chains. These ten blocks create and spend no anchor outputs. The September report already called pay-to-anchor's share unstable; it swung from 5.2% of Input weight to zero.
- **Data envelopes are bigger, and still bursty.** P2TR script-path single-key is 16.2% of Input weight, against 2.1%. It is not one protocol: block 948600 holds 2,739 spends of a `TACIT` envelope (`<key> CHECKSIG OP_FALSE OP_IF "TACIT" … OP_ENDIF`), block 943000 holds 1,213 `ord` inscriptions, and block 944400 has only 31 script-path spends (19 of them inscriptions) but 1.33 million WU of them. Blocks 944400 and 948600 alone carry 67% of the sample's script-path weight. Spreading the blocks over 3 months didn't avoid bursts; it caught different ones.
- **P2WSH contract is smaller** (0.4% against 2.0%). September's hashlock/CLTV service was one service's traffic, as its report warned.
- **`multi_a` shows up.** The 109 `multi_a` inputs are in 6 of the 10 blocks, with 53 in block 951400 and 25 in 952800. It's in more blocks than any one burst, but still uneven.

## BIP 360 0.12.0: depth-zero leaves spend at depth 1 (2026-12-04)

Weight-table ticket 01 (`.scratch/weight-table/issues/01-p2mr-depth-one.md`). BIP 360 0.12.0 (2026-06-18) makes a depth-zero P2MR script tree anyone-can-spend, so the P2TR script-path template now migrates a depth-zero leaf to a 33-byte depth-1 control block instead of a 1-byte one (+32 WU per such input). See `2026-09-sample.md` and ADR 0002 for the rule. The tables above are from before this change and stay as they were.

Same ten blocks, `pqweight aggregate --json --blocks` at `4f99825` (before) and with the fix (after). **4,374 of the 4,405** P2TR script-path single-key inputs are depth zero (data-envelope leaves are almost all one-leaf trees), so Added weight grows by exactly 4,374 × 32 = 139,968 WU at every parameter set. Nothing changes Baseline spend type or Unmapped reason. Fully mapped migrated weight grows by less, 139,264 = 4,352 × 32, because 22 of the depth-zero inputs are in partially mapped transactions, which have no migrated weight.

| Parameter set | Added weight before | Added weight after | Fully mapped ratio before | Fully mapped ratio after | Exposed in output share before | Exposed in output share after |
|---|---|---|---|---|---|---|
| ML-DSA-44 | 260,499,549 | 260,639,517 | 8.09× (297,094,263 / 36,711,802) | 8.10× (297,233,527 / 36,711,802) | 15.38% | 15.43% |
| Falcon-512 | 104,715,309 | 104,855,277 | 3.85× (141,381,600) | 3.85× (141,520,864) | 15.51% | 15.63% |
| SLH-DSA-128s | 555,550,403 | 555,690,371 | 16.13× (592,008,079) | 16.13× (592,147,343) | 15.43% | 15.45% |

The P2TR script-path single-key inputs now grow 5.25× at ML-DSA-44 (3,777,859 to 19,819,790 WU) instead of 5.21×. The two fully mapped blocks migrate to 34,034,799 WU (block 947200, 8.5× the limit) and 4,603,870 WU (block 950000, 1.2×), instead of 34,030,127 and 4,603,646. Migrating only Exposed in output inputs now takes the ten blocks to about 77.0 million WU (19.3 blocks' worth) instead of 76.9 million.

**No conclusion in this report changes.** This sample has 22 times as many depth-zero leaves as September, and still the headline ratio moves by less than 0.1%: 32 WU is small next to the 3,700 or so each PQ signature and key add. The Second calculation, with the same rule, finds 0 mismatches on the sample.

## Pricing regimes (2026-12-04)

Weight-table ticket 04 (`.scratch/weight-table/issues/04-aggregate-regimes.md`). `aggregate` now prices the fully mapped transactions under each Pricing regime: (a) today's weight; (b) PQ signature bytes at 4/6 WU (ajtowns' 1:6 example); (c) PQ signatures moved to a separate pqdata area of 10,000,000 bytes per block, outside the 4,000,000 WU limit (ajtowns' sizing). (b) and (c) are hypotheticals, not proposals. The exact rules are in `docs/migration-templates.md`, "Pricing regimes on migrated transactions". See `2026-09-sample.md` for what each regime does to the figures.

Same ten blocks, `pqweight aggregate --json --fee-rate 10` at every parameter set: 42,071 fully mapped transactions, 36,711,802 WU today (9.18 blocks). Columns as in the September report.

| Parameter set | (a) WU | (b) WU | (c) WU | (c) pqdata bytes | Blocks needed (a) / (b) / (c) | × today (a) / (b) / (c) |
|---|---|---|---|---|---|---|
| ML-DSA-44 | 297,233,527 | 239,593,978 | 124,020,526 | 173,213,001 | 74.3 / 59.9 / 31.0 | 8.10× / 6.53× / 3.38× |
| ML-DSA-65 | 407,550,910 | 328,700,749 | 170,785,966 | 236,764,944 | 101.9 / 82.2 / 42.7 | 11.10× / 8.95× / 4.65× |
| ML-DSA-87 | 548,536,216 | 438,294,090 | 217,551,406 | 330,984,810 | 137.1 / 109.6 / 54.4 | 14.94× / 11.94× / 5.93× |
| Falcon-512 | 141,520,864 | 125,650,750 | 93,696,061 | 47,824,803 | 35.4 / 31.4 / 23.4 | 3.85× / 3.42× / 2.55× |
| SLH-DSA-128s | 592,147,343 | 404,973,350 | 30,331,010 | 561,816,333 | 148.0 / 101.2 / 56.2* | 16.13× / 11.03× / 6.12×* |
| SLH-DSA-128f | 1,252,115,327 | 844,925,375 | 30,331,010 | 1,221,784,317 | 313.0 / 211.2 / 122.2* | 34.11× / 23.02× / 13.31×* |

\* The pqdata area, not weight, is the binding limit.

2026-12-05: pqdata bytes now count each signature's 3-byte length prefix, which (c) moves out of the witness along with the signature (it had been dropped from both counts). Rerun on the same blocks: only the pqdata bytes column and the Falcon-512 row of the 100 kB table below changed; every weight, blocks figure, ratio and binding limit is the same.

**ajtowns' 100 kB per-transaction pqdata cap is not applied**, as in September (see that report for why it matters):

| Parameter set | Transactions over 100 kB of pqdata (of 42,071) | Their share of the pqdata bytes |
|---|---|---|
| ML-DSA-44 | 109 | 25.2% |
| ML-DSA-65 | 139 | 26.7% |
| ML-DSA-87 | 175 | 27.9% |
| Falcon-512 | 42 | 17.5% |
| SLH-DSA-128s | 259 | 29.9% |
| SLH-DSA-128f | 707 | 34.9% |

**Every figure is within 2% of September's**, as the (a) ratios were: (b) 6.53× vs 6.63× and (c) 3.38× vs 3.43× at ML-DSA-44, (c) 6.12× vs 6.22× at SLH-DSA-128s. The same limit binds in both samples for every parameter set. The Second calculation finds 0 mismatches on this sample, per transaction and in `aggregate`'s regime totals.

## After ticket 09: multi-key tapscript leaves (2026-12-09)

Ticket 09 (`.scratch/pq-migration/issues/09-multi-a-leaves.md`) replaced slice 5's single-key leaf rule with one rule for every tapscript leaf: each `OP_CHECKSIG`, `OP_CHECKSIGVERIFY` or `OP_CHECKSIGADD` must come right after a direct 32-byte push (the key), every 64 or 65-byte stack item is a signature, there can't be more signatures than keys, and every other byte is carried unchanged. A leaf with one check keeps the label P2TR script-path single-key. Two or more is the new **P2TR script-path multi-key**. Same ten blocks, `pqweight aggregate --json` at `99edad2` (before) and with the change (after).

**Done under the 0.5% bar on purpose.** Ticket 08 set the bar for a new template at 0.5% of Input weight, and the multi-key leaves here are 0.29%. Ticket 09 went ahead anyway (its decision 1): it was the last open ticket, the template is a small extension of slice 5's, `multi_a` is how tapscript does multisig, and the shape grew from 2 inputs in September to 134 here.

**115 of the 134** Unmapped P2TR script-path inputs are now mapped as multi-key: all 109 `multi_a` leaves (every one 2-of-2, `<key> CHECKSIG <key> CHECKSIGADD OP_2 NUMEQUAL`, both keys signing), 3 three-key chains (`<key> CHECKSIGVERIFY <key> CHECKSIGVERIFY <key> CHECKSIG`) and 3 two-key chains of September's shape. No other input changed Baseline spend type: the 4,405 single-key inputs and their weights are the same, so no empty-signature leaf turned up.

**19 inputs (16,972 WU, 0.07% of Input weight) fail the key rule and stay Unmapped.** All 19 have one leaf shape from one protocol: `<12> TOALTSTACK <32> TOALTSTACK <20> TOALTSTACK <32> DUP HASH256 <32> EQUALVERIFY CHECKSIGVERIFY <32> CHECKSIGVERIFY HASH160 <20> EQUALVERIFY DEPTH OP_1 NUMEQUAL IF … ENDIF`. The first key is pushed, duplicated and checked against a hash before its `CHECKSIGVERIFY`, so the op right before that check is `EQUALVERIFY`, not the key. Keys that aren't directly before their check op are out of scope (ticket 09, decision 2: a 32-byte push elsewhere in a leaf can be a hash as easily as a key). The census counts the same 19 as "other multi-key leaf".

| | Before | After |
|---|---|---|
| Mapped inputs | 69,676 of 69,810 (99.81%) | 69,791 (99.97%) |
| Mapped Input weight | 23,229,215 of 23,296,294 WU (99.71%) | 23,279,322 WU (99.93%) |
| Unmapped Input weight | 67,079 WU (0.29%) | 16,972 WU (0.07%) |
| Fully mapped transactions | 42,071 of 42,147 (99.82%) | 42,128 (99.95%) |
| Partially mapped baseline weight | 118,182 WU (0.32%) | 21,038 WU (0.06%) |

Fully mapped totals (the 57 transactions that joined add 97,144 WU of baseline):

| Parameter set | Migrated weight before | Migrated weight after | Ratio before | Ratio after | Exposed in output share of Added weight before / after |
|---|---|---|---|---|---|
| ML-DSA-44 | 297,233,527 (of 36,711,802) | 298,295,564 (of 36,808,946) | 8.10× | 8.10× | 15.43% / 15.70% |
| Falcon-512 | 141,520,864 | 142,005,947 | 3.85× | 3.86× | 15.63% / 15.90% |
| SLH-DSA-128s | 592,147,343 | 594,314,070 | 16.13× | 16.15× | 15.45% / 15.72% |

The multi-key inputs grow 17.9× at ML-DSA-44 (50,107 to 894,932 WU), close to 2-of-2 P2WSH multisig (20.0×) and above P2TR key-path (17.0×): almost all of their bytes are keys and signatures. Pricing regimes at ML-DSA-44, after: (a) 298,295,564, (b) 240,441,462, (c) 124,438,045 WU with 173,857,519 pqdata bytes; blocks needed 74.6 / 60.1 / 31.1, against 74.3 / 59.9 / 31.0 before.

**No conclusion in this report changes.** Every figure moves by under 0.3%. The Second calculation, which now builds the multi-key template from `docs/migration-templates.md`, finds 0 mismatches on this sample and the Fixtures at all six parameter sets.

## Weight differential (2026-12-09)

Ticket `.scratch/sample-checks/issues/01-weight-differential.md`. Every block was parsed again by `rust-bitcoin` and compared with pqweight. Per block: Block weight, block hash, and how the block splits into transactions (same count, same bytes in each). Per transaction: Weight, stripped size, total size and txid. A wtxid is the hash of the transaction's full bytes, so the same-bytes check already covers it. Per input: **Input weight**, built from `rust-bitcoin`'s own per-input sizes, not from pqweight's helpers. Every Added weight figure in this report is built from Input weight, which no whole-transaction check covers: a bug that moved bytes between an input and transaction overhead would pass all of them.

```
python scripts/fetch-blocks.py <the ten hashes> > blocks.txt
cargo run --release --example weight-differential -- blocks.txt
```

| Blocks | Transactions | Inputs | Mismatches |
|---|---|---|---|
| 10 | 42,147 | 69,810 | 0 |

No mismatches, so nothing was fixed or allow-listed. `rust-bitcoin` also checked each block's merkle root and witness commitment itself. This shows two parsers agree on the bytes, not that either matches Core: like the Second calculation, it is never an Oracle.

## Prevout check (2026-12-10)

Ticket `.scratch/sample-checks/issues/02-prevout-check.md`, run the same way as in the September report's Prevout check section: every non-coinbase input's Baseline spend type or Unmapped reason against the output it spends, the output's type read from its bytes by `rust-bitcoin`, and the commitment checked wherever the spend reveals one.

```
python scripts/fetch-blocks.py <the ten hashes> > blocks.txt
python scripts/fetch-prevouts.py <the ten hashes> > prevouts.jsonl
cargo run --release --example prevout-check -- blocks.txt prevouts.jsonl
```

| Spend type | Inputs | Commitment checked | Type only |
|---|---|---|---|
| P2WPKH | 50,217 | 50,217 | 0 |
| P2TR key-path | 6,581 | 0 | 6,581 |
| P2TR script-path single-key | 4,405 | 4,405 | 0 |
| P2PKH | 3,925 | 3,925 | 0 |
| P2SH-P2WPKH | 2,624 | 2,624 | 0 |
| P2WSH multisig | 1,130 | 1,130 | 0 |
| P2SH-P2WSH multisig | 290 | 290 | 0 |
| P2SH multisig | 241 | 241 | 0 |
| P2WSH contract | 231 | 231 | 0 |
| P2TR script-path multi-key | 115 | 115 | 0 |
| P2SH-P2WSH contract | 22 | 22 | 0 |
| Unmapped: P2TR script-path | 19 | 19 | 0 |
| **All** | **69,800** | **63,219** | **6,581** |

The 10 coinbase inputs spend no output and were skipped. **0 mismatches**, so nothing was fixed or allow-listed. All 19 Unmapped inputs spend P2TR outputs, and each one's leaf and control block parse and commit to the output key, so they really are script-path spends that no template maps. Only P2TR key-path spends are type only: they reveal a signature and nothing the output commits to. This sample has no pay-to-anchor spends. Like the Second calculation, this is never an Oracle.

## BIP 360 0.13.0: depth-zero leaves stay at depth zero (2026-12-25)

New-key-types ticket 01 (`.scratch/new-key-types/issues/01-depth-zero-leaves.md`). BIP 360 0.13.0 (2026-12-04) executes a depth-zero leaf like any other, so a single-leaf spend now migrates to a 1-byte control block instead of 33, 32 WU less per such input. See `2026-09-sample.md` and ADR 0002 for the rule. The sections above are from before this change and stay as they were.

Same ten blocks, refetched by the hashes above, `pqweight aggregate --json --blocks` at `c489d75` (before) and with the change (after). **4,374 of the 4,405** P2TR script-path single-key inputs and **5 of the 115** multi-key ones are depth zero, all in fully mapped transactions, so Added weight and fully mapped migrated weight both fall by exactly 4,379 × 32 = 140,128 WU, at all six parameter sets and, for migrated weight, under every Pricing regime. No input changed Baseline spend type or Unmapped reason.

| Parameter set | Added weight before | Added weight after | Fully mapped ratio before | Fully mapped ratio after | Exposed in output share before | Exposed in output share after |
|---|---|---|---|---|---|---|
| ML-DSA-44 | 261,484,342 | 261,344,214 | 8.10× (298,295,564 / 36,808,946) | 8.10× (298,155,436 / 36,808,946) | 15.70% | 15.66% |
| Falcon-512 | 105,194,725 | 105,054,597 | 3.86× (142,005,947) | 3.85× (141,865,819) | 15.90% | 15.79% |
| SLH-DSA-128s | 557,502,848 | 557,362,720 | 16.15× (594,314,070) | 16.14× (594,173,942) | 15.72% | 15.70% |

The P2TR script-path single-key inputs grow 5.21× at ML-DSA-44 (3,777,859 to 19,679,822 WU) instead of 5.25×. Pricing regimes at ML-DSA-44, after: (a) 298,155,436, (b) 240,301,334, (c) 124,297,917 WU with 173,857,519 pqdata bytes; blocks needed 74.5 / 60.1 / 31.1, against 74.6 / 60.1 / 31.1 before.

**No conclusion in this report changes.** The headline ratio moves by less than 0.1%. The Second calculation, with the same rule, finds 0 mismatches on this sample and the Fixtures for all nine signers.

## Wallet spends migrate to a P2MR leaf spend (2026-12-25)

New-key-types ticket 02 (`.scratch/new-key-types/issues/02-wallet-spends-as-p2mr.md`). P2WPKH, P2SH-P2WPKH, P2PKH and P2TR key-path inputs now migrate to a depth-one P2MR leaf spend instead of the `[signature, key]` lower bound. See `2026-09-sample.md` and ADR 0002 for the rule. The sections above are from before this change and stay as they were.

Same ten blocks, `pqweight aggregate --json --blocks` at `d4a6965` (before) and with the change (after). **63,347 inputs** change: 50,217 P2WPKH, 6,581 P2TR key-path, 3,925 P2PKH and 2,624 P2SH-P2WPKH, all in fully mapped transactions. Added weight and fully mapped migrated weight both rise by 63,347 × 38 − 2,624 × 92 = 2,165,778 WU at ML-DSA and Falcon-512, or 63,347 × 36 − 2,624 × 92 = 2,039,084 at SLH-DSA, and migrated weight rises by the same under every Pricing regime. No input changed Baseline spend type, Unmapped reason or Key exposure.

| Parameter set | Added weight before | Added weight after | Fully mapped ratio before | Fully mapped ratio after | Exposed in output share before | Exposed in output share after |
|---|---|---|---|---|---|---|
| ML-DSA-44 | 261,344,214 | 263,509,992 | 8.10× (298,155,436 / 36,808,946) | 8.16× (300,321,214 / 36,808,946) | 15.66% | 15.62% |
| Falcon-512 | 105,054,597 | 107,220,375 | 3.85× (141,865,819) | 3.91× (144,031,597) | 15.79% | 15.70% |
| SLH-DSA-128s | 557,362,720 | 559,401,804 | 16.14× (594,173,942) | 16.20× (596,213,026) | 15.70% | 15.69% |

Growth per spend type at ML-DSA-44, before and after: P2WPKH 14.38× and 14.52×, P2TR key-path 16.96× and 17.13×, P2PKH 6.61× and 6.67×, P2SH-P2WPKH 10.99× and 10.84×. Pricing regimes at ML-DSA-44, after: (a) 300,321,214, (b) 242,467,112, (c) 126,463,695 WU with the same 173,857,519 pqdata bytes. Blocks needed 75.1 / 60.6 / 31.6, against 74.5 / 60.1 / 31.1 before.

**No conclusion in this report changes**: the ratios rise by about 0.06, as in September. At a 64-byte signature and a 32-byte key the old template put this sample at 0.95× today's weight; it is now 1.00×.

The Second calculation, with the same rule, finds 0 mismatches on this sample and the Fixtures for all nine signers.

## Multisig and contracts migrate to a P2MR leaf (2026-12-26)

New-key-types ticket 05 (`.scratch/new-key-types/issues/05-multisig-and-contracts-as-p2mr.md`). Multisig and contract inputs now migrate to a depth-one P2MR leaf with an empty scriptSig, instead of today's P2WSH layout with keys and signatures swapped in. See `2026-09-sample.md` and ADR 0002 for the rule. The sections above are from before this change and stay as they were.

Same ten blocks, `pqweight aggregate --json` at `8cf8b1f` (before) and with the change (after). **1,914 inputs** change: 1,130 P2WSH, 290 P2SH-P2WSH and 241 P2SH multisig, 231 P2WSH and 22 P2SH-P2WSH contracts, all in fully mapped transactions. Added weight and fully mapped migrated weight both rise by exactly 24,506 WU for all 13 signers and under every Pricing regime. No input changed Baseline spend type, Multisig threshold, Unmapped reason or Key exposure.

Input weight at `secp256k1`:

| Spend type | Inputs | Today | Migrated before | Migrated after | × today before | × today after |
|---|---|---|---|---|---|---|
| P2WSH multisig | 1,130 | 470,724 | 450,236 | 490,680 | 0.96× | 1.04× |
| P2SH-P2WSH multisig | 290 | 159,423 | 154,384 | 124,211 | 0.97× | 0.78× |
| P2SH multisig | 241 | 292,982 | 97,992 | 106,705 | 0.33× | 0.36× |
| P2WSH contract | 231 | 96,755 | 93,449 | 101,303 | 0.97× | 1.05× |
| P2SH-P2WSH contract | 22 | 12,932 | 12,702 | 10,370 | 0.98× | 0.80× |

| Signer | Added weight before | Added weight after | Fully mapped ratio before | Fully mapped ratio after | Exposed in output share before | Exposed in output share after |
|---|---|---|---|---|---|---|
| secp256k1 | 158,922 | 183,428 | 1.00× (36,970,144 / 36,808,946) | 1.01× (36,994,650 / 36,808,946) | 194.24% | 168.29% |
| ML-DSA-44 | 263,509,992 | 263,534,498 | 8.16× (300,321,214) | 8.16× (300,345,720) | 15.62% | 15.62% |
| Falcon-512 | 107,220,375 | 107,244,881 | 3.91× (144,031,597) | 3.91× (144,056,103) | 15.70% | 15.70% |
| SLH-DSA-128s | 559,401,804 | 559,426,310 | 16.20× (596,213,026) | 16.20× (596,237,532) | 15.69% | 15.69% |

The share is over 100% at `secp256k1` because the Hashed until spend inputs shrink in total there: P2PKH and P2SH save more scriptSig than the other types gain. Since 2026-12-27 `aggregate` prints `-` for such a table instead of a share; these figures come from the `--json` Added weights.

Pricing regimes at ML-DSA-44, after: (a) 300,345,720, (b) 242,491,618, (c) 126,488,201 WU with the same 173,857,519 pqdata bytes. Blocks needed round to the same 75.1 / 60.6 / 31.6.

**No conclusion in this report changes.** The Second calculation, with the same rule, finds 0 mismatches on this sample and the Fixtures for all 13 signers.

## Assumptions

Same as the September report's Assumptions section, including the P2TR leaf recognition rule added there by ticket 09 (in a P2TR script-path leaf, every 32-byte push directly before `CHECKSIG`, `CHECKSIGVERIFY` or `CHECKSIGADD` is a public key and every 64 or 65-byte stack item is a signature; all other bytes are carried unchanged), plus the census script's own heuristics:

- A leaf with any `OP_CHECKSIGADD` is `multi_a`. A leaf with two or more `CHECKSIG`/`CHECKSIGVERIFY`/`CHECKSIGADD` ops is multi-key.
- An annex is a last witness item starting `0x50` in a witness of 2 or more items.
- The census pre-filter skips transactions whose inputs are all non-taproot segwit or plain P2PKH (two pushes, the second a 33 or 65-byte key). Its Unmapped P2TR script-path totals match `aggregate` in both samples, and `aggregate` reports no P2SH non-multisig and no P2PK in either, so the filter dropped nothing the census counts.
