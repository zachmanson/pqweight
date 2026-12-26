# Migration templates

The exact migrated bytes of every **Migration template**: what each input's scriptSig and witness become, and when the transaction gains the segwit marker and flag. These are the stated assumptions of ADR 0002 written out byte by byte.

This doc is the spec both implementations are written from: `crates/pqweight/src/migration.rs` and the **Second calculation** (`scripts/second-calculation.py`, ticket 21). When they disagree, this doc decides which one is wrong. It was written from the tickets (01, 02, 05, 06, 09 and the pq-migration spec, then the new-key-types spec for every P2MR leaf below), not from the Rust.

## Sizes

| Signer | `--scheme` | `SIG` | `PK` (as pushed) | Post-quantum |
|---|---|---|---|---|
| secp256k1 | `secp256k1` | 64 | 32 | no |
| P-521 | `p521` | 132 | 66 | no |
| SHRINCS stateful k=1 | `shrincs-k1` | 548 | 48 | yes |
| SHRINCS stateful k=5 | `shrincs-k5` | 612 | 48 | yes |
| SHRINCS stateless | `shrincs-stateless` | 5,777 | 48 | yes |
| P-521 + SHRINCS stateful k=1 | `p521-shrincs-k1` | 679 (131 + 548) | 115 (1 + 66 + 48) | yes |
| P-521 + SHRINCS stateless | `p521-shrincs-stateless` | 5,908 (131 + 5,777) | 115 (1 + 66 + 48) | yes |
| ML-DSA-44 | `ml-dsa-44` | 2,420 | 1,312 | yes |
| ML-DSA-65 | `ml-dsa-65` | 3,309 | 1,952 | yes |
| ML-DSA-87 | `ml-dsa-87` | 4,627 | 2,592 | yes |
| Falcon-512 | `falcon-512` | 666 (fixed padded size) | 897 | yes |
| SLH-DSA-128s | `slh-dsa-128s` | 7,856 | 32 | yes |
| SLH-DSA-128f | `slh-dsa-128f` | 17,088 | 32 | yes |

The first seven are the **Signers** the two current draft soft forks add; the last six are Parameter sets, which are in neither. Sources:

