# 03: P-521, P-521 + SHRINCS and secp256k1 as Signers

**What to build:** the proposals' key types work in `--scheme`, `table` and the default comparison, marked for whether they are post-quantum. Spec decisions 4 to 8.

**Blocked by:** 02 (these keys are small, so the old wallet template would give wrong numbers)

**Status:** ready-for-agent

First recheck the cited drafts for changes (`research.md` lists repos and commits). If a size moved, stop and ask.

- [ ] `--scheme` takes `secp256k1`, `p521`, `p521-shrincs-k1`, `p521-shrincs-stateless` in every command that takes `--scheme`, with the spec's sizes and sources in the assumption lines.
- [ ] SHRINCS sizes become 548 / 612 / 5,777 with a 48-byte key, citing the Hashstone draft and BIP 363. The README custom-size example still equals `--scheme shrincs-k1`.
- [ ] Table weights at regime (a), depth 1:

  | Signer | 1-in/1-out | 1-in/2-out | 2-in/2-out |
  |---|---|---|---|
  | secp256k1 | 513 | 685 | 984 |
  | P-521 | 615 | 787 | 1,188 |
  | SHRINCS k=1 | 1,015 | 1,187 | 1,988 |
  | P-521 + SHRINCS k=1 | 1,214 | 1,386 | 2,386 |
  | SHRINCS stateless | 6,244 | 6,416 | 12,446 |
  | P-521 + SHRINCS stateless | 6,443 | 6,615 | 12,844 |

- [ ] Regimes: secp256k1 and P-521 weigh the same under (a), (b) and (c), with 0 pqdata bytes. P-521 + SHRINCS k=1, 1-in/2-out under (b): 1,386 - 679 + 453 = 1,160. `aggregate` and `migrate --json` follow the same rule.
- [ ] secp256k1 and P-521 rows read "not post-quantum" in every human output. JSON has `post_quantum` (`null` for custom sizes); no existing key is renamed.
- [ ] Default comparison order and "not in a current proposal" grouping as in spec decision 8. The partially mapped output uses the same list.
- [ ] Parameter set rows are unchanged from ticket 02.
- [ ] Glossary, templates document, README and help text updated. Second calculation covers every new signer and the regime rule; 0 mismatches. Tests, clippy and fmt clean.
