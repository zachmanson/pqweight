# SHRINCS draft BIP: changes since ab78e53 (checked 2026-12-14)

**Bottom line.** No SHRINCS size changed: public key 48, stateful 532 + 16k for k ≤ 8 (548 at k=1, 612 at k=5), stateless 5,777 and the 6,000-byte 0xC2 limit are all the same at the new HEAD, and the reference code produces these sizes at both commits. Two things around them did change. (1) The leaf version 0xC2 spec left `SHRINCS/shrincs-bip` and now lives in `pqc-workgroup/CHECKSIGMUX`. It still reads keys as `flag || pubkey_data` (so 1 + 48 = 49 still holds), but it no longer assigns SHRINCS a flag value, and no document does. (2) The relocated 0xC2 spec now **requires a trailing `hash_type` byte on every non-empty signature**, so a SHRINCS signature stack item in a 0xC2 leaf is 549 / 613 / 5,778 bytes, not 548 / 612 / 5,777. That contradicts the repo's "no separate sighash byte" rule (`docs/migration-templates.md:23`) for the SHRINCS rows, and it is a decision for us, not a mechanical update.

## What was checked

| Repo | Ref | SHA | Date (UTC) |
|---|---|---|---|
| `SHRINCS/shrincs-bip` | pinned | `ab78e53e09736576adc53a76a0e6aa0efbc8b6b7` | 2026-11-30T23:25:26Z |
| `SHRINCS/shrincs-bip` | `main` HEAD | `aba7b302fbd97059a52f06c3feb2acde9d3f56e0` | 2026-12-13T01:10:05Z |
| `pqc-workgroup/CHECKSIGMUX` (new home of the 0xC2 spec) | `main` HEAD | `ae38afd094107eb123dd9c947f541d47a7c3be413029e9520d0975c62ff2df18` | 2026-12-14T00:31:25Z |

Repo is not renamed or archived. `compare/ab78e53...main` is `ahead 123, behind 0`. Every SHA, branch and PR below came from `gh api` and from local clones. Note that `CHECKSIGMUX` uses SHA-256 object IDs (64 hex chars).

Method: diffed `SHRINCS.md`, `impl/shrincs.py`, `impl/meta/*` and `leaf-version-0xC2.mediawiki` between the two commits. Compared every `<!-- CONST START X -->value` marker in `SHRINCS.md` at both commits: **all 66 constants are identical**. Read the signature encoder/decoder and leaf selection at both commits. Ran the reference implementation (`impl/shrincs.py`, `python -I`, UXMSS depth 255) at both commits and on open PR #167.

## Where the sizes come from at HEAD (aba7b302)

All of these are in `SHRINCS.md` at `aba7b302fbd97059a52f06c3feb2acde9d3f56e0`.

- Public key: `PK = pk_seed + sl_root + sf_root`, 16 + 16 + 16 = **48** (lines 73-76, table line 86; verifier rejects any other length, line 3283). Pinned commit: line 84, same text.
- Stateful encoding (signer, lines 3232-3237):
  `to_bytes(leaf_height, 1) + R + leaf_index_bytes + fxmss_signature`, with `leaf_index_bytes` of width `ceildiv(min(leaf_depth, FXMSS_INDEX_BITS), 8)`. The verifier mirrors this (lines 3293-3319) and requires `len(fxmss_signature) == 2 + WOTS_C_CHAINS_SIZE + leaf_depth * 16` (line 3319). Pinned commit: lines 3086-3088 and 3155-3165, same logic (`63e686930d422e060d575934a81cd353e60b23ff` only swapped `int.to_bytes` for a `to_bytes` helper).
