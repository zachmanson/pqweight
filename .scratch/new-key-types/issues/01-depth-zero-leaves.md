# 01: Depth-zero leaves stay at depth zero

**What to build:** a real single-leaf P2TR script-path spend migrates to a depth-zero P2MR spend, 32 WU per input less than now. BIP 360 0.13.0 (2026-12-04) restored normal execution of depth-zero leaves, which 0.12.0 had made anyone-can-spend. Spec decisions 1 and 2.

**Blocked by:** None (can start immediately)

**Status:** done (2026-12-25)

- [x] k = 0 single-key and multi-key leaves get a 1-byte control block; k >= 1 results don't change.
- [x] ML-DSA-44 on the `p2tr-scriptpath` Fixture: witness 1 + (3 + 2,420) + (3 + 1,316) + (1 + 1) = 3,745 (was 3,777).
- [x] The assumption line, templates document, ADR 0002 and Second calculation state the 0.13.0 rule. BIP 360 also says policy may discourage depth-zero spends; the assumption line says that.
- [x] No table number changes. Its note gives the fallback leaf as the reason for depth 1, and no longer calls it the cheapest valid spend.
- [x] Both Coverage samples are rerun and get a dated section; earlier sections stay as history. Blocks are refetched by the hashes in the reports.
- [x] Second calculation: 0 mismatches on Fixtures, both samples and `--table`. Tests, clippy and fmt clean.

## Comments

2026-12-25: Done. The 0.13.0 rule was checked against BIP 360 at `bitcoin/bips` master (last change `1520e17`, 2026-12-18).

- September sample: 195 depth-zero inputs, -6,240 WU. April to June: 4,379 (4,374 single-key, 5 multi-key), -140,128 WU. Same at all six parameter sets, and equal to a separate count of 33-byte control blocks. No conclusion changes.
- The Second calculation covers all nine signers on both samples: 0 mismatches.
- README's `aggregate` example now uses four named Fixtures, so it can be reproduced. Its old P2WPKH input (270 WU) wasn't in the repo.
- For ticket 02: ADR 0002's last key-path paragraph compares `[sig, pk]` with the closest P2MR leaf (6 / 4 WU at depth zero, 38 / 36 at depth one). That whole paragraph goes when the wallet templates become P2MR spends.
