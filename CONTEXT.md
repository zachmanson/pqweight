# pqweight

Computes Bitcoin transaction weight from raw transactions, validated against Bitcoin Core, and models how block space and fees change if signatures move to new signature types, post-quantum or not.

## Language

**Weight**:
The consensus size measure of a transaction: 3 × stripped size + total size, in weight units.
_Avoid_: Size, byte size

**Virtual size (vsize)**:
Weight divided by 4, rounded up. The unit fee rates are quoted against.
_Avoid_: vbytes (as a synonym for weight)

**Witness discount**:
The rule that witness bytes count 1 weight unit each while non-witness bytes count 4.

**Block weight**:
The Weight of a whole block: its 80-byte header and transaction count at 4 weight units per byte, plus every transaction's Weight. A migrated Block weight exists only when every transaction in the block is Fully mapped.
_Avoid_: Block size

**Oracle**:
Bitcoin Core's reported `weight` and `vsize` for a transaction, the independent source of truth expected values are checked against.
_Avoid_: Reference implementation, ground truth

**Fixture**:
A raw transaction committed to the repo together with its Oracle values and the script that recorded them. The snapshot Fixture is the same idea for a whole UTXO snapshot: a regtest `dumptxoutset` file plus Core's view of every coin in it. A block Fixture is a whole raw block plus Core's `getblock` values. The one mainnet block Fixture, block 170, has no Core recording: its Oracle values are its well-known hash and merkle root, and its weight is checked against `rust-bitcoin` only. Every transaction and block Fixture also records the scriptPubKey of every output it spends, for the Prevout check: from Core for regtest Fixtures, from the explorer for mainnet ones, which the check's commitments then verify.
_Avoid_: Test data, sample

**Second calculation**:
An independent reimplementation of the Migration templates that builds the migrated bytes and measures them, compared against pqweight's migrated weights. It takes each input's Baseline spend type from pqweight rather than classifying again; the Prevout check is what covers that classification. Agreement shows the arithmetic matches the stated templates, not that the templates are right, so it is never an Oracle.
_Avoid_: Oracle, cross-validation

**Prevout check**:
A check of each input's Baseline spend type or Unmapped reason against the output it spends: the output's type must be one that spend type allows, and whatever the spend reveals (key, script, leaf) must hash to that output's commitment. It checks the explorer's prevout bytes rather than trusting them, but it cannot confirm a P2TR key-path spend beyond the output's type. Like the Second calculation, it is never an Oracle.
_Avoid_: Classification oracle, prevout validation

**Coverage sample**:
A set of mainnet blocks, identified by the hashes computed from their bytes, run through `aggregate` to measure how much real traffic the Migration templates cover. Unlike a Fixture it has no Oracle values, and its raw transactions aren't committed.
_Avoid_: Test set, dataset

**Migration template**:
A hypothetical spend layout for one baseline spend type under a new signature type, stating exactly what its witness would contain. Bitcoin has no opcode for these signatures today, so templates are the model's stated assumptions.
_Avoid_: Scenario, PQ transaction type

**Unmapped**:
The result for a real spend that no Migration template covers. Reported explicitly so unmodeled transactions never silently skew totals.

**Unmapped reason**:
The spend shape observed on an Unmapped input, such as P2TR script-path or non-multisig P2WSH, recognized from the spending side only. It names what was seen, never what a Migration template would cost.
_Avoid_: Unmapped type, failure reason

**Coinbase input**:
The single input of a block's first transaction, which spends no previous output and carries no signature. It has nothing to migrate, so it is mapped with its weight unchanged, never Unmapped.

**Long-exposure attack**:
Breaking a public key that is already visible on-chain before the coins are spent, such as a taproot output key, with unlimited time.

**Short-exposure attack**:
Breaking a public key revealed at spend time and forging a competing spend before the original confirms.

**Key exposure**:
Where an input's public key sat before this spend, as seen from the spending side: Exposed in output (the key is in the output itself, such as P2TR or P2PK, so open to a Long-exposure attack), Hashed until spend (only a hash was on-chain, so open to a Short-exposure attack unless the key was revealed earlier through address reuse, which the spending side can't show), No key (nothing to attack), or Undetermined. It names what was seen, never what an attacker could actually do.
_Avoid_: Long-exposed, short-exposed, vulnerable

**Exposed coin**:
An unspent output whose public key sits in the output itself: P2PK, bare multisig or P2TR. It is the unspent-side counterpart of Key exposure's Exposed in output. Coins whose key was revealed earlier through address reuse are not Exposed coins, because the unspent output alone can't show it.
_Avoid_: Vulnerable coin, at-risk UTXO

**Move cost**:
The weight of the transactions that would move a set of unspent coins to PQ outputs, spending them with today's signatures before any soft fork disables them. Reported as a floor (perfect consolidation: only the spends' own weight) and a ceiling (one coin per transaction). Unlike Added weight, it is about coins that haven't been spent, not spends that happened.
_Avoid_: Rescue cost, migration cost

**Pricing regime**:
A rule for how a migrated transaction's bytes count toward block limits and fees: today's segwit Weight, PQ signature bytes weighed at a fraction of a base byte, or PQ signatures moved to a separate area with its own capacity. The other two reprice only signatures with a post-quantum part, so secp256k1 and P-521 weigh the same under all three. Every regime other than today's is a hypothetical taken from public discussion, not a proposal.
_Avoid_: Discount scheme, weighting model

**Transaction shape**:
A synthetic transaction described only by its counts, such as 1-in/2-out, with every input spent the same way. Used to compare Signers and Pricing regimes on one typical payment, where a Coverage sample measures real traffic.
_Avoid_: Template, tx type

