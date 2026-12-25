# 03: P-521, P-521 + SHRINCS and secp256k1 as Signers

**What to build:** the proposals' key types work in `--scheme`, `table` and the default comparison, marked for whether they are post-quantum. Spec decisions 4 to 8.

**Blocked by:** 02 (these keys are small, so the old wallet template would give wrong numbers)

**Status:** done (2026-12-25)

First recheck the cited drafts for changes (`research.md` lists repos and commits). If a size moved, stop and ask.

- [x] `--scheme` takes `secp256k1`, `p521`, `p521-shrincs-k1`, `p521-shrincs-stateless` in every command that takes `--scheme`, with the spec's sizes and sources in the assumption lines.
- [x] SHRINCS sizes become 548 / 612 / 5,777 with a 48-byte key, citing the Hashstone draft and BIP 363. The README custom-size example still equals `--scheme shrincs-k1`.
- [x] Table weights at regime (a), depth 1:

  | Signer | 1-in/1-out | 1-in/2-out | 2-in/2-out |
  |---|---|---|---|
  | secp256k1 | 513 | 685 | 984 |
  | P-521 | 615 | 787 | 1,188 |
  | SHRINCS k=1 | 1,015 | 1,187 | 1,988 |
  | P-521 + SHRINCS k=1 | 1,214 | 1,386 | 2,386 |
  | SHRINCS stateless | 6,244 | 6,416 | 12,446 |
  | P-521 + SHRINCS stateless | 6,443 | 6,615 | 12,844 |

- [x] Regimes: secp256k1 and P-521 weigh the same under (a), (b) and (c), with 0 pqdata bytes. P-521 + SHRINCS k=1, 1-in/2-out under (b): 1,386 - 679 + 453 = 1,160. `aggregate` and `migrate --json` follow the same rule.
- [x] secp256k1 and P-521 rows read "not post-quantum" in every human output. JSON has `post_quantum` (`null` for custom sizes); no existing key is renamed.
- [x] Default comparison order and "not in a current proposal" grouping as in spec decision 8. The partially mapped output uses the same list.
- [x] Parameter set rows are unchanged from ticket 02.
- [x] Glossary, templates document, README and help text updated. Second calculation covers every new signer and the regime rule; 0 mismatches. Tests, clippy and fmt clean.

## Comments

2026-12-25: Done.

- Drafts rechecked first: both heads are still the commits in `research.md`, and the sizes were read again in the draft texts. Still no Waystone BIP draft found, so its sizes rest on `research.md`. BIP 363's commit is dated 2026-12-18.
- `Shrincs` became `ProposalSigner`, one enum for every key type the two proposals add. `SignatureSizes` carries `post_quantum: Option<bool>` (`None` for user-supplied sizes), which decides whether regimes (b) and (c) apply.
- `aggregate` now names its scheme on the first line and states where the sizes come from, in human output and JSON (`assumptions`, a new key).
- User-supplied sizes get their own "user-supplied" heading in the comparison, so they don't sit under "not in a current proposal".
- The size check covers secp256k1 with a real signature, but not P-521 or P-521 + SHRINCS.
- Coverage samples were not rerun: they report no SHRINCS figures, and the Parameter set numbers didn't change.
- For ticket 04: the multisig and contract fault (the spec's open question) now shows at a named scheme. `aggregate --scheme secp256k1` or `p521` understates those inputs, and nothing in the output says so.
