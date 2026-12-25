# 01: Depth-zero leaves stay at depth zero

**What to build:** a real single-leaf P2TR script-path spend migrates to a depth-zero P2MR spend, 32 WU per input less than now. BIP 360 0.13.0 (2026-12-04) restored normal execution of depth-zero leaves, which 0.12.0 had made anyone-can-spend. Spec decisions 1 and 2.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] k = 0 single-key and multi-key leaves get a 1-byte control block; k >= 1 results don't change.
- [ ] ML-DSA-44 on the `p2tr-scriptpath` Fixture: witness 1 + (3 + 2,420) + (3 + 1,316) + (1 + 1) = 3,745 (was 3,777).
- [ ] The assumption line, templates document, ADR 0002 and Second calculation state the 0.13.0 rule. BIP 360 also says policy may discourage depth-zero spends; the assumption line says that.
- [ ] No table number changes. Its note gives the fallback leaf as the reason for depth 1, and no longer calls it the cheapest valid spend.
- [ ] Both Coverage samples are rerun and get a dated section; earlier sections stay as history. Blocks are refetched by the hashes in the reports.
- [ ] Second calculation: 0 mismatches on Fixtures, both samples and `--table`. Tests, clippy and fmt clean.
