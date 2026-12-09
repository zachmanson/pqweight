Status: done

# multi_a and other multi-key tapscript leaves

Blocked by: 05 (done), 06 (done)

## Problem Statement

Every Unmapped input left in both Coverage samples is a P2TR script-path spend of a leaf with more than one signature check: 2 two-key `CHECKSIGVERIFY` chains in September 2026, and 109 `multi_a` (`CHECKSIGADD`) plus 25 other multi-key leaves in April to June 2026 (0.29% of Input weight). `multi_a` is the standard way to do multisig in tapscript, and the shape grew from 2 inputs to 134 between samples.

Ticket 06 also left an inconsistency: slice 5 keeps the empty-signature `NOTIF` leaf Unmapped, while slice 6 decision 5 maps the same situation in P2WSH (a key that grows even though no signature is present).

## Solution

Generalize slice 5's single-key leaf rule into one structural rule for tapscript leaves: find every key in the leaf and every signature on the stack, swap each for its PQ counterpart, carry every other byte unchanged. One code path, two labels: **P2TR script-path single-key** (one signature check, as today) and the new **P2TR script-path multi-key** (two or more).

## Decisions (grilled 2026-12-08)

1. **Done now, under the 0.5% bar on purpose.** Ticket 08 set the bar at 0.5% of Input weight and the April to June sample has 0.29%. Overridden because it's the last open ticket, the template is small (it extends slice 5's code), Core can sign `multi_a` so Fixtures are cheap, multi-key leaves are where PQ proposals put multisig, and the shape is growing. It moves headline numbers by under 0.3%.
2. **Keys: a structural rule, not the `multi_a` shape.** Every `OP_CHECKSIG`, `OP_CHECKSIGVERIFY` and `OP_CHECKSIGADD` in the leaf must be immediately preceded by a direct push of exactly 32 bytes, and that push is a key. If any check op is preceded by anything else (a push of another length, a non-push op), the input stays Unmapped.
   - Why not slice 6's "key-shaped push anywhere": an x-only key is just 32 bytes, the same as a hash or preimage, so "right before a check op" is the only reliable marker. Leaves like `<K1> SWAP <K2> CHECKSIG` stay Unmapped; none occurred in either sample.
   - Why not only `multi_a`: the rule also covers the 25 other multi-key leaves and September's two `CHECKSIGVERIFY` chains with no extra code.
   - The 32-byte requirement also excludes BIP 342 "unknown key type" pushes, as in slice 5.
3. **Signatures: the size rule, plus one guard.** Every 64 or 65-byte stack item (stack = witness minus control block and leaf) is a signature and becomes `signature_size()` bytes. Empty items (non-signer slots in `multi_a`) and items of any other size are carried unchanged. No stack simulation: weight depends only on how many signatures there are, not which key each one belongs to.
   - Guard: more 64 or 65-byte items than keys in the leaf means Unmapped (some must be data).
   - Ticket 18 (positional signature rule) stays wontfix: the census found no leaf with an extra 64 or 65-byte item.
