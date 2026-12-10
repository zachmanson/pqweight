//! The **Prevout check**: each input's Baseline spend type or Unmapped reason
//! against the output it spends. The check itself is the shared `prevout`
//! module, which the `prevout-check` example runs over the Coverage samples.

mod common;
mod prevout;

use std::fs;

use bitcoin::absolute::LockTime;
use bitcoin::hashes::Hash;
use bitcoin::key::{Keypair, Secp256k1};
use bitcoin::script::PushBytesBuf;
use bitcoin::taproot::{LeafVersion, TaprootBuilder};
use bitcoin::transaction::Version;
use bitcoin::{
    Amount, OutPoint, PubkeyHash, ScriptBuf, ScriptHash, Sequence, Transaction, TxIn, TxOut, Txid,
    WPubkeyHash, WScriptHash, Witness,
};
use common::{
    block_fixture, block_fixture_names, decode_hex, der_signature, fixture_hex_paths, fixtures_dir,
};
use prevout::{
    Commitment, InputCheck, Outcome, OutputType, Prevouts, check_block, check_transaction,
};

/// A Fixture's recorded prevouts, one scriptPubKey per input (`null` for a
/// coinbase input), from a JSON array.
fn prevouts_from_json(value: &serde_json::Value) -> Prevouts {
    value
        .as_array()
        .expect("prevouts is an array")
        .iter()
        .map(|prevout| prevout.as_str().map(decode_hex))
        .collect()
}

/// Every transaction Fixture: its name, bytes and recorded prevouts.
fn transaction_fixtures() -> Vec<(String, Vec<u8>, Prevouts)> {
    fixture_hex_paths()
        .iter()
        .map(|hex_path| {
            let name = hex_path.file_stem().unwrap().to_string_lossy().into_owned();
            let bytes = decode_hex(fs::read_to_string(hex_path).unwrap().trim());
            let meta: serde_json::Value =
                serde_json::from_str(&fs::read_to_string(hex_path.with_extension("json")).unwrap())
                    .unwrap();
            let prevouts = prevouts_from_json(&meta["prevouts"]);
            (name, bytes, prevouts)
        })
        .collect()
}

/// A one-input transaction spending some made-up outpoint with this scriptSig
/// and witness.
fn spend(script_sig: ScriptBuf, witness: &[&[u8]]) -> Vec<u8> {
    let tx = Transaction {
        version: Version::TWO,
        lock_time: LockTime::ZERO,
        input: vec![TxIn {
            previous_output: OutPoint {
                txid: Txid::from_byte_array([1; 32]),
                vout: 0,
            },
            script_sig,
            sequence: Sequence::MAX,
            witness: Witness::from_slice(witness),
        }],
        output: vec![TxOut {
            value: Amount::from_sat(1_000),
            script_pubkey: ScriptBuf::new(),
        }],
    };
    bitcoin::consensus::serialize(&tx)
}

#[test]
fn a_p2wsh_spend_of_a_64_byte_witness_script_is_not_a_p2tr_key_path_spend() {
    // One 64-byte witness item reads as a Schnorr signature from the spending
    // side, but it is also a valid P2WSH spend of a 64-byte witnessScript.
    let witness_script = [0x51; 64];
    let tx = spend(ScriptBuf::new(), &[&witness_script]);
    let prevout = ScriptBuf::new_p2wsh(&WScriptHash::hash(&witness_script));

    let checks = check_transaction(&tx, &[Some(prevout.to_bytes())]).unwrap();

    assert_eq!(
        checks,
        [InputCheck {
            label: "P2TR key-path",
            output: Some(OutputType::P2wsh),
            outcome: Outcome::WrongOutputType,
        }]
    );
}

