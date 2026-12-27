# 04: Whole blocks under each key type

**What to build:** a short report, `docs/coverage/2026-12-key-types.md`: the blocks of both Coverage samples, one `aggregate` run per key type, showing how much block space each would take. Spec decisions 9 and 15.

**Blocked by:** None (05 is done)

**Status:** done (2026-12-26)

First recheck the cited drafts for changes (`research.md` lists repos and commits). If a size moved, stop and ask.

- [x] Runs for `secp256k1`, `p521`, `shrincs-k1`, `p521-shrincs-k1`, `shrincs-stateless`, `p521-shrincs-stateless`, with ML-DSA-44 for reference. Block hashes and the exact commands are listed.
- [x] Per run and per sample, never pooled: migrated weight, multiple of today, blocks filled, and the split by spend type. Fully mapped transactions only, on both sides of the ratio, with the excluded share stated.
- [x] Today's rules only. One line says the hypothetical Pricing regimes exist and points to `aggregate`.
- [x] States what each run stands for: all-secp256k1 is Hashstone with fallbacks unused; all-P-521 is Waystone's cheapest key.
- [x] States the limits: secp256k1 and P-521 are not post-quantum; a secp256k1 leaf spend is open to a Short-exposure attack once broadcast; k = 1 assumes every key's first signature; real use would be a mix, and no mix is modelled; a contract is priced as one leaf, which usually overstates one that would be split.
- [x] Second calculation: 0 mismatches on both samples.

## Comments

2026-12-26: Done, as `docs/coverage/2026-12-key-types.md`.

- Drafts rechecked first: no size moved. Hashstone (`621d3bb`) and BIP 363 (`19e3902`) are at the same commits as in `research.md`. BIP 360 is now at `1520e17`; its changes since 0.13.0 are wording only. The Waystone proposal text hasn't been edited since 2026-12-17. Its discussion was only partly read, and no BIP draft of it was found.
- `aggregate`'s spend type split counts mapped inputs of partially mapped transactions, though its totals don't. The report filters each sample to Fully mapped transactions first, so the split and the totals cover the same transactions. This only affects April to June (19 transactions, 0.06%).
- No code changed.
