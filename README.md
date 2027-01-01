# pqweight

Computes Bitcoin transaction weight from raw transactions, checked against Bitcoin Core, and models how block space and fees would change with new signature types: the ones the two current draft soft forks, Waystone and Hashstone, would add (P-521, SHRINCS, the two combined, and secp256k1 in a P2MR leaf), and the post-quantum schemes in neither (ML-DSA, Falcon-512 and SLH-DSA). P-521 and secp256k1 are not post-quantum, and every output marks them.

Bitcoin has no post-quantum opcode today, so every migrated number comes from a **Migration template**: a stated guess at what the migrated version of a spend would put in its witness. Each result prints the assumptions it rests on. Spends no template covers are reported as **Unmapped** instead of being guessed at. See [CONTEXT.md](CONTEXT.md) for the vocabulary and [docs/adr/](docs/adr/) for the design decisions.

## Install

Needs Rust 1.98.1 (pinned in `rust-toolchain.toml`, so `rustup` picks it up automatically).

```sh
cargo install --path crates/pqweight-cli
```

Or run it without installing: `cargo run -p pqweight-cli -- <command> ...`

## Usage

Give it a txid:

```sh
pqweight <txid>
```

It fetches the transaction and shows how its weight, vsize and fee would change with each new signature type, priced at the fee rate it paid (an example is under [What a transaction would weigh with new signature types](#what-a-transaction-would-weigh-with-new-signature-types)). Fetching reveals the txid to the API server; see [By txid](#by-txid) to use your own. Raw hex works too: `pqweight <hex>`, or `pqweight - < tx.hex` to read it from stdin (`Get-Content tx.hex | pqweight -` in PowerShell). `pqweight` alone, `--help` or `-h` prints the help.

There are also six commands. `weight` and `migrate` take one transaction as a txid or raw hex (see [By txid](#by-txid)); `aggregate` and `migrate --json-lines` take raw transactions as hex only, either as an argument or on stdin (`aggregate --blocks` takes raw blocks instead); `split-blocks` takes raw blocks; `move-cost` reads a UTXO snapshot file; `table` takes no input.

```
pqweight [--scheme <scheme> | --sig-bytes <N> --pk-bytes <M>] [--fee-rate <rate>] [--api <url>] [<txid-or-hex>]
pqweight weight [--json] [--api <url>] [<txid-or-hex>]
pqweight migrate (--scheme <scheme> | --sig-bytes <N> --pk-bytes <M>) [--fee-rate <rate>] [--json] [--api <url>] [<txid-or-hex>]
pqweight migrate (--scheme <scheme> | --sig-bytes <N> --pk-bytes <M>) [--fee-rate <rate>] --json-lines [<path>]
pqweight aggregate (--scheme <scheme> | --sig-bytes <N> --pk-bytes <M>) [--fee-rate <rate>] [--json] [--blocks] [<path>]
pqweight move-cost [--json] <snapshot>
pqweight split-blocks [<path>]
pqweight table [--markdown | --json]
```

`<scheme>` is one of:

| `<scheme>` | Signature | Key as pushed | Post-quantum | Source |
|---|---:|---:|---|---|
| `secp256k1` | 64 | 32 | no | Hashstone draft, BIP 340 |
| `p521` | 132 | 66 | no | Hashstone draft |
| `shrincs-k1`, `shrincs-k5` | 548, 612 | 48 | yes | draft BIP 363 |
| `shrincs-stateless` | 5,777 | 48 | yes | draft BIP 363 |
| `p521-shrincs-k1` | 679 | 115 | yes | Waystone proposal text only |
| `p521-shrincs-stateless` | 5,908 | 115 | yes | Waystone proposal text only |
| `ml-dsa-44`, `ml-dsa-65`, `ml-dsa-87` | 2,420, 3,309, 4,627 | 1,312, 1,952, 2,592 | yes | FIPS 204 |
| `falcon-512` | 666 (padded) | 897 | yes | Falcon round-3 spec |
| `slh-dsa-128s`, `slh-dsa-128f` | 7,856, 17,088 | 32 | yes | FIPS 205 |

`k1` and `k5` are a stateful SHRINCS key's 1st and 5th signature, which grows with each one. No size includes a `hash_type` byte, which both proposals make optional. The exact drafts and commits are in [docs/migration-templates.md](docs/migration-templates.md), "Sizes", and in each run's assumptions. The comparison on `pqweight <txid-or-hex>` lists the proposals' key types (all but `shrincs-k5`), then the six parameter sets under "not in a current proposal". `<rate>` is in sat/vB and can be a decimal like `1.5`. `--sig-bytes <N> --pk-bytes <M>` stand in for `--scheme` with your own sizes; see [Your own signature sizes](#your-own-signature-sizes).

### Weight of a transaction

The one-transaction examples below use the `p2wpkh` Fixture (`crates/pqweight/tests/fixtures/p2wpkh.hex`) unless they say otherwise.

```sh
$ pqweight weight 02000000000101...
weight: 437
vsize: 110
stripped size: 82
total size: 191
```

`--json` gives one line you can pipe into `jq`:

```sh
$ pqweight weight --json 02000000000101...
{"weight":437,"vsize":110,"stripped_size":82,"total_size":191}
```

Getting the hex from a node:

```sh
bitcoin-cli getrawtransaction <txid> | pqweight weight
```

### By txid

A 64-hex-digit argument is a txid. pqweight fetches the raw transaction and its fee from the mempool.space REST API (`GET {api}/tx/{txid}/hex` and `GET {api}/tx/{txid}`), which reveals the txid to that server. `--api <base-url>` picks another one (a self-hosted mempool, testnet or signet), then the `PQWEIGHT_API` environment variable, then `https://mempool.space/api`.

The txid is recomputed from the fetched bytes, and a mismatch is an error. The txid doesn't cover the witness, and the fee comes from the explorer's view of the spent outputs, so neither is verified (a fee over 21 million BTC is rejected as impossible): the output ends with `fetched from <api>; txid checked, witness not verified` (on stderr with `--json`). The explorer's reported weight must equal the weight of the bytes it served; that only catches an inconsistent explorer, not a dishonest one.

Without `--fee-rate`, `pqweight <txid>` prices every row at the rate the transaction paid: today's row is the fee it actually paid, and every other row scales it by vsize.

### What a transaction would weigh with new signature types

```sh
$ pqweight --fee-rate 10 02000000000101...
weight by new signature type, under today's rules

                              weight (WU)  vsize (vB)  x today  fee (sat, 10 sat/vB)
today                                 437         110     1.0x                 1,100
secp256k1 (not post-quantum)          465         117     1.1x                 1,170
p521 (not post-quantum)               567         142     1.3x                 1,420
shrincs-k1                            967         242     2.2x                 2,420
shrincs-stateless                   6,196       1,549    14.2x                15,490
p521-shrincs-k1                     1,166         292     2.7x                 2,920
p521-shrincs-stateless              6,395       1,599    14.6x                15,990
not in a current proposal
ml-dsa-44                           4,107       1,027     9.4x                10,270
ml-dsa-65                           5,636       1,409    12.9x                14,090
ml-dsa-87                           7,594       1,899    17.4x                18,990
falcon-512                          1,938         485     4.4x                 4,850
slh-dsa-128s                        8,259       2,065    18.9x                20,650
slh-dsa-128f                       17,491       4,373    40.0x                43,730

hypothetical pricing (1:6 discount, pqdata area): pqweight table
```

If an input has no Migration template, there's no total: you get which inputs are unmapped and why, then the added weight of the mapped inputs per signature type, with no fee. `--scheme <scheme>` prints `migrate --scheme <scheme>`'s output instead. For JSON, use `migrate --json`.

For one signature type, per input:

```sh
$ pqweight migrate --scheme ml-dsa-44 --fee-rate 10 02000000000101...
ml-dsa-44: 9.4x the weight, 9.3x the fee

                      today  migrated
weight (WU)             437     4,107
vsize (vB)              110     1,027
fee (sat, 10 sat/vB)  1,100    10,270

inputs
  #0  P2WPKH  271 -> 3,941 WU  key: Hashed until spend

fits the 400,000 WU relay limit: yes

assumptions
  - the 520-byte stack element limit (witness items and pushes inside a script) and sigop accounting are changed by a soft fork
  - outputs are unchanged by migration
  - ML-DSA sizes are from FIPS 204 Table 2
  - P2WPKH, P2SH-P2WPKH, P2PKH and P2TR key-path spends migrate to a P2MR leaf spend (BIP 360): empty scriptSig, witness of the signature, a leaf that pushes the key before OP_CHECKSIG, and a 33-byte control block; the leaf is at depth one because a realistic output has a second, fallback leaf
```

Each input is either mapped to a template (its Input weight today -> migrated, and its Key exposure) or unmapped with the reason. A transaction only gets a migrated total when every input is mapped:

```sh
$ pqweight migrate --scheme slh-dsa-128s <a P2PK spend>
slh-dsa-128s: no migrated total, 1 of 1 inputs unmapped

             today  migrated
weight (WU)  1,100         -
vsize (vB)     275         -

inputs
  #0  unmapped: P2PK  452 WU  key: Exposed in output
...
```

When an Unmapped reason has a known explanation (so far only P2PK, which neither Coverage sample contains), `migrate` and `aggregate` include a `notes` section saying why.

`--json` returns the same thing as one object, plus each input's Input weight today (`baseline_weight`) and the transaction's weight today (`baseline`), with a `fee` field when `--fee-rate` is given (its `difference` is migrated minus today, negative when migrating is cheaper). `post_quantum` says whether the signature type is (`null` for your own sizes, since the tool can't know):

```sh
$ pqweight migrate --scheme falcon-512 --json <a P2TR key-path spend>
{"scheme":"falcon-512","post_quantum":true,"signature_sizes":{"signature":666,"public_key":897},"inputs":[{"status":"mapped","spend_type":"P2TR key-path","baseline_weight":230,"template_weight":1772,"key_exposure":"Exposed in output"}],"baseline":{"weight":396,"vsize":99,"stripped_size":82,"total_size":150},"migrated":{"weight":1938,"vsize":485,"stripped_size":82,"total_size":1692},"exceeds_relay_limit":false,"assumptions":[...]}
```

`--json-lines` does the same for a file (or stdin) of one hex per line, printing one object per transaction with its line number first (`{"line":1,"scheme":...}`). A line that doesn't parse prints `{"line":N,"error":"..."}` and the rest still run. This is the per-transaction view behind `aggregate`'s totals, so "which transaction produced this?" is a `jq` filter away:

```sh
pqweight migrate --scheme ml-dsa-44 --json-lines sample.txt | jq -c 'select(.migrated.weight > 100000) | .line'
```

### Your own signature sizes

For a scheme pqweight doesn't ship, give its sizes instead of `--scheme`: `--sig-bytes <N>` is the signature, `--pk-bytes <M>` the public key as pushed on-chain, wherever the template puts it (a push in a leaf, or a stack item a contract checks). If the scheme prefixes the key with a flag byte, count it, and if its signature encoding has a sighash byte, count that too. Both flags or neither, never with `--scheme`. Each is a whole number of bytes from 1 to 4,000,000, and one size is used for every signature in the run.

`migrate` and `aggregate` print their usual output labelled `custom (N B sig, M B pk)`, with `"scheme":"custom"` in JSON. On `pqweight <txid-or-hex>` the pair adds a last row, under "user-supplied", to the comparison (or to the added weight list). The output states the sizes are user-supplied, and the pricing regimes treat them as post-quantum. For example, SHRINCS stateful with k=1, which `--scheme shrincs-k1` also gives with its sizes cited:

```sh
$ pqweight --sig-bytes 548 --pk-bytes 48 --fee-rate 10 02000000000101...
weight by new signature type, under today's rules

                              weight (WU)  vsize (vB)  x today  fee (sat, 10 sat/vB)
today                                 437         110     1.0x                 1,100
...
user-supplied
custom (548 B sig, 48 B pk)           967         242     2.2x                 2,420

assumptions
  - signature size 548 bytes and public key size 48 bytes are user-supplied, not taken from any spec

hypothetical pricing (1:6 discount, pqdata area): pqweight table
```

### Totals over many transactions (whole blocks)

`aggregate` reads one transaction hex per line (blank lines skipped) from a file or stdin. Lines that don't parse are listed as errors and the rest still count.

The easiest way to get real input is to pull whole mainnet blocks from mempool.space. `fetch-blocks.py` writes one raw block per line (what `bitcoin-cli getblock <hash> 0` prints), and `--blocks` reads that:

```sh
python scripts/fetch-blocks.py <block hash> [<block hash>...] > blocks.txt
pqweight aggregate --scheme ml-dsa-44 --fee-rate 5 --blocks blocks.txt
```

With `--blocks`, each block is verified before it counts: it must parse with no bytes left over, its transactions must hash to the header's merkle root (a mutated tree, CVE-2012-2459, is rejected), and if any transaction has witness data the coinbase's BIP 141 witness commitment must match. A block that fails is listed as an error and dropped whole. Proof of work isn't checked. Instead, each block's row shows the hash computed from its own header, so you can compare it with the hash you asked for. The totals are the same as for the block's transactions one per line. The extra rows give each block's Block weight today and after migration, and that as a multiple of the 4,000,000 WU limit. Over the limit means those transactions wouldn't fit in one block, not that the block is invalid. A block with a partially mapped transaction shows `-` and the count, since it has no migrated weight.

`pqweight split-blocks blocks.txt > sample.txt` verifies the same way and prints one transaction hex per line, for tools that take transactions (`aggregate` without `--blocks`, `migrate --json-lines` and the Python scripts). Each block's hash goes to stderr, and a block that fails stops the command.

Output (from a file with the `p2wpkh`, `p2tr-keypath`, `p2wsh-multisig` and `p2tr-scriptpath` Fixtures, at `--scheme ml-dsa-44 --fee-rate 5`):

```
scheme: ml-dsa-44
transactions parsed: 4
fully mapped: 4
partially mapped: 0
unmapped inputs: 0
parse errors: 0
baseline weight: 1880
baseline vsize: 472
migrated weight: 21454
migrated vsize: 5365
baseline fee: 2360 sat
migrated fee: 26825 sat
partially mapped baseline weight: 0 (0.0% of baseline)
by pricing regime (fully mapped transactions only)
  regime                       WU  vsize  fee sat  pqdata bytes  blocks
  (a) today                21,454  5,365   26,825             0     0.0
  (b) 1:6 signature bytes  17,423  4,358   21,790             0     0.0
  (c) pqdata area           9,339  2,335        -        12,115     0.0
(b) weighs each PQ signature byte at 4/6 WU (ajtowns' 1:6 example); (c) moves PQ signatures to a separate 10,000,000-byte pqdata area outside the 4,000,000 WU limit (ajtowns' sizing), which no proposal prices. Neither is a proposal, and both leave signatures that are not post-quantum at full weight. blocks = max(WU / 4,000,000, pqdata bytes / 10,000,000)
by spend type (WU columns are Input weight; added = migrated - today)
  spend type                   inputs  % inputs  today WU  % today  migrated WU  added WU  % added
mapped
  P2WSH multisig 2-of-3             1     25.0%       416    34.2%        8,999     8,583    43.8%
  P2TR key-path                     1     25.0%       230    18.9%        3,941     3,711    19.0%
  P2WPKH                            1     25.0%       271    22.3%        3,941     3,670    18.7%
  P2TR script-path single-key       1     25.0%       299    24.6%        3,909     3,610    18.4%
unmapped
  (none)
by key exposure (mapped = inputs with a template; WU columns before "unmapped" are theirs)
  key exposure        mapped  today WU  migrated WU  added WU  % added  unmapped  unmapped WU
  Exposed in output        2       529        7,850     7,321    37.4%         0            0
  Hashed until spend       2       687       12,940    12,253    62.6%         0            0
  No key                   0         0            0         0     0.0%         0            0
  Undetermined             0         0            0         0     0.0%         0            0
assumptions
  - ML-DSA sizes are from FIPS 204 Table 2
  - how each spend type migrates is assumed too, such as pricing a contract as one leaf, which usually overstates one whose branches would be split into separate leaves: `pqweight migrate` states those assumptions for a transaction, and docs/migration-templates.md has every layout
```

How to read it:

- **Migrated totals only include fully mapped transactions.** A transaction with any unmapped input still counts toward the baseline but never the migrated total, and `partially mapped baseline weight` tells you how much of the baseline that left out.
- **Pricing regimes** price the same fully mapped transactions under the three regimes `table` uses (below), counting every PQ signature a template writes, multisig included. secp256k1 and P-521 signatures are not post-quantum, so they weigh the same under all three. Each transaction gets its own vsize and fee, as in the totals. `blocks` is how many blocks they would fill: under (c), whichever of the weight limit and the pqdata area runs out first. The rules are in [docs/migration-templates.md](docs/migration-templates.md), "Pricing regimes on migrated transactions".
- **Breakdown** splits inputs by spend type (and by Unmapped reason), so you can see which spend types drive the growth. WU columns are Input weight. Mapped rows are sorted by `added WU`, the block space migrating that spend type would add; `% added` is its share of the total Added weight, the same total as the key exposure table's. It is `-` for a whole table when any of its rows has negative Added weight (small keys such as `secp256k1` can make a spend type smaller than today) or none adds any, since shares of a net total mean nothing. Unmapped rows have no Added weight and are sorted by baseline Input weight.
- **Key exposure** splits the same inputs by where their public key sat before the spend. `Exposed in output` (P2TR, P2PK) is open to a long-exposure quantum attack; `Hashed until spend` (P2WPKH, P2PKH, ...) only once the key is revealed. `added WU` is the block space migrating just that group would add. `% added` follows the same `-` rule, judged on this table's own rows.

`--json` prints the same report as one object (`scheme`, `post_quantum`, `signature_sizes`, `fee_rate`, `counts`, `baseline`, `migrated`, `partially_mapped`, `fee`, `regimes`, `breakdown`, `key_exposure`, `assumptions`, `errors`), where `assumptions` says where the sizes come from and where the template assumptions are, using `migrate --json`'s names for spend types, thresholds and Unmapped reasons. `migrated` and `regimes` are `null` when no transaction is fully mapped, `fee` is left out without `--fee-rate`, and each regime's `fee` is `null` without it (and always under (c)). `blocks_needed` is exact, not rounded. `migrate --json` gives the same per-transaction `regimes` (weight, vsize, pqdata bytes):

```sh
pqweight aggregate --scheme ml-dsa-44 --json sample.txt | jq '.breakdown[] | select(.status == "mapped") | [.spend_type, .added_weight]'
```

[docs/coverage/2026-09-sample.md](docs/coverage/2026-09-sample.md) is a worked example over three mainnet blocks, with the block hashes to reproduce it. [docs/coverage/2026-12-key-types.md](docs/coverage/2026-12-key-types.md) runs it and a ten-block sample under each key type of the current proposals.

### Move cost of Exposed coins (a UTXO snapshot)

`move-cost` reads a Bitcoin Core UTXO snapshot (the file `dumptxoutset` writes and `loadtxoutset` reads; see ADR 0003) one coin at a time, finds every **Exposed coin** (P2PK, bare multisig, P2TR: the key sits in the output itself) and reports how much weight it would take to move them into PQ outputs with today's signatures. Each row gives a floor (perfect consolidation) and a ceiling (one coin per transaction), in WU and in full blocks, once for all coins and once for coins of at least 546 sats. In `--json`, every `value` is in satoshis. The layouts are in [docs/migration-templates.md](docs/migration-templates.md), "Move layouts".

```sh
pqweight move-cost crates/pqweight/tests/fixtures/snapshot/regtest-utxo.dat
pqweight move-cost --json <snapshot> | jq '.total.above_dust'
```

[docs/move-cost/935k-snapshot.md](docs/move-cost/935k-snapshot.md) runs it on the mainnet snapshot at height 935,000: moving every Exposed coin takes 3,444 to 6,507 full blocks, with the steps to download, verify and reproduce it.

### Weight and fee per signature type and pricing regime

`table` prints, in aligned columns, what one typical transaction (1-in/1-out, 1-in/2-out, 2-in/2-out) weighs and costs when every input spends a depth-1 P2MR leaf with each `--scheme`. Each row is priced under three **Pricing regimes**: (a) today's segwit weight, (b) PQ signature bytes at 4/6 WU (a hypothetical example, not a proposal) and (c) PQ signatures in a separate 10 MB pqdata area outside the weight limit. (b) and (c) leave secp256k1 and P-521 signatures as they are. Columns: weight, vsize, fee at 10 sat/vB, ratio to the same shape spent by P2TR key-path today, and max transactions per block. Footnotes state every assumption. `--markdown` prints the same tables as markdown, ready to paste into a post or issue; `--json` gives the same numbers. The byte layouts are in [docs/migration-templates.md](docs/migration-templates.md), "Transaction shape".

```
pqweight table
pqweight table --markdown > table.md
pqweight table --json | jq '.rows[0]'
```

## What's covered

Mapped spend types: P2WPKH, P2SH-P2WPKH, P2PKH, P2TR key-path, P2TR script-path single-key and multi-key leaves (including `multi_a`), P2WSH / P2SH-P2WSH / P2SH multisig (any m-of-n), P2WSH / P2SH-P2WSH contract scripts (hashlocks, timelocks, Lightning), pay-to-anchor, and coinbase.

Unmapped (reported, not guessed at): P2PK, bare multisig, other P2TR script-path leaves (such as a key not pushed right before its signature check), P2TR key-path with an annex, other legacy and P2SH scripts, and anything unrecognized.

## Using the library

The CLI is a thin wrapper over the `pqweight` crate:

```rust
use pqweight::{ParameterSet, migrate, transaction_weight};

let bytes: Vec<u8> = /* raw transaction bytes */;

let baseline = transaction_weight(&bytes)?;
let migration = migrate(&bytes, ParameterSet::MlDsa44.sizes(), &ParameterSet::MlDsa44.assumptions())?;

println!("baseline vsize: {}", baseline.vsize);
if let Some(total) = migration.migrated {
    println!("migrated vsize: {}", total.vsize);
}
```

`ProposalSigner` has the same two methods for the proposals' key types. `aggregate(lines, sizes, fee_rate)` does the batch version (`aggregate_blocks` for one raw block per line, `parse_block(bytes)` for one verified block), and `FeeRate::parse("1.5")` / `fee(vsize, rate)` handle fees without float rounding.

## Development

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

CI runs the same three on every push and PR, then the **Second calculation**:

```sh
cargo build -p pqweight-cli
python scripts/second-calculation.py target/debug/pqweight --fixtures crates/pqweight/tests/fixtures
```

It rebuilds every mapped input's migrated bytes from [docs/migration-templates.md](docs/migration-templates.md) alone (not from the Rust) and checks pqweight's migrated weights on every Fixture with every named signer. Agreement means the code matches the stated templates, not that the templates are right. Stdlib-only Python 3.

Weight tests run against **fixtures** in `crates/pqweight/tests/fixtures/`: signed transactions (mostly built on a throwaway regtest node, a few taken from mainnet) with the `weight` and `vsize` Bitcoin Core reported for them, and the scriptPubKey of every output they spend (Core's for regtest Fixtures, the explorer's for mainnet ones), which the **Prevout check** tests each input's classification against. Fixtures are committed, so CI never needs a node. To re-record them you need a local Bitcoin Core; see `scripts/record-fixtures.ps1`. The snapshot Fixture (`tests/fixtures/snapshot/`, a regtest UTXO snapshot with `gettxout` for every coin) is recorded by `scripts/record-snapshot-fixture.ps1`.

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at your option.
