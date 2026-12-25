# Migration templates

The exact migrated bytes of every **Migration template**: what each input's scriptSig and witness become, and when the transaction gains the segwit marker and flag. These are the stated assumptions of ADR 0002 written out byte by byte.

This doc is the spec both implementations are written from: `crates/pqweight/src/migration.rs` and the **Second calculation** (`scripts/second-calculation.py`, ticket 21). When they disagree, this doc decides which one is wrong. It was written from the tickets (01, 02, 05, 06, 09 and the pq-migration spec), not from the Rust.

## Sizes

| Parameter set | `--scheme` | PQ signature | PQ public key |
|---|---|---|---|
| ML-DSA-44 | `ml-dsa-44` | 2,420 | 1,312 |
| ML-DSA-65 | `ml-dsa-65` | 3,309 | 1,952 |
| ML-DSA-87 | `ml-dsa-87` | 4,627 | 2,592 |
| Falcon-512 | `falcon-512` | 666 (fixed padded size) | 897 |
| SLH-DSA-128s | `slh-dsa-128s` | 7,856 | 32 |
| SLH-DSA-128f | `slh-dsa-128f` | 17,088 | 32 |
| SHRINCS stateful k=1 | `shrincs-k1` | 549 (548 + `hash_type`) | 49 (`flag \|\| pk`) |
| SHRINCS stateful k=5 | `shrincs-k5` | 613 (612 + `hash_type`) | 49 (`flag \|\| pk`) |
| SHRINCS stateless | `shrincs-stateless` | 5,778 (5,777 + `hash_type`) | 49 (`flag \|\| pk`) |