#[test]
fn every_transaction_fixture_agrees_with_the_outputs_it_spends() {
    let mut failures = Vec::new();
    let mut inputs = 0;
    for (name, bytes, prevouts) in transaction_fixtures() {
        for (index, check) in check_transaction(&bytes, &prevouts)
            .unwrap()
            .iter()
            .enumerate()
        {
            inputs += 1;
            if check.outcome.is_mismatch() {
                failures.push(format!("{name} input {index}: {check:?}"));
            }
        }
    }

    assert!(
        failures.is_empty(),
        "{} of {inputs} inputs disagree with the outputs they spend:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn every_block_fixture_agrees_with_the_outputs_it_spends() {
    for name in block_fixture_names() {
        let bytes = block_fixture(&name).bytes;
        let meta: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(fixtures_dir().join(format!("block/{name}.json"))).unwrap(),
        )
        .unwrap();
        let prevouts: Vec<_> = meta["prevouts"]
            .as_array()
            .expect("prevouts per transaction")
            .iter()
            .map(prevouts_from_json)
            .collect();

        let checks = check_block(&bytes, &prevouts).unwrap();

        assert_eq!(checks.len(), prevouts.len(), "{name}");
        let mismatches: Vec<_> = checks
            .iter()
            .flatten()
            .filter(|check| check.outcome.is_mismatch())
            .collect();
        assert!(mismatches.is_empty(), "{name}: {mismatches:?}");
        assert_eq!(checks[0][0].outcome, Outcome::Coinbase, "{name}");
    }
}

#[test]
fn a_block_with_prevouts_for_a_different_number_of_transactions_is_an_error() {
    let bytes = block_fixture("block-170").bytes;

    let result = check_block(&bytes, &[vec![None]]);

    assert_eq!(
        result,
        Err("prevouts for 1 transactions, the block has 2".to_string())
    );
}

/// The rows of the ticket's table that check a commitment. Unmapped P2TR
/// script-path checks one only when its control block parses, which every
/// Fixture's does.
const COMMITMENT_ROWS: [&str; 14] = [
    "P2WPKH",
    "P2SH-P2WPKH",
    "P2PKH",
    "P2WSH multisig",
    "P2WSH contract",
    "P2SH-P2WSH multisig",
    "P2SH-P2WSH contract",
    "P2SH multisig",
    "P2TR script-path single-key",
    "P2TR script-path multi-key",
    "Unmapped: P2TR script-path",
    "Unmapped: P2WSH non-multisig",
    "Unmapped: P2SH-wrapped segwit non-multisig",
    "Unmapped: P2SH non-multisig",
];

#[test]
fn every_fixture_input_whose_row_has_a_commitment_gets_it_checked() {
    let mut checked = 0;
    for (name, bytes, prevouts) in transaction_fixtures() {
        for (index, check) in check_transaction(&bytes, &prevouts)
            .unwrap()
            .iter()
            .enumerate()
        {
            if COMMITMENT_ROWS.contains(&check.label) {
                assert_eq!(
                    check.outcome,
                    Outcome::Agrees(Commitment::Checked),
                    "{name} input {index}: {check:?}"
                );
                checked += 1;
            } else {
                assert_ne!(
                    check.outcome,
                    Outcome::Agrees(Commitment::Checked),
                    "{name} input {index}: {check:?}"
                );
            }
        }
    }
    assert!(checked > 0);
}

