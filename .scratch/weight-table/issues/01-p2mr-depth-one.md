Status: done (2026-12-04, uncommitted)

# P2TR script-path template: depth-zero leaves become depth-1 P2MR

Spec: `../spec.md` ("Spend layout").

## Problem

BIP 360 0.12.0 (2026-06-18) made depth-zero P2MR script trees anyone-can-spend (bip-0360.mediawiki lines 155, 260). Our P2TR script-path template (`docs/migration-templates.md:88`) maps a P2TR control block of `33 + 32k` bytes to `1 + 32k`. At k = 0 (single-leaf trees, which is most inscriptions) that gives a 1-byte control block, an output anyone can spend. Ticket 05 (2026-09) came after the BIP change and missed it.

## Decisions

- k = 0: the migrated control block is 33 bytes (control byte + one 32-byte sibling hash), the cheapest valid P2MR tree. +32 WU per such input.
- k ≥ 1: unchanged (`1 + 32k`).
- ADR 0002: record the depth-1 rule with the BIP 360 version it comes from. Also label the `[sig, pk]` key-path templates a **lower bound** (no BIP specifies that layout; it's the smallest any hash-committed PQ output could be) and state the P2MR difference: a depth-1 leaf spend is about +38 WU per input at ML-DSA-44, taking the depth-0 fix into account.
- `docs/migration-templates.md`: update the rule and the worked check (Fixture `p2tr-scriptpath` has control block 33 bytes, so its migrated witness grows by 32).

## Acceptance

- Unit test: a depth-0 leaf migrates to a 33-byte control block, and a depth-1 leaf keeps 33.
- The Second calculation applies the same rule. Fixtures and the September sample show 0 mismatches.
- Rerun both Coverage samples. Record the before/after Added weight and ratio in `docs/coverage/2026-09-sample.md` and `2026-q2-sample.md` under a section that names the BIP 360 change.
- Update the README if it quotes any changed number.

## Comments

Done 2026-12-04, not committed yet. Commit this ticket and the rest of `.scratch/weight-table/` with it: both coverage reports link here.

- Depth-zero inputs: September 195 of 209, Apr-Jun 4,374 of 4,405. Added weight +6,240 and +139,968 WU at every parameter set. Ratios move in the 4th digit (Apr-Jun ML-DSA-44 8.09× → 8.10×).
- Before/after was run with a worktree build of `4f99825`. Raw blocks re-fetched with `fetch-blocks.py`, not kept.
- Review: the ADR's lower-bound wording now says the bound is on the **witness** (P2SH-P2WPKH also keeps its 23-byte scriptSig). Spelling of "BIP-360" vs "BIP 360" left mixed (the existing text uses the hyphen).
- Not done here: the parent spec says the lower-bound label also goes "in the reports". Only ADR 0002 has it so far. Add it where ticket 03/04's table and aggregate output are written.
