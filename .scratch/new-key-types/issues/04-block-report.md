# 04: Whole blocks under each key type

**What to build:** a short report, `docs/coverage/2026-12-key-types.md`: the blocks of both Coverage samples, one `aggregate` run per key type, showing how much block space each would take. Spec decisions 9 and 15.

**Blocked by:** 05 (multisig and contract inputs would otherwise come out cheaper than today)

**Status:** ready-for-agent

First recheck the cited drafts for changes (`research.md` lists repos and commits). If a size moved, stop and ask.

- [ ] Runs for `secp256k1`, `p521`, `shrincs-k1`, `p521-shrincs-k1`, `shrincs-stateless`, `p521-shrincs-stateless`, with ML-DSA-44 for reference. Block hashes and the exact commands are listed.
- [ ] Per run and per sample, never pooled: migrated weight, multiple of today, blocks filled, and the split by spend type. Fully mapped transactions only, on both sides of the ratio, with the excluded share stated.
- [ ] Today's rules only. One line says the hypothetical Pricing regimes exist and points to `aggregate`.
- [ ] States what each run stands for: all-secp256k1 is Hashstone with fallbacks unused; all-P-521 is Waystone's cheapest key.
- [ ] States the limits: secp256k1 and P-521 are not post-quantum; a secp256k1 leaf spend is open to a Short-exposure attack once broadcast; k = 1 assumes every key's first signature; real use would be a mix, and no mix is modelled; a contract is priced as one leaf, which overstates any that would be split.
- [ ] Second calculation: 0 mismatches on both samples.