- Constants (lines 404-437): `WOTS_C_CHAIN_COUNT` 32, `WOTS_C_CHAINS_SIZE` = 32 × 16 = 512, `FXMSS_HEIGHT` 255, `FXMSS_INDEX_BITS` 64, `FXMSS_SIGNATURE_SIZE_MIN` 530, `SHRINCS_SF_SIGNATURE_SIZE_MIN` 548 (`1 + 16 + 1 + FXMSS_SIGNATURE_SIZE_MIN`), `SHRINCS_SF_SIGNATURE_SIZE_MAX` 4619 (`1 + 16 + 8 + 4594`).
- k-th signature depth (UXMSS): `shrincs_sf_leaf_select` returns height `FXMSS_HEIGHT - 1 - state_ctr` while `state_ctr < tree_depth` (lines 3124-3127). `state_ctr` counts earlier signatures, so the k-th signature (state_ctr = k - 1) sits at depth k. Pinned commit: line 2982, same. Prose: "grow larger at a rate of 16 or 17 bytes per signature" (line 2239; pinned line 2166).
- Stateless: `to_bytes(FXMSS_HEIGHT, 1) + slh_dsa_sign(...)` (line 3212; pinned line 3063). `SHRINCS_SL_SIGNATURE_SIZE = 1 + SPHX_SIGNATURE_SIZE` (line 455). `SPHX_SIGNATURE_SIZE = 16 + FORS_SIGNATURE_SIZE + HYPERTREE_SIGNATURE_SIZE` (line 454). `FORS_SIGNATURE_SIZE = 16 × 10 × (13 + 1)` (line 453). `HYPERTREE_SIGNATURE_SIZE = 5 × 704` (line 451). `SPHX_XMSS_SIGNATURE_SIZE = WOTS_TW_CHAINS_SIZE + 16 × 9`, where `WOTS_TW_CHAINS_SIZE` = 35 × 16 = 560 (lines 445-450).

## Recomputed sizes, old vs new

Stateful at depth d = k (UXMSS): size(k) = 1 (indicator) + 16 (R) + ceil(min(k, 64) / 8) (leaf index) + 2 (WOTS+C counter) + 512 (chains) + 16k (auth path).

| Item | Pinned ab78e53 | HEAD aba7b302 | Arithmetic (HEAD) | Reference code output, both commits |
|---|---|---|---|---|
| Public key | 48 | 48 | 16 + 16 + 16 | 48 |
| Key push, `flag \|\| pubkey` | 49 | 49 | 1 + 48 | n/a |
| Stateful, k ≤ 8 | 532 + 16k | 532 + 16k | 1 + 16 + 1 + 2 + 512 + 16k | k=8: 660 = 532 + 128 |
| Stateful, k = 1 | 548 | 548 | 532 + 16 | 548 (verifies) |
| Stateful, k = 5 | 612 | 612 | 532 + 80 | 612 (verifies) |
| Stateful, k = 9 (index grows to 2 bytes) | 677 | 677 | 1 + 16 + 2 + 514 + 144 | 677 |
| Stateful, k = 10 / BXMSS depth 10 | 693 | 693 | 1 + 16 + 2 + 514 + 160 | 693 |
| Stateless | 5,777 | 5,777 | 1 + (16 + 2,240 + 3,520) | 5,777 (verifies) |
| 0xC2 stack element limit | 6,000 | 6,000 | n/a | n/a |
| **0xC2 signature stack item, stateful k=1 / k=5 / stateless** | 548 / 612 / 5,777 (no `hash_type` byte specified) | **549 / 613 / 5,778** | SHRINCS signature + 1 `hash_type` byte | n/a |

All three items with `hash_type` are still under 6,000, and all still take a 3-byte CompactSize prefix (each is over 252).

## Commits since ab78e53 on `SHRINCS/shrincs-bip` main

123 commits (`compare` API). The 72 non-merge commits that touch a spec or implementation file (`SHRINCS.md`, `impl/shrincs.py`, `impl/meta`, `leaf-version-0xC2.mediawiki`, `schnorr-bip340.mediawiki`) are listed one by one. The other 51 are merges or touch only tooling, tests, CI or `docs/state.md`, and are grouped at the end. Dates are committer dates from `git log`.

