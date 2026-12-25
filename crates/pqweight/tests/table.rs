//! Behavior of `table()`: every Transaction shape × table signer, priced under
//! each Pricing regime. Expected values are worked out by hand in each test
//! from the byte layouts in `docs/migration-templates.md`, "Transaction shape".

mod common;

use pqweight::{
    PricingRegime, RegimeCost, SignatureSizes, TableRow, TransactionShape, migrate, table,
};

fn row(inputs: u64, outputs: u64, signer: &str) -> TableRow {
    let shape = TransactionShape { inputs, outputs };
    table()
        .into_iter()
        .find(|row| row.shape == shape && row.signer.name == signer)
        .unwrap_or_else(|| panic!("no row for {inputs}-in/{outputs}-out {signer}"))
}

#[test]
fn the_p2tr_key_path_baseline_is_the_fixture_with_a_34_byte_output() {
    // The p2tr-keypath Fixture is a 1-in/1-out key-path spend, 396 WU by the
    // Oracle. Its one output pays to a 22-byte P2WPKH scriptPubKey; every
    // Transaction shape output is 34 bytes, so 12 more non-witness bytes at
    // 4 WU each: 396 + 48 = 444.
    let oracle: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(common::fixtures_dir().join("p2tr-keypath.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(oracle["oracle"]["weight"], 396);

    assert_eq!(row(1, 1, "ML-DSA-44").baseline_weight, 396 + 4 * 12);
}

#[test]
fn today_counts_every_witness_byte_at_one_weight_unit() {
    // ML-DSA-44, 1-in/1-out. Non-witness: version 4 + input count 1 + input
    // (outpoint 36 + scriptSig length 1 + sequence 4) + output count 1 +
    // output (8 + 1 + 34) + locktime 4 = 94 bytes, 376 WU. Marker and flag 2.
    // Witness: item count 1, sig 3 + 2,420, leaf 3 + (3 + 1,312 + 1), control
    // block 1 + 33 = 3,777 bytes (the doc's "Transaction shape" worked check).
    // Weight 376 + 2 + 3,777 = 4,155; vsize 1,039 (4,155 / 4 rounded up);
    // fee 10 sat/vB × 1,039 = 10,390; 4,000,000 / 4,155 = 962 per block.
    let today = row(1, 1, "ML-DSA-44").cost(PricingRegime::Today);

    assert_eq!(
        today,
        RegimeCost {
            weight: 4_155,
            vsize: 1_039,
            fee: Some(10_390),
            pqdata_bytes: 0,
            max_txs_per_block: 962,
        }
    );
}

/// A 1-in P2TR key-path transaction with two 34-byte-script outputs, signed
/// with a 64-byte signature. Contents are filler; only sizes matter.
fn p2tr_key_path_one_in_two_out() -> Vec<u8> {
    let mut tx = vec![2, 0, 0, 0, 0x00, 0x01, 1]; // version, marker, flag, input count
    tx.extend_from_slice(&[0; 36]); // outpoint
    tx.push(0); // empty scriptSig
    tx.extend_from_slice(&[0xff; 4]); // sequence
    tx.push(2); // output count
    for _ in 0..2 {
        tx.extend_from_slice(&[0; 8]); // value
        tx.push(34);
        tx.extend_from_slice(&[0x51; 34]); // scriptPubKey
    }
    tx.extend_from_slice(&[1, 64]); // item count, signature length
    tx.extend_from_slice(&[0; 64]);
    tx.extend_from_slice(&[0; 4]); // locktime
    tx
}

#[test]
fn a_real_key_path_transaction_migrates_to_its_table_row_for_every_signer() {
    // The table prices a synthetic shape and `migrate` a real transaction, but
    // both spend the same depth-1 P2MR leaf, so they must agree. ML-DSA-44,
    // 1-in/2-out: non-witness 4 + 1 + 41 + 1 + 2 x 43 + 4 = 137 bytes, 548 WU;
    // marker and flag 2; witness 3,777. 548 + 2 + 3,777 = 4,327.
    let tx = p2tr_key_path_one_in_two_out();
    assert_eq!(
        row(1, 2, "ML-DSA-44").cost(PricingRegime::Today).weight,
        4_327
    );

    let shape = TransactionShape {
        inputs: 1,
        outputs: 2,
    };
    let rows: Vec<TableRow> = table().into_iter().filter(|r| r.shape == shape).collect();
    assert_eq!(rows.len(), 9);
    for row in rows {
        let sizes = SignatureSizes {
            signature: row.signer.signature_size,
            public_key: row.signer.key_push_size,
        };
        let migration = migrate(&tx, sizes, &[]).expect("valid transaction");
        for regime in [
            PricingRegime::Today,
            PricingRegime::OneToSix,
            PricingRegime::PqdataArea,
        ] {
            let migrated = migration.regime_weight(regime).expect("fully mapped");
            let cost = row.cost(regime);
            assert_eq!(
                (migrated.weight, migrated.vsize, migrated.pqdata_bytes),
                (cost.weight, cost.vsize, cost.pqdata_bytes),
                "{} {regime:?}",
                row.signer.name
            );
        }
    }
}

#[test]
fn one_to_six_weighs_signature_bytes_at_four_sixths_rounded_up_once_per_transaction() {
    // ML-DSA-44, 2-in/2-out. Non-witness: version 4 + input count 1 + 2 × 41 +
    // output count 1 + 2 × 43 + locktime 4 = 178 bytes, 712 WU. Marker and
    // flag 2. Witness 2 × 3,777 = 7,554. Today: 712 + 2 + 7,554 = 8,268.
    // The 2 × 2,420 = 4,840 signature bytes weigh 4/6 WU each instead of 1:
    // 4 × 4,840 / 6 = 3,226.67, rounded up once to 3,227 (per input it would
    // be 2 × 1,614 = 3,228). Their length prefixes stay at 1 WU.
    // Weight 8,268 - 4,840 + 3,227 = 6,655; vsize 1,664 (1,663.75 rounded
    // up); fee 16,640; 4,000,000 / 6,655 = 601 per block.
    let one_to_six = row(2, 2, "ML-DSA-44").cost(PricingRegime::OneToSix);

    assert_eq!(
        one_to_six,
        RegimeCost {
            weight: 6_655,
            vsize: 1_664,
            fee: Some(16_640),
            pqdata_bytes: 0,
            max_txs_per_block: 601,
        }
    );
}

#[test]
fn pqdata_moves_signatures_out_of_the_weight_limit_and_caps_blocks_by_pqdata_bytes() {
    // SLH-DSA-128f, 2-in/2-out. Non-witness 712 WU plus marker and flag 2, as
    // in the 1:6 test. Each signature item (3 + 17,088) leaves the witness for
    // the pqdata area: per input the witness is item count 1, leaf 1 + (1 +
    // 32 + 1), control block 1 + 33 = 70 bytes.
    // Weight 714 + 2 × 70 = 854; vsize 214 (213.5 rounded up). The pqdata
    // area holds the items as they left, length prefix included:
    // 2 × (3 + 17,088) = 34,182 bytes. Per block: 4,000,000 / 854 = 4,683 by
    // weight, 10,000,000 / 34,182 = 292 by pqdata, so 292. No proposal prices
    // pqdata, so there is no fee.
    let pqdata = row(2, 2, "SLH-DSA-128f").cost(PricingRegime::PqdataArea);

    assert_eq!(
        pqdata,
        RegimeCost {
            weight: 854,
            vsize: 214,
            fee: None,
            pqdata_bytes: 34_182,
            max_txs_per_block: 292,
        }
    );
}

#[test]
fn pqdata_bytes_keep_each_signature_items_length_prefix() {
    // SHRINCS stateless, 1-in/2-out: the 5,778-byte signature (hash_type
    // included) leaves the witness with its 3-byte length prefix, and neither
    // disappears, so the pqdata area holds 5,781 bytes. 10,000,000 / 5,781 =
    // 1,729 per block; counting the signature alone (5,778) would give 1,730.
    let pqdata = row(1, 2, "SHRINCS stateless").cost(PricingRegime::PqdataArea);

    assert_eq!(pqdata.pqdata_bytes, 5_781);
    assert_eq!(pqdata.max_txs_per_block, 1_729);
}

#[test]
fn shrincs_rows_push_flag_and_key_and_add_hash_type_to_the_draft_bip_sizes() {
    // SHRINCS/shrincs-bip at aba7b30 (2026-12-13), SHRINCS.md: public key 48
    // bytes. Stateful signature 1 + 16 + 1 + (2 + 512 + 16k) for the k-th
    // signature of an unbalanced tree, k ≤ 8: 548 at k = 1, 612 at k = 5.
    // Stateless 5,777. The leaf version 0xC2 draft (pqc-workgroup/CHECKSIGMUX
    // at ae38afd, 2026-12-14) adds 1 byte to each: a flag before the key, so
    // 49, and a hash_type after the signature, so 549, 613 and 5,778.
    let sizes: Vec<(u64, u64)> = [
        "SHRINCS stateful k=1",
        "SHRINCS stateful k=5",
        "SHRINCS stateless",
    ]
    .into_iter()
    .map(|name| {
        let signer = row(1, 1, name).signer;
        (signer.signature_size, signer.key_push_size)
    })
    .collect();
    assert_eq!(sizes, [(549, 49), (613, 49), (5_778, 49)]);

    // Stateful k=1, 1-in/2-out, today. Non-witness: 4 + 1 + 41 + 1 + 2 × 43
    // + 4 = 137 bytes, 548 WU; marker and flag 2. Witness: item count 1, sig
    // 3 + 549, leaf 1 + (1 + 49 + 1), control block 1 + 33 = 639.
    // Weight 548 + 2 + 639 = 1,189; vsize 298 (297.25 rounded up); fee 2,980;
    // 4,000,000 / 1,189 = 3,364 per block.
    let today = row(1, 2, "SHRINCS stateful k=1").cost(PricingRegime::Today);

    assert_eq!(
        today,
        RegimeCost {
            weight: 1_189,
            vsize: 298,
            fee: Some(2_980),
            pqdata_bytes: 0,
            max_txs_per_block: 3_364,
        }
    );
}

#[test]
fn shrincs_hash_type_byte_is_priced_with_the_signature() {
    // Stateful k=1, 1-in/2-out, 1,189 WU today (above). 1:6: 1,189 - 549 +
    // 4 × 549 / 6 (366) = 1,006. Pqdata area: 1,189 - (3 + 549) = 637, with
    // the 552 bytes in the area.
    let one_to_six = row(1, 2, "SHRINCS stateful k=1").cost(PricingRegime::OneToSix);
    let pqdata = row(1, 2, "SHRINCS stateful k=1").cost(PricingRegime::PqdataArea);

    assert_eq!(one_to_six.weight, 1_006);
    assert_eq!((pqdata.weight, pqdata.pqdata_bytes), (637, 552));
}
