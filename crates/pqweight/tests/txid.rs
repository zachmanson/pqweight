//! `txid()` against `rust-bitcoin` (dev-dependency only) on every Fixture, legacy
//! and segwit, so the marker, flag and witness are stripped the way consensus
//! does.

mod common;

use std::fs;

use common::{decode_hex, fixture_hex_paths};
use pqweight::txid;

#[test]
fn txid_matches_rust_bitcoin_on_every_fixture() {
    let mut failures = Vec::new();
    for hex_path in fixture_hex_paths() {
        let name = hex_path.file_stem().unwrap().to_string_lossy().into_owned();
        let bytes = decode_hex(fs::read_to_string(&hex_path).unwrap().trim());
        let theirs = bitcoin::consensus::deserialize::<bitcoin::Transaction>(&bytes)
            .unwrap()
            .compute_txid()
            .to_string();
        let ours = txid(&bytes).map(|hash| hash.to_string());
        if ours.as_deref() != Ok(theirs.as_str()) {
            failures.push(format!("{name}: ours={ours:?} rust-bitcoin={theirs}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn txid_of_bytes_that_are_not_a_transaction_is_the_parse_error() {
    assert!(txid(&[0x02, 0x00]).is_err());
}