Sources: ML-DSA from FIPS 204 Table 2, SLH-DSA from FIPS 205 Table 2 (the SHA2 and SHAKE parameter sets have the same sizes), Falcon-512 from the round-3 spec Table 3.3 (`sbytelen`, the padded size; PQClean's unpadded `falcon-512` allows up to 752). All cross-checked against PQClean's `api.h`. SHRINCS from the draft BIP `SHRINCS/shrincs-bip` at commit `aba7b30` (2026-12-13): stateful is 532 + 16k bytes for k ≤ 8, stateless is `SHRINCS_SL_SIGNATURE_SIZE`, and the key is 48. The generic leaf version 0xC2 draft, `pqc-workgroup/CHECKSIGMUX` at commit `ae38afd` (2026-12-14), adds 1 byte to each: a flag before the key and a `hash_type` at the end of every non-empty signature. SHRINCS rows carry both in every template. They come from the leaf format, not from SHRINCS, and no document assigns SHRINCS a flag value yet. SHRINCS rows are Signers, not Parameter sets: a stateful signature grows with k. A size check (`crates/pqweight/tests/signature_sizes.rs`) also measures a real, verified signature and key from every Signer in the table; it covers sizes only, not the templates below, and for SHRINCS not the 2 bytes the leaf format adds.

Below, `SIG` is a PQ signature and `PK` a PQ public key: that many bytes, contents irrelevant. A PQ signature is `SIG` bytes whatever the signature it replaces was (64, 65 or a DER length). No template adds a sighash byte on top of `SIG`; for SHRINCS, `SIG` already includes its one `hash_type` byte.

## Encoding rules

- **Witness**: a compact-size item count, then each item as a compact-size length and its bytes. Compact size is 1 byte below 253, 3 bytes (`fd` + 2) up to 65,535, 5 bytes (`fe` + 4) above.
- **Push inside a script** (the shortest push): 1 to 75 bytes is one opcode byte; up to 255 is `OP_PUSHDATA1` + 1 length byte; up to 65,535 is `OP_PUSHDATA2` + 2 length bytes. So a `PK` push is `20 <32>` at SLH-DSA-128s and -128f and `4d <2-byte length> <PK>` at ML-DSA and Falcon-512. Every `SIG` in "Sizes" is 253 to 65,535 bytes, so its witness length prefix is 3 bytes; a user-supplied `SIG` below 253 bytes has a 1-byte prefix.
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

### P2WSH multisig

Today: witness `[<empty>, sig_1 … sig_m, script]`, script `OP_m <key_1> … <key_n> OP_n OP_CHECKMULTISIG`.

- scriptSig: unchanged (empty).
- Witness: `[<empty>, SIG × m, script']`, where `script'` is `OP_m`, then n pushes of `PK`, then `OP_n`, then `OP_CHECKMULTISIG`. `OP_m` and `OP_n` keep their original encoding (1 byte for 1 to 16, `01 xx` for 17 to 20).

### P2SH-P2WSH multisig

- scriptSig: unchanged (the one push of `0020<32 bytes>`).
- Witness: as P2WSH multisig.

### P2SH multisig

Today: no witness; scriptSig `OP_0 <sig_1> … <sig_m> <script push>`, with 33 or 65-byte keys in the script.

- scriptSig: becomes empty.
- Witness: as P2WSH multisig, built from the script in the last scriptSig push. Every key, 33 or 65 bytes, becomes `PK`.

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

### P2WSH contract

Today: witness `[stack items…, script]`.

- scriptSig: unchanged (empty).
- Script: every direct push (opcode `0x01` to `0x4b`) that is key-shaped becomes a push of `PK`. Every other byte is unchanged, including keys pushed with `OP_PUSHDATA1`/`2`.
- Stack items (every witness item before the script):
  - key-shaped: becomes `PK` bytes;
  - otherwise a strict-DER signature: becomes `SIG` bytes;
  - otherwise unchanged (preimages, hashes, empty items, selectors).
- Witness: `[stack items', script']`.

**Key-shaped**: 33 bytes starting `02` or `03`, or 65 bytes starting `04`.

**Strict-DER signature**: the item is `30 L 02 Lr <r> 02 Ls <s> <sighash>`, where the item is 9 to 73 bytes long, `Lr` and `Ls` are each at least 1, `L = Lr + Ls + 4`, and the item is `L + 3` bytes: the lengths account for every byte, with the sighash byte last. This is BIP66's layout only: its rules against negative or zero-padded integers are not checked.

### P2SH-P2WSH contract

- scriptSig: unchanged (the one push of `0020<32 bytes>`).
- Witness: as P2WSH contract.

## Worked checks

Figures from the tickets, re-derived from the rules above.

- **P2WPKH, ML-DSA-44** (empty scriptSig, so 41 non-witness bytes): leaf = 3 + 1,312 + 1 = 1,316. Witness = 1 + (3 + 2,420) + (3 + 1,316) + (1 + 33) = 3,777. Template weight = 4 × 41 + 3,777 = 3,941. P2SH-P2WPKH, P2PKH and P2TR key-path inputs come out the same.
- **P2WPKH, 64-byte signature and 32-byte key**: leaf = 1 + 32 + 1 = 34. Witness = 1 + (1 + 64) + (1 + 34) + (1 + 33) = 135. Template weight = 164 + 135 = 299.

- **P2WSH multisig 2-of-3, ML-DSA-44** (Fixture `p2wsh-multisig`, empty scriptSig, so 41 non-witness bytes): `script'` = 1 + 3 × (3 + 1,312) + 1 + 1 = 3,948 bytes, a 3-byte prefix. Witness = 1 (count) + 1 (empty dummy, length 0) + 2 × (3 + 2,420) + (3 + 3,948) = 8,799. Template weight = 4 × 41 + 8,799 = 8,963.
- **P2TR script-path single-key, ML-DSA-44** (Fixture `p2tr-scriptpath`, leaf `20<key>ac`, control block 33 bytes, so k = 0): leaf' = 3 + 1,312 + 1 = 1,316. control block' = 1. Witness = 1 + (3 + 2,420) + (3 + 1,316) + (1 + 1) = 3,745.

## Transaction shape

The synthetic transactions `pqweight table` prices (ticket 03 of the weight-table spec). A **Transaction shape** is only its counts: 1-in/1-out, 1-in/2-out and 2-in/2-out, with every input spent the same way. Unlike the templates above, nothing is read from a real transaction.

### Signers

The six parameter sets of "Sizes", plus three SHRINCS rows. SHRINCS sizes come from the draft BIP `SHRINCS/shrincs-bip` at commit `aba7b302fbd97059a52f06c3feb2acde9d3f56e0` (2026-12-13), `SHRINCS.md`. The flag and `hash_type` bytes come from `pqc-workgroup/CHECKSIGMUX` at commit `ae38afd094107eb123dd9c947f541d47a7c3be413029e9520d0975c62ff2df18` (2026-12-14), `leaf-version-0xc2.mediawiki`:

| Signer | `SIG` | `KEY` (bytes the leaf pushes) |
|---|---|---|
| SHRINCS stateful k=1 | 549 | 49 |
| SHRINCS stateful k=5 | 613 | 49 |
| SHRINCS stateless | 5,778 | 49 |

A stateful signature is leaf height 1 + randomizer 16 + leaf index 1 (for k ≤ 8) + an FXMSS signature of `2 + 512 + 16k`, so 532 + 16k; a stateless one is 5,777. The stateful size holds for an unbalanced tree that can make at least k + 1 signatures: its last signature sits at the same depth as the one before it, so it is 16 bytes shorter (k = 5 is 596 bytes from a key that can make 5 signatures, 612 from one that can make 6). `SIG` is that plus the 1-byte `hash_type` leaf version `0xC2` requires as a signature's last byte. The 48-byte public key is pushed as `flag || pk` (49), the algorithm flag that leaf version reads. For the six parameter sets `KEY` is the plain public key, `PK` (no BIP defines a flag byte for them), and `SIG` has no sighash byte, so SHRINCS rows carry 2 bytes the others don't.

### Byte layout

All sizes in bytes. Compact sizes and pushes follow "Encoding rules".

- **Overhead**: version 4, input count 1, output count 1, locktime 4 (non-witness); segwit marker and flag 2 (witness).
- **Output**: value 8, script length 1, 34-byte scriptPubKey (P2MR `OP_2 <32>`, the same size as P2TR). 43, non-witness.
- **Input**, non-witness: outpoint 36, scriptSig length 1 (empty scriptSig), sequence 4. 41.
- **PQ input witness**, a depth-1 P2MR leaf spend: `[SIG, leaf, control block]`, where leaf = push(`KEY`) + `OP_CHECKSIG` and the control block is 33 (control byte plus one 32-byte sibling hash). Depth 1 because a realistic output has a second, fallback leaf; a single-leaf output is valid and spends 32 WU cheaper. Witness = 1 (item count) + compact(`SIG`) + `SIG` + compact(leaf) + leaf + 1 + 33.
- **Baseline**: the same shape with every input a P2TR key-path spend today, witness `[<64>]` = 1 + 1 + 64 = 66. At 1-in/1-out that is 4 × (10 + 41 + 43) + 2 + 66 = 376 + 2 + 66 = 444 WU: the `p2tr-keypath` Fixture's Oracle 396 WU plus 4 × 12 for a 34-byte output instead of its 22-byte one.

Non-witness weight N = 4 × (10 + 41 × inputs + 43 × outputs). Witness W = 2 + inputs × PQ input witness. `S` = inputs × `SIG`, the signature bytes. `P` = inputs × (compact(`SIG`) + `SIG`), the signature items.

### Pricing regimes

Every regime other than (a) is a hypothetical from public discussion, not a proposal.

| Regime | Weight | Fee at 10 sat/vB | pqdata bytes | Max txs per block |
|---|---|---|---|---|
| (a) Today | N + W | 10 × vsize | 0 | ⌊4,000,000 / weight⌋ |
| (b) 1:6 | N + W − S + ⌈4S / 6⌉ | 10 × vsize | 0 | ⌊4,000,000 / weight⌋ |
| (c) pqdata area | N + W − P | not defined | P | min(⌊4,000,000 / weight⌋, ⌊10,000,000 / P⌋) |

- vsize = ⌈weight / 4⌉ in every regime.
- **(b)** is ajtowns' 1:6 example: each signature byte weighs 4/6 WU instead of 1. The signature's length prefix and the key stay at 1 WU. Rounded up once per transaction, not per input. The 32 WU per-input witness-style commitment of the example is left out (sipa's −8 vB offset).
- **(c)** moves each signature item, its length prefix included, out of the witness into a separate pqdata area that does not count toward 4,000,000 WU. The witness keeps `[leaf, control block]`, so its item count stays 1 byte. The pqdata area holds the items as they left, so pqdata bytes are P: each signature with its length prefix (the area's own encoding isn't specified anywhere; sipa's styled witness keeps the witness encoding, length prefixes included). 10,000,000 bytes per block is ajtowns' sizing. No proposal prices pqdata, so there is no fee. ajtowns' 100 kB per-transaction pqdata cap is never reached (at most 2 × (3 + 17,088) = 34,182).
- **Ratio** = weight ÷ the baseline's weight (today), as hundredths rounded half up: ⌊(100 × weight + ⌊baseline / 2⌋) / baseline⌋.

Every PQ signature exceeds tapscript's 520-byte stack element limit, so every row assumes a leaf version whose limits admit its sizes. Both SLH-DSA signatures (7,856 and 17,088) also exceed the 6,000-byte limit of leaf version `0xC2`.

### Worked check

ML-DSA-44, 1-in/1-out: N = 4 × (10 + 41 + 43) = 376. Leaf = 3 + 1,312 + 1 = 1,316. PQ input witness = 1 + 3 + 2,420 + 3 + 1,316 + 1 + 33 = 3,777, W = 3,779. (a) 4,155 WU, vsize 1,039, fee 10,390, ratio 9.36, 962 per block. (b) 4,155 − 2,420 + ⌈9,680 / 6⌉ = 1,735 + 1,614 = 3,349. (c) 4,155 − 2,423 = 1,732 WU, pqdata 2,423, min(2,309, 4,127) = 2,309 per block.

## Pricing regimes on migrated transactions

How `migrate` and `aggregate` price a real migrated transaction under each Pricing regime (ticket 04 of the weight-table spec). The rules are the ones in "Transaction shape", "Pricing regimes", applied to the bytes the templates above build. Only fully mapped transactions have a migrated total, so only they are priced.

**PQ signatures.** The signature items a template writes, each `SIG` bytes:

- P2WPKH, P2SH-P2WPKH, P2PKH, P2TR key-path: one.
- P2TR script-path single-key and multi-key: one per signature it swaps (each 64 or 65-byte stack item). Empty slots count 0, so a single-key leaf spent with an empty signature has none.
- P2WSH, P2SH-P2WSH and P2SH multisig: m, every signature counts.
- P2WSH and P2SH-P2WSH contract: one per signature it swaps (each strict-DER stack item).
- Pay-to-anchor, coinbase: none.

`S` = the transaction's signature count × `SIG`. `P` = the witness bytes those items take: compact(`SIG`) + `SIG` each.

- **(a)** weight = the migrated weight.
- **(b)** weight = migrated weight − S + ⌈4S / 6⌉, rounded once per transaction.
- **(c)** every signature item leaves its input's witness, which keeps its other items. Weight = migrated weight − P − whatever each input's item count loses by being re-encoded with fewer items (a compact size: nothing unless the count crosses 252, which no template here does in practice). pqdata bytes = P. No fee.
- vsize = ⌈weight / 4⌉ in every regime.

`aggregate` sums each regime over the fully mapped transactions, as it sums the migrated total: vsize and fee per transaction, each rounded up on its own. Blocks needed = max(Σ weight / 4,000,000, Σ pqdata bytes / 10,000,000).

Worked check, the `p2wsh-multisig` Fixture (2-of-3) at ML-DSA-44: migrated 9,129 WU, S = 4,840. (b) 9,129 − 4,840 + ⌈19,360 / 6⌉ = 4,289 + 3,227 = 7,516. (c) 9,129 − 2 × 2,423 = 4,283 WU (the item count goes 4 → 2, still 1 byte), pqdata 2 × 2,423 = 4,846.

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
