Status: done (2027-01-01, PR #4; optional cleanup left in ticket 06)

# New key types: model what the current P2MR proposals would cost

Decided 2026-12-25 (grilling, two rounds) and 2026-12-26 (decisions 11 to 15). Evidence, sources and commits: `research.md` in this directory.

## Problem Statement

Two draft soft forks, Waystone and Hashstone, are now the live proposals for changing Bitcoin's signatures. Both add P2MR outputs, SHRINCS keys and P-521 keys. pqweight can show SHRINCS but not P-521, the P-521 + SHRINCS hybrid, or secp256k1 inside a P2MR leaf, and the default comparison lists six Parameter sets that are in neither proposal.

Three modelling choices also no longer hold:

- BIP 360 0.13.0 (2026-12-04) made depth-zero leaves execute normally again, so migrating them to depth one overcharges 32 WU per input.
- The `[sig, key]` wallet-spend template is a lower bound no proposal specifies. For small keys it is badly low: a P2WPKH input moved to secp256k1 comes out at 263 WU, cheaper than today's 271, where a P2MR spend is 299.
- SHRINCS rows carry a flag byte and a required `hash_type` byte. Neither proposal requires both.

## Solution

`pqweight <tx>`, `migrate`, `aggregate` and `table` accept the proposals' key types. Wallet spends are modelled as the P2MR spend both proposals specify. Key types a quantum computer can break are marked as such. A report compares whole mainnet blocks under each key type.

## User Stories

1. As a reader following the proposals, I want `pqweight <txid>` to show their key types first, so that the default output answers the current question.
2. As the same reader, I want the six Parameter sets still listed, marked as in no current proposal, so that I can compare with ML-DSA, Falcon and SLH-DSA.
3. As a user, I want `--scheme p521`, `p521-shrincs-k1`, `p521-shrincs-stateless` and `secp256k1`, so that I can price one key type.
4. As a user, I want P-521 and secp256k1 marked "not post-quantum", so that I don't take the cheapest row for a quantum-safe one.
5. As a user, I want `migrate` and `aggregate` to name the source of a scheme's sizes in their assumptions, with the commit for a draft, or say it comes from proposal text only, so that I know how firm the number is. The default comparison stays short and names none; `table` names them in its notes. (Reworded 2026-12-29, ticket 06.)
6. As a wallet developer, I want P2WPKH, P2SH-P2WPKH, P2PKH and P2TR key-path spends migrated to a real P2MR spend, so that small-key results aren't cheaper than any spend that could exist.
7. As a user, I want every signer to use the same template, so that rows are comparable.
8. As a user, I want single-leaf script-path spends to stay at depth zero, so that they aren't charged for a sibling hash BIP 360 doesn't require.
9. As a user, I want the hypothetical Pricing regimes to leave non-post-quantum signatures at full weight, so that they model what they claim to.
10. As a JSON consumer, I want a field saying whether a signer is post-quantum, so that I can filter without a name list.
11. As a user with custom sizes, I want them to keep working as they do now.
12. As a reader, I want whole-block totals per key type on the existing Coverage samples, so that I can see what each proposal's typical day costs in block space.
13. As a maintainer, I want the Second calculation to cover every new signer and template, so that arithmetic errors are caught.

## Implementation Decisions

1. **Depth zero.** A k = 0 script-path spend migrates to a 1-byte control block. k >= 1 is unchanged.
2. **Table depth.** The table stays at depth 1. The reason becomes: a realistic output has a second, fallback leaf. It is no longer "the cheapest valid spend".
3. **Wallet-spend template.** P2WPKH, P2SH-P2WPKH, P2PKH and P2TR key-path, for every signer including custom sizes: empty scriptSig, witness `[SIG, push(KEY) OP_CHECKSIG, control block (33)]`. P2MR is a native witness program, so P2SH-P2WPKH loses its 23-byte scriptSig.
4. **Signers added**, sizes as pushed and with no `hash_type` (optional in both proposals):

   | `--scheme` | SIG | KEY | Post-quantum | Source |
   |---|---|---|---|---|
   | `secp256k1` | 64 | 32 | no | Hashstone draft (leaf 0xc2), BIP 340 |
   | `p521` | 132 | 66 | no | Hashstone drafts |
   | `p521-shrincs-k1` | 131 + 548 = 679 | 1 + 66 + 48 = 115 | yes | Waystone proposal text |
   | `p521-shrincs-stateless` | 131 + 5,777 = 5,908 | 115 | yes | Waystone proposal text |

   Waystone's own P-521 key is 131 / 67, the same weight as 132 / 66 in a leaf spend; the assumption line says so.
5. **SHRINCS encoding** follows the Hashstone draft: KEY 48, SIG 548 / 612 / 5,777. Sizes cite BIP 363 at its current PR head.
6. **Wording.** "Post-quantum signatures" widens to "new signature types" in titles, help and column heads that cover every signer. The crate name and existing JSON keys don't change. JSON gains a `post_quantum` boolean per signer; custom sizes report `null`, since the tool can't know.
7. **Pricing regimes (b) and (c)** apply to signatures with a post-quantum part. secp256k1 and P-521 signatures stay at full weight, with 0 pqdata bytes. A P-521 + SHRINCS signature is one item and gets the regime whole. Custom sizes are treated as post-quantum, as now.
8. **Default comparison** order: `secp256k1`, `p521`, `shrincs-k1`, `shrincs-stateless`, `p521-shrincs-k1`, `p521-shrincs-stateless`, then the six Parameter sets under "not in a current proposal". `shrincs-k5` stays available by name and in the table.
9. **No mixed mode.** Whole-block comparison is one `aggregate` run per key type. A share of users picked by us would be invented.
10. **Records to update with the code:** ADR 0002 (depth zero, lower bound), the templates document (the spec both implementations follow), the glossary (Signature scheme, Signer, Pricing regime), README.

## Testing Decisions

- Test external behaviour only, at the seams that already exist: library `migrate` / `aggregate` / `table` on Fixtures, and the CLI tests on printed output. No new seam.
- The templates document changes first; the Rust and the Second calculation are each written from it, not from each other.
- Expected values are worked by hand in the test comment, as the existing template tests do.

## Out of Scope

- Hybrids that add secp256k1 (Waystone's third family).
- secp256k1 leaves mixed with fallbacks in one run (decision 9).
- Verification cost and the drafts' sigops charges.
- Modelling either proposal's activation or enforcement.

## Multisig and contract templates (decided 2026-12-26, grilling)

This was the spec's open question. Multisig and P2WSH contract templates kept the P2WSH layout with keys swapped in, which neither proposal defines for new keys. At `secp256k1` that made P2WSH multisig and contracts cheaper than today, where a P2MR spend costs more. Measured on both Coverage samples, the fix moves totals very little (+24,506 WU on 36,970,144 in April to June, +19,338 in September), so the reason is the per-type rows, which the report splits by.

11. **Every multisig and contract input moves to a P2MR leaf** (ticket 05): empty scriptSig, 33-byte control block. Depth 1 for the same reason as Wallet spends: no tree today, and a realistic output has a fallback leaf.
12. **Multisig script**: `<key1> OP_CHECKSIG <key2> OP_CHECKSIGADD ... OP_m OP_NUMEQUAL`, with m signatures and one empty item per non-signer. It is the form in Hashstone's `bip-tapscript-c2.md` and the `multi_a` shape already priced for real Taproot inputs. Not key aggregation: SHRINCS has no equivalent, so rows would stop being comparable.
13. **A contract stays one script in one leaf.** Splitting its branches into leaves would mean redesigning each contract. The assumption line says this overstates contracts that would be split.
14. **`OP_CHECKMULTISIG` inside a contract is carried as it is**, stated as standing in for the `OP_CHECKSIGADD` form, since tapscript disables it. 9 of 562 contract inputs in the two samples use it: 6 ordinary m-of-n, 3 Lightning HTLCs. The two forms differ by 2 WU for a 2-of-3; the largest error in the samples is 19 WU, on one input.
15. **The report** (ticket 04) gives each sample separately, over Fully mapped transactions only, with the excluded share stated, and today's rules only. The hypothetical Pricing regimes get one line pointing to `aggregate`.
16. **`aggregate` points to the template assumptions** instead of repeating them (decided 2026-12-29, ticket 06). It drops each transaction's assumptions, and contracts are a small part of both samples, so one fixed line names the one-leaf overstatement and sends the reader to `migrate` and the templates document.

P-521 multisig needs no padding for the draft's sigops budget: its charge (201) equals the witness bytes each distinct key and signature adds.

## Further Notes

Both proposals are drafts that move. Recheck the cited commits before writing the report (ticket 04).