**Signature scheme**:
A signing algorithm family, such as ML-DSA, SLH-DSA, Falcon, SHRINCS or P-521 Schnorr. Not every one is post-quantum: Shor's algorithm breaks P-521 and secp256k1.
_Avoid_: Algorithm, cipher

**Parameter set**:
A specific configuration of a Signature scheme with fixed signature and public key sizes, such as ML-DSA-44.
_Avoid_: Variant, level

**Signature sizes**:
The two numbers a Migration template needs from a signer: signature bytes and public key bytes, each as it sits on-chain. Signature bytes include any sighash byte the signature's encoding carries, and public key bytes include any key-type byte the leaf reads before the key. They come with whether the signature is post-quantum. A Signer has cited ones; user-supplied ones come from no spec and are stated as such wherever they are used, with post-quantum left unknown. One fixed signature size per run, so a variable-length scheme is modelled at whatever size is given.
_Avoid_: Custom parameter set, custom scheme

**Signer**:
What a `--scheme` run, or one row of the weight table, signs with: a Parameter set, or a key type from a current proposal (secp256k1, P-521, SHRINCS, or P-521 + SHRINCS in one key). SHRINCS is at a stated signature count k (its k-th signature, stateful) or stateless. A Signer fixes the signature size, the key bytes the leaf pushes, and whether it is post-quantum: secp256k1 and P-521 are not, and every human output says so. A stateful SHRINCS signature grows with k, so a proposal's Signer is never a Parameter set.
_Avoid_: Parameter set (for a proposal's key types), scheme, PQ signer (for all of them)

**Baseline spend type**:
The kind of spend a real input performs today, such as P2WPKH, P2TR key-path, P2TR script-path single-key, P2TR script-path multi-key or P2WSH contract. Each Migration template covers exactly one.
_Avoid_: Script type, address type

**Wallet spend**:
An input whose Baseline spend type is P2WPKH, P2SH-P2WPKH, P2PKH or P2TR key-path: one signature by one key, with no script of its own. The four have identical Migration templates, a depth-one leaf spend of a P2MR output (BIP 360). P2WSH, P2SH-P2WSH and P2SH multisig inputs and Contract script inputs also migrate to a depth-one P2MR leaf, but with a script of their own, so they are not Wallet spends, and neither are script-path inputs, whoever makes them.
_Avoid_: Single-sig, key spend

**Single-key leaf**:
A tapscript leaf (version `0xc0`) whose only signature check is one 32-byte key pushed right before `OP_CHECKSIG`, `OP_CHECKSIGVERIFY` or `OP_CHECKSIGADD`, spent with at most one 64 or 65-byte stack item (none when the check is given an empty signature). Every other op and data push, such as an inscription envelope, is carried unchanged by its Migration template.
_Avoid_: inscription leaf, pk leaf

**Multi-key leaf**:
A tapscript leaf (version `0xc0`) with two or more signature checks (`OP_CHECKSIG`, `OP_CHECKSIGVERIFY`, `OP_CHECKSIGADD`), each right after a 32-byte key push, such as `multi_a` or a `CHECKSIGVERIFY` chain. Every 64 or 65-byte stack item is a signature, empty items are non-signers, and every other byte is carried unchanged by its Migration template. It has no Multisig threshold.
_Avoid_: tapscript multisig, multi_a (for the whole class)

**Contract script**:
A P2WSH or P2SH-P2WSH witnessScript other than standard multisig, such as a hashlock, timelock or Lightning script. Its Migration template moves the whole script into one depth-one leaf of a P2MR output, swaps every key and signature for a new one, whether in the script or on the stack, and carries every other byte unchanged.
_Avoid_: HTLC, custom script

**Multisig threshold**:
The m-of-n shape of a multisig spend: n public keys in its script, m signatures in its witness. It is part of the Baseline spend type, so a 2-of-3 and a 3-of-5 P2WSH multisig spend migrate to different Migration templates.
_Avoid_: Quorum, k-of-n, "multisig" alone as a spend type name

**Input result**:
The outcome for one input of a transaction: either its Migration template weight, or Unmapped. A transaction has a migrated total only when every input is mapped.

**Input weight**:
The weight of one input's own bytes: outpoint, scriptSig and sequence at 4 weight units each, plus its witness at 1 each. Transaction overhead and outputs belong to no input, so a transaction's Input weights do not sum to its Weight.

**Added weight**:
An input's Input weight after migration minus its Input weight today. Summed over any set of inputs, it is the block space migrating just those inputs would add, since outputs and transaction overhead don't change (except the 2-byte segwit marker and flag a legacy-only transaction gains). Unmapped inputs have none.

**Fully mapped**:
A transaction whose Input result is Mapped for every input. Only fully mapped transactions contribute to a migrated total, individually or summed across a batch.

**Partially mapped**:
A transaction with at least one Unmapped input, including one where every input is Unmapped. Its baseline weight still counts; it never contributes to a migrated total.

**Fetched transaction**:
A raw transaction retrieved by txid from a block explorer rather than supplied as hex. Its non-witness bytes are checked by recomputing the txid; its witness is not covered by the txid, so the witness, and any Weight that depends on it, is taken on trust from the explorer.
_Avoid_: Verified transaction, downloaded tx

**Paid fee rate**:
The fee a Fetched transaction actually paid divided by its vsize, as reported by the block explorer. The fee comes from the explorer's values for the spent outputs, which the txid check does not cover, so it is never verified. The only check is a bound: a fee over 21 million BTC is rejected as impossible.
_Avoid_: Fee rate (alone, when this one is meant), actual fee