- **secp256k1**: BIP 340 (64-byte signature, 32-byte x-only key), which the Hashstone draft `bip-tapscript-c2.md` keeps in leaf version `0xc2`. Hashstone only: Waystone has no secp256k1-alone key.
- **P-521**: the Hashstone drafts `bip-p521-schnorr.md` (66-byte nonce point and 66-byte scalar; 66-byte packed key) and `bip-tapscript-c2.md`. Waystone's own P-521 key is a 131-byte signature and a 1 + 66 byte key, one byte less and one byte more, so a Wallet spend weighs the same.
- **SHRINCS**: draft BIP 363. A stateful signature is leaf height 1 + randomizer 16 + leaf index 1 (for k ≤ 8) + an FXMSS signature of `2 + 512 + 16k`, so 532 + 16k; a stateless one is `SHRINCS_SL_SIGNATURE_SIZE`; the key is 48. The stateful size holds for an unbalanced tree that can make at least k + 1 signatures: its last signature sits at the same depth as the one before it, so it is 16 bytes shorter (k = 5 is 596 bytes from a key that can make 5 signatures, 612 from one that can make 6). The key is pushed plain, as in `bip-tapscript-c2.md`.
- **P-521 + SHRINCS**: Waystone's proposal text (2026-12-17) only; no BIP draft of it was found. One concatenated signature, one concatenated key behind a 1-byte key type. The text gives the P-521 part as 131 bytes and doesn't specify its encoding.
- **ML-DSA** from FIPS 204 Table 2, **SLH-DSA** from FIPS 205 Table 2 (the SHA2 and SHAKE parameter sets have the same sizes), **Falcon-512** from the round-3 spec Table 3.3 (`sbytelen`, the padded size; PQClean's unpadded `falcon-512` allows up to 752). All cross-checked against PQClean's `api.h`.

The Hashstone drafts are `bitcoin-hashstone/bips` PR #4 at commit `621d3bb8e3ccf8643a1313177a997361cb538d52` (2026-12-22). BIP 363 is `bitcoin/bips` PR #2407 at commit `19e39029f73ff8a1b096ec67798d8d9675955406` (2026-12-18). All of these are drafts that move.

**No `hash_type`.** Both proposals make the signature's trailing `hash_type` byte optional, so no `SIG` has one.

**Post-quantum** is no for secp256k1 and P-521: Shor's algorithm breaks both. A P-521 + SHRINCS signature has a post-quantum part, SHRINCS, so it counts as post-quantum. User-supplied sizes are neither: the tool can't know.

A size check (`crates/pqweight/tests/signature_sizes.rs`) also measures a real, verified signature and key from secp256k1, every SHRINCS Signer and every Parameter set. It covers sizes only, not the templates below, and not P-521 or P-521 + SHRINCS, whose sizes rest on the texts above.

Below, `SIG` is a migrated signature and `PK` a migrated public key: that many bytes, contents irrelevant. A migrated signature is `SIG` bytes whatever the signature it replaces was (64, 65 or a DER length). No template adds a sighash byte on top of `SIG`.

## Encoding rules

- **Witness**: a compact-size item count, then each item as a compact-size length and its bytes. Compact size is 1 byte below 253, 3 bytes (`fd` + 2) up to 65,535, 5 bytes (`fe` + 4) above.
- **Push inside a script** (the shortest push): 1 to 75 bytes is one opcode byte; up to 255 is `OP_PUSHDATA1` + 1 length byte; up to 65,535 is `OP_PUSHDATA2` + 2 length bytes. So a `PK` push is one opcode byte at secp256k1, P-521, SHRINCS and SLH-DSA (32, 66, 48 and 32 bytes), `4c <1-byte length> <PK>` at P-521 + SHRINCS (115) and `4d <2-byte length> <PK>` at ML-DSA and Falcon-512. A `SIG` witness item has a 1-byte length prefix at secp256k1 and P-521 (64 and 132 bytes) and a 3-byte one at every other Signer; a user-supplied `SIG` follows the same rule.
- **A script that grows** (multisig, contract, single-key or multi-key leaf) is rebuilt in full first; its length prefix, as a witness item, comes from its new length.
- **Only the listed bytes change.** Outpoint, sequence, outputs, version and locktime are unchanged.

## Marker and flag

The migrated transaction is serialized as segwit (with the `00 01` marker and flag, and one witness per input) exactly when at least one input's migrated witness has at least one item. Otherwise it is serialized without them. An input whose witness stays empty in a segwit transaction is written as `00` (zero items).

So a transaction with no witness today gains 2 bytes of marker and flag, plus one `00` byte for every input left without witness items, as soon as one input migrates into the witness. Weight = 3 × stripped size + total size, vsize = weight ÷ 4 rounded up.

## Templates

`m` is the multisig threshold's m, `n` its n.

### Coinbase

scriptSig and witness unchanged.

### Pay-to-anchor

scriptSig (empty) and witness (empty or absent) unchanged.

### Wallet spends: P2WPKH, P2SH-P2WPKH, P2PKH and P2TR key-path

All four become the same spend: a depth-1 leaf of a P2MR output (BIP 360), the input `pqweight table` prices ("Transaction shape", "Byte layout").

- scriptSig: empty. P2MR is a native witness program, so P2SH-P2WPKH loses its one push of `0014<20 bytes>` (23 bytes) and P2PKH its signature and key.
- Witness: `[SIG, leaf, control block]`, replacing whatever witness there was.
- Leaf: a push of `PK`, then `OP_CHECKSIG`.
- Control block: 33 bytes, the control byte plus one 32-byte sibling hash. Depth 1 because a realistic output has a second, fallback leaf. There is no original tree to keep the depth of, unlike the script-path templates below.

### Multisig: P2WSH, P2SH-P2WSH and P2SH

Today: `[<empty>, sig_1 … sig_m, script]`, script `OP_m <key_1> … <key_n> OP_n OP_CHECKMULTISIG`. P2WSH and P2SH-P2WSH carry these as the witness, with 33-byte keys. P2SH carries them as scriptSig pushes (`OP_0 <sig_1> … <sig_m> <script push>`), with 33 or 65-byte keys.

All three become the same spend, a depth-1 leaf of a P2MR output, for the same reasons as Wallet spends: there is no tree today, and a realistic output has a second, fallback leaf.

- scriptSig: empty. P2SH-P2WSH loses its one push of `0020<32 bytes>` (35 bytes) and P2SH its signatures and script.
- Witness: `[SIG × m, <empty> × (n − m), leaf, control block]`, so n + 2 items. Each key takes one stack item: a signature, or an empty item if it doesn't sign. There is no dummy item. Which positions are empty depends on who signs and doesn't change the size.
- Leaf: a push of `PK` then `OP_CHECKSIG`, then a push of `PK` and `OP_CHECKSIGADD` for each of the other n − 1 keys, then `OP_m OP_NUMEQUAL`. `OP_m` keeps its original encoding (1 byte for 1 to 16, `01 xx` for 17 to 20). There is no `OP_n`. Every key, 33 or 65 bytes, becomes `PK`.
- Control block: 33 bytes, as for Wallet spends.

This is the form the Hashstone draft `bip-tapscript-c2.md` uses, and the `multi_a` leaf P2TR script-path multi-key already prices. Tapscript disables `OP_CHECKMULTISIG`, so its layout can't carry over.

### P2TR script-path single-key

Today: witness `[stack items…, leaf, control block]`, no annex. The leaf has exactly one signature check: one `OP_CHECKSIG`, `OP_CHECKSIGVERIFY` or `OP_CHECKSIGADD`, right after a direct push of exactly 32 bytes (the key).

- scriptSig: unchanged (empty).
- Stack items: an item of 64 or 65 bytes becomes `SIG`. There is at most one. Every other item is unchanged. With none (an empty signature, as in `<key> OP_CHECKSIG OP_NOTIF … OP_ENDIF`), no `SIG` is written, but the leaf's key still becomes `PK`: the key grows whether or not this spend signs with it.
- Leaf: the 32-byte push right before the one check op becomes a push of `PK`. Every other op and push is unchanged, including other 32-byte pushes.
- Control block: `33 + 32k` bytes becomes `1 + 32k` bytes: the leaf-version byte plus the unchanged k-level Merkle path. The 32-byte internal key is dropped. A single-leaf tree (k = 0) stays at depth zero, with a 1-byte control block: BIP 360 0.13.0 (2026-12-04) executes a depth-zero leaf like any other. It also says wallet policy may discourage creating such outputs and relay policy may discourage spending them, which this template doesn't model.
- Witness: `[stack items', leaf', control block']`.

### P2TR script-path multi-key

Today: as single-key, but the leaf has two or more signature checks (`OP_CHECKSIG`, `OP_CHECKSIGVERIFY`, `OP_CHECKSIGADD`), each right after a direct push of exactly 32 bytes. This covers `multi_a` (`<key> OP_CHECKSIG <key> OP_CHECKSIGADD … OP_m OP_NUMEQUAL`) and `OP_CHECKSIGVERIFY` chains.

- scriptSig: unchanged (empty).
- Stack items: every item of 64 or 65 bytes becomes `SIG`. There are at most as many as the leaf has checks. Every other item is unchanged, including the empty items `multi_a` takes for keys that don't sign.
- Leaf: the 32-byte push right before each check op becomes a push of `PK`. Every other op and push is unchanged.
- Control block: as single-key.
- Witness: `[stack items', leaf', control block']`.

Which signature belongs to which key doesn't matter: the size depends only on how many there are.

Worked example, the `p2tr-multi-a` Fixture at ML-DSA-44: `multi_a(2,A,B,C)` signed by 2 of the 3 keys, witness `[<64>, <64>, <empty>, leaf, control block]`. The leaf is `20 <A> ac 20 <B> ba 20 <C> ba 52 9c`, 104 bytes. The control block is 33 bytes (k = 0). leaf' = 104 − 3 × 33 + 3 × (3 + 1,312) = 3,950. control block' = 1. Witness = 1 + 2 × (3 + 2,420) + 1 + (3 + 3,950) + (1 + 1) = 8,803. Template weight = 4 × 41 + 8,803 = 8,967.

### Contract: P2WSH and P2SH-P2WSH

Today: witness `[stack items…, script]`.

Both become the same spend, one depth-1 leaf of a P2MR output.

- scriptSig: empty. P2SH-P2WSH loses its one push of `0020<32 bytes>` (35 bytes).
- Script: every direct push (opcode `0x01` to `0x4b`) that is key-shaped becomes a push of `PK`. Every other byte is unchanged, including keys pushed with `OP_PUSHDATA1`/`2`.
- Stack items (every witness item before the script):
  - key-shaped: becomes `PK` bytes;
  - otherwise a strict-DER signature: becomes `SIG` bytes;
  - otherwise unchanged (preimages, hashes, empty items, selectors).
- Control block: 33 bytes, as for Wallet spends.
- Witness: `[stack items', script', control block]`. `script'` is the leaf.

The whole script stays one leaf. A wallet would more likely give each branch its own leaf and reveal only the one it spends, but that means redesigning each contract, so this usually overstates a contract that would be split. (Not always: each extra tree level adds a 32-byte hash, so splitting off a shorter branch costs more than it saves.)

`OP_CHECKMULTISIG(VERIFY)` and its dummy item are carried like every other byte. Tapscript disables both opcodes, so here they stand in for the `OP_CHECKSIGADD` form, which weighs 2n − m − 2 WU more for an m-of-n up to 16 keys (2 more for a 2-of-3, 1 less for a 1-of-1).

**Key-shaped**: 33 bytes starting `02` or `03`, or 65 bytes starting `04`.

**Strict-DER signature**: the item is `30 L 02 Lr <r> 02 Ls <s> <sighash>`, where the item is 9 to 73 bytes long, `Lr` and `Ls` are each at least 1, `L = Lr + Ls + 4`, and the item is `L + 3` bytes: the lengths account for every byte, with the sighash byte last. This is BIP66's layout only: its rules against negative or zero-padded integers are not checked.

## Worked checks

Figures from the tickets, re-derived from the rules above.

- **P2WPKH, ML-DSA-44** (empty scriptSig, so 41 non-witness bytes): leaf = 3 + 1,312 + 1 = 1,316. Witness = 1 + (3 + 2,420) + (3 + 1,316) + (1 + 33) = 3,777. Template weight = 4 × 41 + 3,777 = 3,941. P2SH-P2WPKH, P2PKH and P2TR key-path inputs come out the same.
- **P2WPKH, secp256k1**: leaf = 1 + 32 + 1 = 34. Witness = 1 + (1 + 64) + (1 + 34) + (1 + 33) = 135. Template weight = 164 + 135 = 299.
- **P2WPKH, P-521**: leaf = 1 + 66 + 1 = 68. Witness = 1 + (1 + 132) + (1 + 68) + (1 + 33) = 237. Template weight = 164 + 237 = 401.
- **P2WPKH, P-521 + SHRINCS k=1**: leaf = 2 + 115 + 1 = 118. Witness = 1 + (3 + 679) + (1 + 118) + (1 + 33) = 836. Template weight = 164 + 836 = 1,000.

- **Multisig 2-of-3, ML-DSA-44** (Fixture `p2wsh-multisig`): leaf = 3 × (3 + 1,312 + 1) + 1 + 1 = 3,950 bytes, a 3-byte prefix. Witness = 1 (count) + 2 × (3 + 2,420) + 1 (empty item) + (3 + 3,950) + (1 + 33) = 8,835. Template weight = 4 × 41 + 8,835 = 8,999. The P2SH-P2WSH and P2SH forms come out the same.
- **Multisig 2-of-3, secp256k1**: leaf = 3 × (1 + 32 + 1) + 1 + 1 = 104. Witness = 1 + 2 × (1 + 64) + 1 + (1 + 104) + (1 + 33) = 271. Template weight = 164 + 271 = 435.
- **Contract, ML-DSA-44** (Fixture `p2wsh-pk`, stack one signature, script `21<key>ac`): script' = 3 + 1,312 + 1 = 1,316. Witness = 1 + (3 + 2,420) + (3 + 1,316) + (1 + 33) = 3,777. Template weight = 164 + 3,777 = 3,941, the same as a Wallet spend, since it is the same leaf.
- **P2TR script-path single-key, ML-DSA-44** (Fixture `p2tr-scriptpath`, leaf `20<key>ac`, control block 33 bytes, so k = 0): leaf' = 3 + 1,312 + 1 = 1,316. control block' = 1. Witness = 1 + (3 + 2,420) + (3 + 1,316) + (1 + 1) = 3,745.

## Transaction shape

The synthetic transactions `pqweight table` prices (ticket 03 of the weight-table spec). A **Transaction shape** is only its counts: 1-in/1-out, 1-in/2-out and 2-in/2-out, with every input spent the same way. Unlike the templates above, nothing is read from a real transaction.

### Signers

Every Signer of "Sizes", in that order, with its `SIG`. `KEY`, the bytes the leaf pushes, is its `PK`.

### Byte layout

All sizes in bytes. Compact sizes and pushes follow "Encoding rules".

- **Overhead**: version 4, input count 1, output count 1, locktime 4 (non-witness); segwit marker and flag 2 (witness).
- **Output**: value 8, script length 1, 34-byte scriptPubKey (P2MR `OP_2 <32>`, the same size as P2TR). 43, non-witness.
- **Input**, non-witness: outpoint 36, scriptSig length 1 (empty scriptSig), sequence 4. 41.
- **Migrated input witness**, a depth-1 P2MR leaf spend: `[SIG, leaf, control block]`, where leaf = push(`KEY`) + `OP_CHECKSIG` and the control block is 33 (control byte plus one 32-byte sibling hash). Depth 1 because a realistic output has a second, fallback leaf; a single-leaf output is valid and spends 32 WU cheaper. Witness = 1 (item count) + compact(`SIG`) + `SIG` + compact(leaf) + leaf + 1 + 33.
- **Baseline**: the same shape with every input a P2TR key-path spend today, witness `[<64>]` = 1 + 1 + 64 = 66. At 1-in/1-out that is 4 × (10 + 41 + 43) + 2 + 66 = 376 + 2 + 66 = 444 WU: the `p2tr-keypath` Fixture's Oracle 396 WU plus 4 × 12 for a 34-byte output instead of its 22-byte one.

Non-witness weight N = 4 × (10 + 41 × inputs + 43 × outputs). Witness W = 2 + inputs × migrated input witness. `S` = inputs × `SIG`, the signature bytes. `P` = inputs × (compact(`SIG`) + `SIG`), the signature items. For a Signer that is not post-quantum, S = P = 0.

### Pricing regimes

Every regime other than (a) is a hypothetical from public discussion, not a proposal.

**Which signatures.** (b) and (c) apply to signatures with a post-quantum part. secp256k1 and P-521 signatures stay in the witness at full weight, so those rows weigh the same under all three regimes, with 0 pqdata bytes. A P-521 + SHRINCS signature is one item and gets the regime whole. User-supplied sizes are treated as post-quantum.

| Regime | Weight | Fee at 10 sat/vB | pqdata bytes | Max txs per block |
|---|---|---|---|---|
| (a) Today | N + W | 10 × vsize | 0 | ⌊4,000,000 / weight⌋ |
| (b) 1:6 | N + W − S + ⌈4S / 6⌉ | 10 × vsize | 0 | ⌊4,000,000 / weight⌋ |
| (c) pqdata area | N + W − P | not defined | P | min(⌊4,000,000 / weight⌋, ⌊10,000,000 / P⌋) |

- vsize = ⌈weight / 4⌉ in every regime.
- **(b)** is ajtowns' 1:6 example: each signature byte weighs 4/6 WU instead of 1. The signature's length prefix and the key stay at 1 WU. Rounded up once per transaction, not per input. The 32 WU per-input witness-style commitment of the example is left out (sipa's −8 vB offset).
- **(c)** moves each signature item, its length prefix included, out of the witness into a separate pqdata area that does not count toward 4,000,000 WU. The witness keeps `[leaf, control block]`, so its item count stays 1 byte. The pqdata area holds the items as they left, so pqdata bytes are P: each signature with its length prefix (the area's own encoding isn't specified anywhere; sipa's styled witness keeps the witness encoding, length prefixes included). 10,000,000 bytes per block is ajtowns' sizing. No proposal prices pqdata, so there is no fee. ajtowns' 100 kB per-transaction pqdata cap is never reached (at most 2 × (3 + 17,088) = 34,182).
- **Ratio** = weight ÷ the baseline's weight (today), as hundredths rounded half up: ⌊(100 × weight + ⌊baseline / 2⌋) / baseline⌋.

Every signature here except secp256k1's and P-521's exceeds tapscript's 520-byte stack element limit, so those rows assume a leaf version whose limits admit their sizes. Both SLH-DSA signatures (7,856 and 17,088) also exceed the 6,000-byte limit of the Hashstone draft's leaf version `0xc2`.

### Worked check

ML-DSA-44, 1-in/1-out: N = 4 × (10 + 41 + 43) = 376. Leaf = 3 + 1,312 + 1 = 1,316. Migrated input witness = 1 + 3 + 2,420 + 3 + 1,316 + 1 + 33 = 3,777, W = 3,779. (a) 4,155 WU, vsize 1,039, fee 10,390, ratio 9.36, 962 per block. (b) 4,155 − 2,420 + ⌈9,680 / 6⌉ = 1,735 + 1,614 = 3,349. (c) 4,155 − 2,423 = 1,732 WU, pqdata 2,423, min(2,309, 4,127) = 2,309 per block.

P-521 + SHRINCS k=1, 1-in/2-out: N = 4 × (10 + 41 + 86) = 548, W = 2 + 836 = 838. (a) 1,386 WU. (b) 1,386 − 679 + ⌈2,716 / 6⌉ = 707 + 453 = 1,160. (c) 1,386 − 682 = 704 WU, pqdata 682.

P-521, 1-in/1-out: N = 376, W = 2 + 237 = 239. 615 WU under (a), (b) and (c), pqdata 0, 6,504 per block.

## Pricing regimes on migrated transactions

How `migrate` and `aggregate` price a real migrated transaction under each Pricing regime (ticket 04 of the weight-table spec). The rules are the ones in "Transaction shape", "Pricing regimes", applied to the bytes the templates above build. Only fully mapped transactions have a migrated total, so only they are priced.

**PQ signatures.** The signature items a template writes, each `SIG` bytes:

- P2WPKH, P2SH-P2WPKH, P2PKH, P2TR key-path: one.
- P2TR script-path single-key and multi-key: one per signature it swaps (each 64 or 65-byte stack item). Empty slots count 0, so a single-key leaf spent with an empty signature has none.
- P2WSH, P2SH-P2WSH and P2SH multisig: m, every signature counts. The n − m empty items count 0.
- P2WSH and P2SH-P2WSH contract: one per signature it swaps (each strict-DER stack item).
- Pay-to-anchor, coinbase: none.

`S` = the transaction's signature count × `SIG`. `P` = the witness bytes those items take: compact(`SIG`) + `SIG` each. At secp256k1 and P-521 no signature is post-quantum, so the count is 0 and every regime gives the migrated weight, with 0 pqdata bytes.

- **(a)** weight = the migrated weight.
- **(b)** weight = migrated weight − S + ⌈4S / 6⌉, rounded once per transaction.
- **(c)** every signature item leaves its input's witness, which keeps its other items. Weight = migrated weight − P − whatever each input's item count loses by being re-encoded with fewer items (a compact size: nothing unless the count crosses 252, which no template here does in practice). pqdata bytes = P. No fee.
- vsize = ⌈weight / 4⌉ in every regime.

`aggregate` sums each regime over the fully mapped transactions, as it sums the migrated total: vsize and fee per transaction, each rounded up on its own. Blocks needed = max(Σ weight / 4,000,000, Σ pqdata bytes / 10,000,000).

Worked check, the `p2wsh-multisig` Fixture (2-of-3) at ML-DSA-44: migrated 9,165 WU, S = 4,840. (b) 9,165 − 4,840 + ⌈19,360 / 6⌉ = 4,325 + 3,227 = 7,552. (c) 9,165 − 2 × 2,423 = 4,319 WU (the item count goes 5 → 3, still 1 byte), pqdata 2 × 2,423 = 4,846.

## Move layouts

The transactions **Move cost** counts (ticket 22): an unspent **Exposed coin** spent with today's signature, before any soft fork disables it, into a PQ output. Unlike the templates above, nothing here is post-quantum except the output; these are stated assumptions in the same sense as ADR 0002.

### Which coins

Read from the coin's scriptPubKey as the UTXO snapshot stores it:

- **P2PK compressed**: `21 <33-byte key> ac` (snapshot compressed-script codes 2 and 3).
- **P2PK uncompressed**: `41 04 <64 bytes> ac` with a valid key (codes 4 and 5). A P2PK script whose key is not on the curve is stored raw by Core and is not counted: nobody can spend it, so nothing can move it or steal it. Hybrid-encoded keys (prefix `06` or `07`) are also stored raw and not counted; they are rare enough not to matter, and leaving them out keeps the result a lower bound.
- **Bare multisig m-of-n**: exactly `OP_m <n keys> OP_n OP_CHECKMULTISIG`, 1 ≤ m ≤ n ≤ 20, every key a direct push of 33 or 65 bytes, as the P2SH multisig template reads its script. One row per threshold. Only lengths are checked, so a key with a hybrid prefix is counted here, unlike in P2PK.
- **P2TR**: exactly `51 20 <32 bytes>`.

Every other coin is not an Exposed coin, including P2PKH, P2SH, P2WPKH and P2WSH whose key was revealed by address reuse (the snapshot can't show reuse, so Move cost is a lower bound).

### Spends

Every input has a 36-byte outpoint and a 4-byte sequence. A signature is a 72-byte DER signature including its sighash byte, or a 64-byte Schnorr signature (default sighash, no sighash byte).

| Exposed coin | scriptSig | Witness | Spend weight |
|---|---|---|---|
| P2PK (either) | `48 <72>`: 73 bytes | none | 4 × (36 + 1 + 73 + 4) = 456 |
| Bare multisig m-of-n | `00`, then m × `48 <72>`: 1 + 73m bytes | none | 4 × (36 + len(1 + 73m) + 1 + 73m + 4) |
| P2TR | empty | `[<64>]`: 1 + 1 + 64 = 66 bytes | 4 × (36 + 1 + 4) + 66 = 230 |

`len(x)` is the compact size of the scriptSig length: 1 byte up to 252, 3 bytes above. So bare multisig is 460 at m = 1, 752 at m = 2, 1,044 at m = 3, and 4 × (36 + 3 + 1,169 + 4) = 4,848 at m = 16.

P2TR is the key-path spend. Coins that can only be spent by script path (such as inscription commit outputs) cost more, so for them this is a lower bound.

### PQ output

A BIP-360 style output: 8-byte value, 1-byte script length, 34-byte scriptPubKey (a version opcode and a 32-byte push). 43 bytes, 172 WU.

### Floor and ceiling

- **Floor** (perfect consolidation): the sum of the coins' spend weights. Transaction overhead and outputs are shared by so many coins that they round to nothing. Each kind is assumed to be swept on its own, so a P2PK or bare multisig input never pays the 1-byte empty witness it would need in a transaction that also spends P2TR.
- **Ceiling** (one coin per transaction, 1 input, 1 output): spend weight + 40 (version 4, input count 1, output count 1, locktime 4 bytes, at 4 WU each) + 172 (the PQ output), + 2 for a P2TR coin (the segwit marker and flag at 1 WU each).

So the ceiling is 668 per P2PK coin, 672 for bare multisig 1-of-n, 964 for 2-of-n, 1,256 for 3-of-n, and 444 per P2TR coin.

Blocks = weight ÷ 4,000,000, assuming blocks hold nothing but moves. Every result is also reported for coins of at least 546 sats only, leaving out inscription postage and data outputs nobody will pay to move.