| SHA | Date | Subject | Size impact |
|---|---|---|---|
| eaaeee2 | 2026-11-25 | link to security proof | none (adds a reference link) |
| 5fda7f9 | 2026-12-05 | leaf-version-0xc2: make standalone Tapscript leaf version spec (#76) | **key push / flag**: rewrites 0xC2 as a generic multiplexer. Keeps `flag \|\| pubkey_data` and the 6,000 limit, but **drops the SHRINCS flag `0x01`**: all flags reserved, none defined. No size change. |
| 5862546 | 2026-12-05 | fix typo in checksigmux description of 0xc0 sigops budget | none |
| 03f1a66 | 2026-12-05 | use BIP342 language for n size check | none |
| 26b8ce1 | 2026-12-05 | checksigmux: remove trailing continue statements | none |
| e60694d | 2026-12-05 | clarify what it means to push a number to the stack | none |
| a3bd21d | 2026-12-05 | add link to security formula note | none |
| c476153 | 2026-12-05 | insert link to SLH-DSA relation section | none |
| 92b6e22 | 2026-12-05 | add references to corresponding SLH-DSA algorithms | none |
| a5257d7 | 2026-12-05 | clarify that SLH-DSA algos are compatible with FIPS-205 | none |
| 0dc3bf3 | 2026-12-05 | note relocation of leaf-version 0xC2 BIP | **citation**: `leaf-version-0xC2.mediawiki` is now one line pointing to `pqc-workgroup/CHECKSIGMUX` |
| e79e8be | 2026-12-06 | Fix linting | none |
| 18c9eaa | 2026-12-06 | require base_2b inputs non-zero | none (input precondition) |
| 39f6b8b | 2026-12-07 | Drop the Address.to_bytes stub | none |
| c7cf4f5 | 2026-12-07 | OR should be upper case for BIPs repo compat | none |
| e6cef3b | 2026-12-07 | prepare links in SHRINCS.md for BIP submission | none |
| 09b2ec6 | 2026-12-07 | ensure all images in SHRINCS.md have alt text | none |
| 754310e | 2026-12-07 | remove dangling reference to impl/meta | none |
| c0aba6c | 2026-12-08 | qualify exactly when state reuse is safe | none |
| 9ba1d13 | 2026-12-08 | add section noting stateless signing faults are dangerous | none |
| 00064a3 | 2026-12-08 | define requirements for FXMSS custom shapes | none (custom-shape rules, encoding unchanged) |
| bb0ed46 | 2026-12-09 | Separate the xor assertion from its body | none |
| 92aa7da | 2026-12-08 | Clarify signing state after importing a SHRINCS key | none |
| 21a58c0 | 2026-12-09 | require less than 2**64 leaf nodes | none (custom-shape bound) |
| e03720b | 2026-12-09 | Define indexing, slicing and Result tests under Utilities | none |
| 38c61f0 | 2026-12-09 | represent shape byte as a byte internally | none (internal type) |
| d37cd3e | 2026-12-09 | Rename the address method to_bytes to serialize | none |
| 63e6869 | 2026-12-09 | Convert integers with to_bytes and from_bytes helpers | none (same widths; checked encoder/decoder lines) |
| 4d8e0cc | 2026-12-09 | Show sha256 by its signature only | none |
| 0b3a1bc | 2026-12-09 | Derive the checksum chain count without bit_length | none (`WOTS_TW_CHAIN_COUNT2` still 3) |
| 32b7577 | 2026-12-09 | Apply minor typographical fixes | none |
| 8d7222a | 2026-12-09 | Name the indicator byte in the minimum stateful signature size | none (description text; value 548 and formula unchanged) |
| d650784 | 2026-12-09 | Say that the indicator byte selects the signature kind | none |
| 6de5c12 | 2026-12-09 | Map the name WOTS-TW to the WOTS+ of FIPS 205 | none |
| 67a9ea3 | 2026-12-09 | Relate wots_tw_chain_iter to Algorithm 5 | none |
| ee0c1eb | 2026-12-09 | shape byte also contributes to the custom shape | none |
| 4a0478f | 2026-12-09 | child nodes must lie in L ∪ I | none |
| af1ee82 | 2026-12-09 | Require the smallest valid WOTS+C grinding counter | none (counter still 2 bytes) |
| 1276611 | 2026-12-09 | Grind with wots_c_map_digest | none (refactor) |
| a79b4f9 | 2026-12-09 | keep sentence about encoding of structure in seckey | none |
| 814cbe0 | 2026-12-09 | Describe the checksum chain count in plainer words | none |
| 0097c95 | 2026-12-09 | replace CHECKSIGMUX schnorr algo definition BIP with stubbed link | none for SHRINCS (Schnorr scheme doc moved too) |
| 23f8b4f | 2026-12-10 | explain the point of a unified stateful+stateless scheme | none |
| 8cf9032 | 2026-12-10 | remove unnecessary example | none |
| c7222da | 2026-12-10 | add note about disabling stateful path | none |
| 7915d79 | 2026-12-10 | rewrite from jonas | none |
| 7d3a9fd | 2026-12-10 | shrincs_verify: state each input condition once (#150) | none (same length checks) |
| 7c5d28e | 2026-12-10 | rewrites of the PRF_msg_sf and SLH-DSA faults paragraphs | none |
| 9627a3e | 2026-12-10 | secret key roots must not be modified | none |
| b2d4638 | 2026-12-10 | state counters must not be modified | none |
| 8bf7052 | 2026-12-10 | return an error for depth zero BXMSS/UXMSS keygen | none (depth 0 had no usable leaf already) |
| c77c99b | 2026-12-10 | document the failure condition in shrincs_keygen docstring | none |
| cd74f24 | 2026-12-10 | signing returns an error for depth-zero stateful trees | none |
| f1ad925 | 2026-12-10 | require <2**32 on fxmss leaf index | none (custom-shape precondition only; `FXMSS_INDEX_BITS` stays 64) |
| 5a08f85 | 2026-12-10 | require index < 2**32 | none (same) |
| 2324a24 | 2026-12-10 | Assign signature parts by index instead of appending | none (refactor) |
| 1e157a1 | 2026-12-10 | Bound the message lengths of the hashing and SLH-DSA functions | none |
| 77efb9b | 2026-12-10 | State the ranges of the WOTS index outputs | none |
| 9f79051 | 2026-12-10 | Assert the domains of ceildiv, replicate and zeros | none |
| c838af3 | 2026-12-10 | State the stateless tree contracts | none |
| 15c681b | 2026-12-10 | State the FXMSS node and signing contracts | none |
| 8ebea7f | 2026-12-10 | Check the FXMSS signature length on entry, drop the index bound | none (assertion placement) |
| dbb607f | 2026-12-10 | Make entry assertions and output ranges normative | none |
| 456fbcf | 2026-12-10 | rewrite claim about stateful faults | none |
| 89ea48d | 2026-12-10 | remove reference to optimized impl | none |
| 2b2fb9a | 2026-12-10 | copyright: stop naming the reference code | none |
| 0c9d7fc | 2026-12-10 | changelog: add section and Version header | none |
| 8d52eca | 2026-12-10 | preamble: add Discussion header | none |
| 4a01ad5 | 2026-12-10 | Review: editorial changes (#128) | none |
| 0870b89 | 2026-12-11 | nit: hash invocations -> SHA256 compressions | none |
| dca921a | 2026-12-11 | signer must commit state before computing | none |

Grouped, no size impact (tooling, tests, CI, `docs/state.md`, or merges): 17fe091, 8741b93, f6f5c54, dc19220, 2d53f1f, c4353a2, 6cee132, 68286f8, c8902ba, 6339894, 70abfa8, 9d8b4f4, d3222f3, ae50ede, d1c8fdc, 59d434c, 883a1c8, f6ec72b, f22ae5b, 1c96981, 820831a, cfc4ea6, 1daa02e, b9464f9, 508e3e3, 071ee15, c77c14f, 1c4521a, a16a7ea, b8073d1, f144acb, 5ecae95, 470ee07, 182764a, c08ba91, 79962e2, 9a04e76, 7bd23b8, 8d3aa1e, aba7b30, plus the 11 merge commits that only bring in the commits above. `impl/meta/stateless_params.py` changed one comment line (a TODO replaced by a link).

## The relocated 0xC2 spec (`pqc-workgroup/CHECKSIGMUX`)

Created 2026-12-05 by importing the file with history (PR #1, merge `94851d6d832cff220962e7cdfc0993d5075cdbd5cc1216aa55b987b33410b49a`). File is now `leaf-version-0xc2.mediawiki` (lower-case c), titled "CHECKSIG Multiplexer", `Version: 0.0.1`.

At HEAD `ae38afd094107eb123dd9c947f541d47a7c3be413029e9520d0975c62ff2df18`:

- Key format `flag || pubkey_data`, flag is the first byte (lines 51-57). So a 48-byte SHRINCS key is still pushed as 49 bytes.
- "No signature scheme flags are defined in this BIP", all of `0x00..0xFF` reserved (lines 113-115); the flag table is a placeholder `XX || YY || ZZ` (lines 119-124). The pinned commit's 0xC2 file defined `0x01`: SHRINCS (pinned `leaf-version-0xC2.mediawiki` line 81). `SHRINCS.md` at HEAD does not mention a flag byte, CHECKSIGMUX or leaf version 0xC2 at all. The only scheme document in the new repo is `schnorr-bip340.mediawiki`, which assigns `0x02` to BIP 340. **So no current document assigns SHRINCS a flag value.** The 1-byte size of the flag is still fixed by the key format.
- Stack element limit 6,000 bytes (lines 45 and 164-168). Unchanged from the pinned file (lines 20, 91, 122).
- **New: mandatory `hash_type` byte.** `OP_CHECKSIG` step: "Parse `signature` as `signature_data || hash_type` ... fail if `hash_type` is invalid", then verify `signature_data` (line 73; `OP_CHECKSIGADD` line 95). "A non-empty CHECKSIGMUX signature MUST be encoded as `signature_data || hash_type` where `hash_type` is the final byte. The valid values ... except SIGHASH_DEFAULT (0x00)" (lines 129-136). Rationale section "Why require an explicit sighash byte?" (lines 266-269). Introduced by `8c31f246c0a371a828c94c95e060c40a5e6935f84714c806f3d38d001bdf190b` ("CHECKSIGMUX: specify sighash type rules", 2026-12-07), merged in PR #23 (`b94dcc30fb6624ed6c4dc7cb18eae9b89ac72ade93f1ca1bdf019c6913982ac2`, 2026-12-07). The pinned 0xC2 file never mentions sighash or `hash_type`; it only gave the SHRINCS signature sizes (line 93: "constant size of 5777 bytes", stateful "from 548 to 4619 bytes").
- Sigops budget is now debited by a per-scheme cost after verification (lines 170-186). This does not change byte sizes. Note that the budget starts at 50 + witness size, so a SHRINCS scheme document will have to pick a cost, and that could limit sigops per input. No SHRINCS cost is defined anywhere yet.

## Open PRs and unmerged branches that would change sizes

`SHRINCS/shrincs-bip`, open PRs (none merged):

| PR | Head | Changes sizes? |
|---|---|---|
| #167 "Change FXMSS leaf index to a 32-bit integer" (head `c8b714da39a106482c2821f27785be5b64346d06`, updated 2026-12-14) | `fxmss-32-bit` | **Yes, but only for depth > 32.** `FXMSS_INDEX_BITS` 64 → 32, `BXMSS_MAX_DEPTH` 64 → 32, `SHRINCS_SF_SIGNATURE_SIZE_MAX` 4619 → 4615 (`1 + 16 + ceildiv(FXMSS_INDEX_BITS, 8) + FXMSS_SIGNATURE_SIZE_MAX`). The leaf index width becomes ceil(min(d, 32) / 8), so UXMSS signatures for k = 33..40 shrink by 1 byte and k ≥ 41 by up to 4 bytes. **k = 1, 5, ≤ 8 unchanged**: the reference code on this PR gives 548, 612, 660, 677, 693 for k = 1, 5, 8, 9, 10. 532 + 16k for k ≤ 8 still holds. |
| #178 failure-mode, #171 security-claims, #108 clarify-state-guide | | No. Prose only (one sentence on state increment failure, BUFF/SUF security sections, state guide). |
| #175 python-zero-padding, #173 keygen-compressions test, #156 SLH-DSA compat test, #144 negative test vectors, #59 cache-management | | No. Implementation refactor, tests, vectors, cache docs. |

Branches without an open PR: `drop-address-to-bytes-stub` (1 commit, refactor), `feature/bds-fix` (cache docs, base ab78e53), `easy-formalization` (PR #82 closed unmerged; adds an assertion). No size changes. All other branches are heads of merged or closed PRs.

`pqc-workgroup/CHECKSIGMUX`, open PRs:

| PR | Changes sizes? |
|---|---|
| #28 "v0.0.2 adds restrictions on copy opcodes" (head `22d1a7e3...`, 2026-12-14) | No byte-size change. Keeps 6,000, `flag \|\| pubkey_data` and `signature_data \|\| hash_type`. Forbids `OP_DUP`, `OP_2DUP`, `OP_3DUP`, `OP_OVER`, `OP_2OVER`, `OP_TUCK`, `OP_PICK` and `OP_IFDUP` on elements over 520 bytes. Our single-key `<flag\|\|pk> OP_CHECKSIG` leaf copies nothing. |
| #27 pass the signature message explicitly | No. Keeps `hash_type`. |
| #26 schnorr-bip340: take hash_type from the parent BIP | No for SHRINCS. It confirms the parent rule: "A signature for this scheme is therefore always 65 bytes ... The 64-byte form ... is invalid." |
| #25 signature message vectors | No. |

## What in pqweight would need updating

### A. Citations only (sizes stay as they are)

The pinned commit is still a valid source for 548 / 612 / 5,777 / 49 / 6,000. These places cite `leaf-version-0xC2.mediawiki` in `SHRINCS/shrincs-bip` or call `0xC2` "the SHRINCS leaf version". At HEAD that file is a redirect and the 0xC2 spec is a generic multiplexer with no SHRINCS flag:

- `crates/pqweight/src/shrincs.rs` lines 5-7 (source note), 29-31 (`KEY_PUSH` doc cites `leaf-version-0xC2.mediawiki`), 63-64 (assumption strings).
- `crates/pqweight-cli/tests/cli.rs` lines 1511, 2413-2414 (assumption strings asserted verbatim).
- `crates/pqweight/tests/table.rs` lines 118-121 (comment).
- `crates/pqweight-cli/src/main.rs` lines 876-877 (footnotes 2 and 3: "the SHRINCS leaf version 0xC2", "in a 0xC2 leaf"), and the matching fixture `crates/pqweight-cli/tests/fixtures/table.md` lines 104-105.
- `docs/migration-templates.md` lines 21, 147, 155 ("the algorithm flag that leaf version `0xC2` reads"), 184.
- `scripts/second-calculation.py` line 570.

### B. If we adopt the `hash_type` byte (decision needed)

The current 0xC2 draft makes every non-empty signature item `SIG + 1`. For the SHRINCS rows, which explicitly assume a 0xC2 leaf, the witness signature item becomes 549 / 613 / 5,778. This is +1 witness byte per SHRINCS signature: +1 WU in regime (a), and +1 pqdata byte in regime (c) if the byte travels with the signature item. Whether it counts as a discounted "signature byte" in regime (b) is our call. Options:

1. Keep `SIG` as the bare scheme signature and add the 1-byte `hash_type` in the leaf-0xC2 templates, the same way the flag byte is added to `KEY`. This keeps `Shrincs::sizes()` honest to `SHRINCS.md`.
2. Fold it into the cited `SIG` (549 / 613 / 5,778). Simpler, but then the number no longer matches any constant in `SHRINCS.md`.
3. Leave it out and state that the rows follow the pinned 0xC2 text, which had no `hash_type`.

Places that change under options 1 or 2:

- `crates/pqweight/src/shrincs.rs`: `stateful_size` / `STATELESS` (lines 22-28) or a new `HASH_TYPE` constant, plus the test at lines 80-84.
- `docs/migration-templates.md` lines 17-19 and 151-153 (tables), 23 ("There is no separate sighash byte", which needs a SHRINCS/0xC2 exception), 155, and the pricing worked numbers.
- `crates/pqweight/tests/table.rs` lines 106-138 (worked check: witness `3 + 548`, 1,188 WU and the regime (c) 1,730 per block figure).
- `crates/pqweight-cli/tests/cli.rs` lines 2349-2353 (`shrincs-k1/k5/stateless` sizes).
- `scripts/second-calculation.py` lines 59-69 and 570 (the independent recomputation must agree).
- `crates/pqweight-cli/src/main.rs` footnote 3 (line 877) and `crates/pqweight-cli/tests/fixtures/table.md` (every SHRINCS row).
- `README.md` line 40 (548 and 612 bytes, 5,777 bytes). Lines 149-161 use `--sig-bytes 548` as a user-supplied example; they can stay as long as the text does not claim 548 is the 0xC2 item size.
- `.scratch/weight-table/issues/03-pricing-regimes-table.md` line 28 (record of the pinned values).

### C. Nothing to change for PR #167 unless we add rows deeper than k = 32

`532 + 16k for k ≤ 8` and the k = 1, 5 and BXMSS depth-10 (693) figures hold whether or not #167 merges. If it merges, the "leaf index grows past k = 8" wording stays true, but the index now caps at 4 bytes, not 8.

## Open questions

- Which flag value will SHRINCS get, and in which document? None is assigned at either HEAD. Only the 1-byte size matters to pqweight.
- Will a SHRINCS scheme document for CHECKSIGMUX define a sigops cost that limits how many SHRINCS checks fit in one input's budget? That doesn't change byte counts, but it could cap multisig templates.
- The `hash_type` byte: pick option 1, 2 or 3 above.