#[test]
fn a_prevout_with_one_byte_of_its_commitment_changed_fails_the_commitment_check() {
    let mut checked = 0;
    for (name, bytes, prevouts) in transaction_fixtures() {
        // The middle byte is inside the hash or key of every output type that
        // has a commitment: P2PKH bytes 3 to 22, P2SH and P2WPKH 2 to 21,
        // P2WSH and P2TR 2 to 33.
        let tampered: Prevouts = prevouts
            .iter()
            .map(|prevout| {
                prevout.clone().map(|mut script_pubkey| {
                    let middle = script_pubkey.len() / 2;
                    script_pubkey[middle] ^= 0x01;
                    script_pubkey
                })
            })
            .collect();

        for (index, check) in check_transaction(&bytes, &tampered)
            .unwrap()
            .iter()
            .enumerate()
        {
            if COMMITMENT_ROWS.contains(&check.label) {
                assert!(
                    matches!(check.outcome, Outcome::CommitmentMismatch(_)),
                    "{name} input {index}: {check:?}"
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 0);
}

/// A scriptSig of one push.
fn one_push(bytes: &[u8]) -> ScriptBuf {
    ScriptBuf::builder()
        .push_slice(PushBytesBuf::try_from(bytes.to_vec()).unwrap())
        .into_script()
}

/// The one input's label and outcome when it spends `prevout`.
fn check_one(tx: &[u8], prevout: &ScriptBuf) -> (&'static str, Outcome) {
    let [check] = check_transaction(tx, &[Some(prevout.to_bytes())])
        .unwrap()
        .try_into()
        .unwrap();
    (check.label, check.outcome)
}

#[test]
fn pay_to_anchor_may_spend_an_anchor_or_a_bare_op_1_to_op_16_and_nothing_else() {
    let tx = spend(ScriptBuf::new(), &[]);

    for allowed in [
        ScriptBuf::new_p2a(),
        ScriptBuf::from_bytes(vec![0x51]),
        ScriptBuf::from_bytes(vec![0x60]),
    ] {
        assert_eq!(
            check_one(&tx, &allowed),
            ("Pay-to-anchor", Outcome::Agrees(Commitment::TypeOnly)),
            "{allowed}"
        );
    }
    // OP_0 leaves false; a P2WPKH output needs a signature.
    for not_allowed in [
        ScriptBuf::from_bytes(vec![0x00]),
        ScriptBuf::new_p2wpkh(&WPubkeyHash::hash(&[2; 33])),
    ] {
        assert_eq!(
            check_one(&tx, &not_allowed),
            ("Pay-to-anchor", Outcome::WrongOutputType),
            "{not_allowed}"
        );
    }
}

#[test]
fn legacy_other_may_spend_any_output_but_a_witness_program() {
    // OP_NOP: not push-only, so no template and no other Unmapped shape.
    let tx = spend(ScriptBuf::from_bytes(vec![0x61]), &[]);

    assert_eq!(
        check_one(&tx, &ScriptBuf::new_p2pkh(&PubkeyHash::hash(&[2; 33]))),
        (
            "Unmapped: legacy other",
            Outcome::Agrees(Commitment::NotChecked)
        )
    );
    assert_eq!(
        check_one(&tx, &ScriptBuf::new_p2wpkh(&WPubkeyHash::hash(&[2; 33]))),
        ("Unmapped: legacy other", Outcome::WrongOutputType)
    );
}

#[test]
fn unknown_may_spend_any_output() {
    // One witness item that is no signature.
    let tx = spend(ScriptBuf::new(), &[&[7; 10]]);

    for prevout in [
        ScriptBuf::new_p2wsh(&WScriptHash::hash(&[7; 10])),
        ScriptBuf::new_p2pkh(&PubkeyHash::hash(&[2; 33])),
    ] {
        assert_eq!(
            check_one(&tx, &prevout),
            ("Unmapped: unknown", Outcome::Agrees(Commitment::NotChecked)),
            "{prevout}"
        );
    }
}

#[test]
fn a_p2wsh_non_multisig_spend_of_a_p2wpkh_output_is_a_misfiled_p2wpkh() {
    // A P2WPKH-shaped witness plus one extra item: Unmapped as P2WSH
    // non-multisig, whose witnessScript would be the last item.
    let pubkey = [2; 33];
    let extra = [1];
    let tx = spend(ScriptBuf::new(), &[&der_signature(72), &pubkey, &extra]);

    assert_eq!(
        check_one(&tx, &ScriptBuf::new_p2wsh(&WScriptHash::hash(&extra))),
        (
            "Unmapped: P2WSH non-multisig",
            Outcome::Agrees(Commitment::Checked)
        )
    );
    assert_eq!(
        check_one(&tx, &ScriptBuf::new_p2wsh(&WScriptHash::hash(&pubkey))),
        (
            "Unmapped: P2WSH non-multisig",
            Outcome::CommitmentMismatch("SHA256(witnessScript) = program")
        )
    );
    assert_eq!(
        check_one(&tx, &ScriptBuf::new_p2wpkh(&WPubkeyHash::hash(&pubkey))),
        ("Unmapped: P2WSH non-multisig", Outcome::WrongOutputType)
    );
}

#[test]
fn a_p2sh_wrapped_segwit_non_multisig_spend_checks_its_redeem_script_hash() {
    // A P2SH-P2WPKH redeem script, but a witness that matches no template.
    let mut redeem_script = vec![0x00, 0x14];
    redeem_script.extend_from_slice(&[9; 20]);
    let tx = spend(one_push(&redeem_script), &[&[1; 3], &[2; 3]]);

    assert_eq!(
        check_one(&tx, &ScriptBuf::new_p2sh(&ScriptHash::hash(&redeem_script))),
        (
            "Unmapped: P2SH-wrapped segwit non-multisig",
            Outcome::Agrees(Commitment::Checked)
        )
    );
    assert_eq!(
        check_one(&tx, &ScriptBuf::new_p2sh(&ScriptHash::hash(&[9; 20]))),
        (
            "Unmapped: P2SH-wrapped segwit non-multisig",
            Outcome::CommitmentMismatch("HASH160(redeem script) = script hash")
        )
    );
}

#[test]
fn an_unmapped_p2tr_script_path_spend_checks_its_leaf_when_the_control_block_parses() {
    // A leaf with no signature check (OP_TRUE), so no template maps it.
    let secp = Secp256k1::new();
    let internal_key = Keypair::from_seckey_slice(&secp, &[1; 32])
        .unwrap()
        .x_only_public_key()
        .0;
    let leaf = ScriptBuf::from_bytes(vec![0x51]);
    let tree = TaprootBuilder::new()
        .add_leaf(0, leaf.clone())
        .unwrap()
        .finalize(&secp, internal_key)
        .unwrap();
    let control_block = tree
        .control_block(&(leaf.clone(), LeafVersion::TapScript))
        .unwrap()
        .serialize();
    let tx = spend(ScriptBuf::new(), &[leaf.as_bytes(), &control_block]);
    let output = ScriptBuf::new_p2tr_tweaked(tree.output_key());

    assert_eq!(
        check_one(&tx, &output),
        (
            "Unmapped: P2TR script-path",
            Outcome::Agrees(Commitment::Checked)
        )
    );
    let other_output = ScriptBuf::new_p2tr(&secp, internal_key, None);
    assert_eq!(
        check_one(&tx, &other_output),
        (
            "Unmapped: P2TR script-path",
            Outcome::CommitmentMismatch(
                "output key = internal key tweaked with the leaf's Merkle root"
            )
        )
    );
}

#[test]
fn an_unmapped_p2tr_script_path_spend_whose_control_block_does_not_parse_is_type_only() {
    // 0xff bytes are no x coordinate, so this internal key doesn't parse.
    let mut control_block = vec![0xc0];
    control_block.extend_from_slice(&[0xff; 32]);
    let tx = spend(ScriptBuf::new(), &[&[0x51], &control_block]);
    let mut output = vec![0x51, 0x20];
    output.extend_from_slice(&[2; 32]);

    assert_eq!(
        check_one(&tx, &ScriptBuf::from_bytes(output)),
        (
            "Unmapped: P2TR script-path",
            Outcome::Agrees(Commitment::TypeOnly)
        )
    );
}

#[test]
fn a_missing_prevout_for_an_input_that_is_not_a_coinbase_is_an_error() {
    let tx = spend(ScriptBuf::new(), &[&[0x51; 64]]);

    let result = check_transaction(&tx, &[None]);

    assert_eq!(
        result,
        Err("input 0 is not a coinbase input but has no prevout".to_string())
    );
}
