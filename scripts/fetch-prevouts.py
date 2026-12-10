"""Fetches the scriptPubKey of every output each transaction in a block spends, from
mempool.space, and writes one JSON line per block.

The Prevout check reads this file next to the blocks file `fetch-blocks.py` writes:

    {"hash": "<block hash>", "transactions": [{"txid": "<txid>", "prevouts": ["<hex>", ...]}, ...]}

`prevouts` is in input order, `null` for a coinbase input. Uses `GET /block/:hash/txs/:start`,
25 transactions per page. The explorer's `scriptpubkey_type` label is never stored: the
check reads the type from the bytes.

This script only downloads. The check verifies every txid against the block's own bytes,
and a wrong prevout fails its commitment for every type but the type-only ones. Not tested
and not run in CI. Keep the output outside the repo: it is large and the block hashes
alone reproduce it.

Usage:
    python scripts/fetch-blocks.py <block hash>... > blocks.txt
    python scripts/fetch-prevouts.py <block hash>... > prevouts.jsonl
    cargo run --release --example prevout-check -- blocks.txt prevouts.jsonl
"""

import json
import sys
import time
import urllib.error
import urllib.request

API = "https://mempool.space/api"
PAGE_SIZE = 25
# Pause between requests, and how long to back off when the explorer rate-limits.
PAUSE_SECONDS = 0.25
RETRY_SECONDS = [5, 15, 60, 120]


def get_json(path: str):
    for retry in [*RETRY_SECONDS, None]:
        try:
            with urllib.request.urlopen(f"{API}{path}", timeout=60) as response:
                time.sleep(PAUSE_SECONDS)
                return json.load(response)
        except urllib.error.HTTPError as error:
            if error.code != 429 or retry is None:
                raise
            print(f"{path}: rate-limited, retrying in {retry}s", file=sys.stderr)
            time.sleep(retry)


def fetch_block(block_hash: str) -> dict:
    tx_count = get_json(f"/block/{block_hash}")["tx_count"]
    transactions = []
    for start in range(0, tx_count, PAGE_SIZE):
        for tx in get_json(f"/block/{block_hash}/txs/{start}"):
            transactions.append(
                {
                    "txid": tx["txid"],
                    "prevouts": [
                        None if vin["is_coinbase"] else vin["prevout"]["scriptpubkey"]
                        for vin in tx["vin"]
                    ],
                }
            )
        print(f"{block_hash}: {len(transactions)}/{tx_count}", file=sys.stderr)
    if len(transactions) != tx_count:
        raise RuntimeError(f"{block_hash}: got {len(transactions)} of {tx_count} transactions")
    return {"hash": block_hash, "transactions": transactions}


def main(block_hashes: list[str]) -> int:
    if not block_hashes:
        print(__doc__, file=sys.stderr)
        return 2
    for block_hash in block_hashes:
        sys.stdout.write(json.dumps(fetch_block(block_hash)) + "\n")
        sys.stdout.flush()
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
