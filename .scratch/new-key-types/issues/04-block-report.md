# 04: Whole blocks under each key type

**What to build:** a short report under the coverage docs: the blocks of both Coverage samples, one `aggregate` run per key type, showing how much block space each would take. Spec decision 9.

**Blocked by:** 03, and the spec's open question on multisig and contract templates

**Status:** needs-info

- [ ] Runs for `secp256k1`, `p521`, `shrincs-k1`, `p521-shrincs-k1`, `shrincs-stateless`, `p521-shrincs-stateless`, with ML-DSA-44 for reference. Block hashes and the exact commands are listed.
- [ ] Per run: migrated weight, multiple of today, blocks filled, and the split by spend type.
- [ ] States what each run stands for: all-secp256k1 is Hashstone with fallbacks unused; all-P-521 is Waystone's cheapest key.
- [ ] States the limits: secp256k1 and P-521 are not post-quantum; a secp256k1 leaf spend is open to a Short-exposure attack once broadcast; k = 1 assumes every key's first signature; real use would be a mix, and no mix is modelled.
- [ ] Second calculation: 0 mismatches on both samples.