4. **Zero signatures is allowed.** A leaf with at least one key is mapped even when every signature slot is empty, matching slice 6 decision 5: the key in the leaf grows whether or not this spend signs with it. This maps slice 5's empty-signature `NOTIF` leaf (`<key> CHECKSIG NOTIF … ENDIF`) and settles the inconsistency ticket 06 left.
5. **Two labels, one code path.** By number of check ops in the leaf:
   - 1: `P2TR script-path single-key`, `BaselineSpendType::P2trScriptPathSingleKey` (unchanged label; slice 5's guard "exactly one 64 or 65-byte item" becomes "at most one").
   - 2 or more: `P2TR script-path multi-key`, `BaselineSpendType::P2trScriptPathMultiKey`, no data (key and signature counts are read from the input when computing weight).
   - Why two labels: existing outputs and reports stay valid, and the `aggregate` breakdown keeps data envelopes (huge leaves, low ratio) apart from multisig.
6. **No Multisig threshold.** The rule isn't specific to multisig (a `CHECKSIGVERIFY` chain has no m), and weight depends on the signatures actually present, not on m. The Multisig threshold glossary entry stays about `CHECKMULTISIG` templates. An m-of-n view of `multi_a`, if ever wanted, belongs in the census script.
7. **Everything else as slice 5.** Control block (no internal key, Merkle path unchanged, depth-zero leaves migrate to a 33-byte depth-1 control block per BIP 360 0.12.0), push encoding (shortest push per key: `OP_PUSHBYTES_32` for SLH-DSA-128s, `OP_PUSHDATA2` for larger keys; recompute the leaf's compact-size prefix from its whole migrated length), and the leaf version `0xc0`, truncated push, `OP_SUCCESSx` and annex guards. All Unmapped cases keep the reason `P2TR script-path`.
8. **Key exposure: Exposed in output**, as slice 5 (the output key is in the output whatever the leaf holds).
9. **Pricing regimes:** the signature count for (b) and (c) is the number of signatures swapped (64 or 65-byte items); empty slots count as 0. This also applies to single-key now that it can have 0.
10. **Assumption, no ADR** (same reasoning as slice 6 decision 10: the recognition rule is how the tool reads spends, cheap to change). Inputs mapped to either leaf type print: *"in a P2TR script-path leaf, every 32-byte push directly before `CHECKSIG`, `CHECKSIGVERIFY` or `CHECKSIGADD` is a public key and every 64 or 65-byte stack item is a signature; all other bytes are carried unchanged"*. Human block and JSON `assumptions`.
11. **Refactor first.** Rename `LeafOp` / `read_leaf_ops` (slice 6's deferred review nit: they also parse witnessScripts) in its own commit, no behaviour change, before the feature.

## Doc edits (part of this ticket)

- **`CONTEXT.md`**: done during grilling (Single-key leaf loosened to "at most one" signature item; new **Multi-key leaf** term; Baseline spend type examples).
- **`docs/migration-templates.md`**: a P2TR script-path multi-key section (with a worked example), the single-key section's zero-signature case, and the signature-count line under "Pricing regimes on migrated transactions".
- **`spec.md`**: the P2TR script-path row of "Other Baseline spend types" points at this ticket; add the assumption line.
- **Coverage reports**: add the recognition rule to each Assumptions section.
- **Second calculation** (`scripts/second-calculation.py`): the new type and the zero-signature case, written from `migration-templates.md` only, as ticket 21 requires; its CI step covers the new Fixtures.

## Testing Decisions

- **Regtest Fixture `p2tr-multi-a`**: `tr(NUMS, multi_a(2,A,B,C))` spent by 2 of the 3 keys, so one slot is empty. Hand-derive its migrated Input weight in a comment.
- **Mainnet Fixtures** (oracle values from `bitcoin-tx -json`, txids in their `.json`): one `multi_a` input from the April to June sample; one of September's `<key> CHECKSIGVERIFY <key> CHECKSIGVERIFY <push>` inputs.
- **Hand-built unit tests**:
  - the empty-signature `NOTIF` leaf maps to single-key with 0 signatures (use a real spend instead if the census finds one);
  - a check op preceded by a push that isn't 32 bytes stays Unmapped;
  - a check op preceded by a non-push op stays Unmapped;
  - more 64 or 65-byte items than keys stays Unmapped;
  - a single-key leaf with two 64-byte items still stays Unmapped;
  - per parameter set, each `CHECKSIGADD` key push uses the shortest push and the leaf's compact-size prefix is recomputed.

## Acceptance

1. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` are clean.
2. Re-running `pqweight aggregate` on both samples maps all 134 Unmapped P2TR script-path inputs in April to June and the last 2 in September, so both samples are 100% mapped by Input weight. If any input fails a guard, report how many and why.
3. A dated "After ticket 09" section in each coverage report with before/after coverage and migrated totals. The April to June section says this was done under the 0.5% bar on purpose (decision 1).
4. Second calculation: 0 mismatches on the Fixtures and both samples, at all six parameter sets.
5. The doc edits above are made.

## Out of Scope

- Keys not directly before a check op (`SWAP`, `PICK`, keys from the stack).
- Stack simulation / matching signatures to keys.
- A Multisig threshold for `multi_a`.
- Script-path spends with an annex.

## Source

Tickets 02, 05 and 06 (Out of Scope), ticket 07 decision 1.

## Comments

**2026-09-24, ticket 08 census: stays in the backlog.** Below the 0.5% of Input weight threshold in both samples: `multi_a` 109 inputs (0.20%) and other multi-key leaves 25 (0.09%) in the April to June 2026 sample, 2 two-key leaves (0.015%) in September. It's the only deciding shape that turned up, and it grew from 2 inputs to 134, so check it again in a third sample. See `docs/coverage/2026-q2-sample.md`.

**2026-09-28, triage: stays in the backlog.** Multi-key leaves are 0.29% of Input weight in the April to June sample, under ticket 08's 0.5% threshold. Pick it up when a Coverage sample puts them over 0.5%.

**2026-12-08, grilled: ready-for-agent.** Picked up under the bar on purpose, see decision 1.

**2026-12-09, implemented: done.**

- Refactor commit first (decision 11): `LeafOp`/`read_leaf_ops` became `ScriptElement`/`read_script_elements`.
- `single_key_leaf_spend` became `leaf_spend` → `LeafSpend { keys, .. }`, labelled by key count (= check ops). New `BaselineSpendType::P2trScriptPathMultiKey`, CLI label `P2TR script-path multi-key`, assumption `P2TR_LEAF_ASSUMPTION` printed for both leaf types.
- Fixtures: `p2tr-multi-a` (regtest, `record-fixtures.ps1 -Only p2tr-multi-a`), `p2tr-multi-a-mainnet` (tx 411abde3…, block 951400), `p2tr-checksigverify-chain` (tx 46300e6f…, block 968211).
- Acceptance 2: September is 100% mapped. April to June maps 115 of 134; **19 stay Unmapped** (16,972 WU, 0.07%), all one protocol's leaf `… <32> DUP HASH256 <32> EQUALVERIFY CHECKSIGVERIFY <32> CHECKSIGVERIFY …`, whose first key is not directly before its check op (decision 2, out of scope). Details in `docs/coverage/2026-q2-sample.md`, "After ticket 09".
- Every `multi_a` in the sample is 2-of-2 with both signers, so the regtest Fixture is the only one with an empty slot. No empty-signature `NOTIF` leaf appeared in either sample: that case has only a hand-built unit test, and the Second calculation's zero-signature path is never exercised in CI.
- A 63-byte stack item beside a single-key leaf used to be an Unmapped near-miss; it now maps with 0 signatures (decisions 3 and 4 together).
- Acceptance 4: Second calculation 0 mismatches on Fixtures, `--table` and both samples at all six parameter sets.
- `shape-census.py` and README also learned the new label.
- Code review (Standards + Spec): fixed the `CONTEXT.md` Single-key leaf entry (a lone `CHECKSIGADD` counts, per decision 5), a hand-derived expected weight in the `NOTIF` test, per-const doc comments. Left: the repeated `SingleKey | MultiKey` match arms (exhaustive matches need both anyway), `keys` field name, `×`/`x` notation, the duplicated `CHECKMULTISIG(VERIFY)` check.
