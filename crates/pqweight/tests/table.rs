//! Behavior of `table()`: every Transaction shape × table signer, priced under
//! each Pricing regime. Expected values are worked out by hand in each test
//! from the byte layouts in `docs/migration-templates.md`, "Transaction shape".

mod common;

use pqweight::{PricingRegime, RegimeCost, TableRow, TransactionShape, migrate, table};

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
    assert_eq!(rows.len(), 13);
    for row in rows {
        let migration = migrate(&tx, row.signer.sizes, &[]).expect("valid transaction");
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
    // SHRINCS stateless, 1-in/2-out: the 5,777-byte signature leaves the
    // witness with its 3-byte length prefix, and neither disappears, so the
    // pqdata area holds 5,780 bytes. 10,000,000 / 5,780 = 1,730 per block;
    // counting the signature alone (5,777) would give 1,731.
    let pqdata = row(1, 2, "SHRINCS stateless").cost(PricingRegime::PqdataArea);

    assert_eq!(pqdata.pqdata_bytes, 5_780);
    assert_eq!(pqdata.max_txs_per_block, 1_730);
}

#[test]
fn proposal_signers_weigh_what_their_drafts_sizes_give() {
    // Overhead and marker 42, 164 per input, 172 per output, plus per input a
    // depth-1 leaf witness: item count 1 + sig item + leaf item + 34.
    //   secp256k1       64 / 32:   1 + 65 + 35 + 34 = 135
    //   P-521           132 / 66:  1 + 133 + 69 + 34 = 237
    //   SHRINCS k=1     548 / 48:  1 + 551 + 51 + 34 = 637
    //   SHRINCS k=5     612 / 48:  1 + 615 + 51 + 34 = 701
    //   stateless       5,777 / 48: 1 + 5,780 + 51 + 34 = 5,866
    //   P-521 + SHRINCS k=1 679 / 115 (pushed with OP_PUSHDATA1, so the leaf
    //     is 2 + 115 + 1 = 118): 1 + 682 + 119 + 34 = 836
    //   P-521 + SHRINCS stateless 5,908 / 115: 1 + 5,911 + 119 + 34 = 6,065
    // Non-witness and marker: 378 at 1-in/1-out, 550 at 1-in/2-out, 714 at
    // 2-in/2-out.
    let expected = [
        ("secp256k1", [513, 685, 984]),
        ("P-521", [615, 787, 1_188]),
        ("SHRINCS stateful k=1", [1_015, 1_187, 1_988]),
        ("SHRINCS stateful k=5", [1_079, 1_251, 2_116]),
        ("SHRINCS stateless", [6_244, 6_416, 12_446]),
        ("P-521 + SHRINCS stateful k=1", [1_214, 1_386, 2_386]),
        ("P-521 + SHRINCS stateless", [6_443, 6_615, 12_844]),
    ];
    for (signer, weights) in expected {
        let actual = [(1, 1), (1, 2), (2, 2)].map(|(inputs, outputs)| {
            row(inputs, outputs, signer)
                .cost(PricingRegime::Today)
                .weight
        });
        assert_eq!(actual, weights, "{signer}");
    }
}

#[test]
fn signers_that_are_not_post_quantum_weigh_the_same_under_every_regime() {
    // P-521, 1-in/1-out: 615 WU (above), vsize 154 (153.75 rounded up), fee
    // 1,540, 4,000,000 / 615 = 6,504 per block. The regimes price
    // post-quantum signatures, and P-521's isn't one, so nothing moves.
    let p521 = row(1, 1, "P-521");
    let today = RegimeCost {
        weight: 615,
        vsize: 154,
        fee: Some(1_540),
        pqdata_bytes: 0,
        max_txs_per_block: 6_504,
    };
    assert_eq!(p521.cost(PricingRegime::Today), today);
    assert_eq!(p521.cost(PricingRegime::OneToSix), today);
    // No proposal prices the pqdata area, so (c) never has a fee.
    assert_eq!(
        p521.cost(PricingRegime::PqdataArea),
        RegimeCost { fee: None, ..today }
    );

    let secp256k1 = row(2, 2, "secp256k1");
    for regime in [PricingRegime::OneToSix, PricingRegime::PqdataArea] {
        let cost = secp256k1.cost(regime);
        assert_eq!((cost.weight, cost.pqdata_bytes), (984, 0), "{regime:?}");
    }
}

#[test]
fn a_p521_and_shrincs_signature_is_one_item_and_gets_the_regime_whole() {
    // k = 1, 1-in/2-out, 1,386 WU today, one 679-byte signature.
    // (b) 1,386 - 679 + 4 x 679 / 6 (452.67, so 453) = 1,160.
    // (c) 1,386 - (3 + 679) = 704, with the 682 bytes in the area.
    let hybrid = row(1, 2, "P-521 + SHRINCS stateful k=1");
    let pqdata = hybrid.cost(PricingRegime::PqdataArea);

    assert_eq!(hybrid.cost(PricingRegime::OneToSix).weight, 1_160);
    assert_eq!((pqdata.weight, pqdata.pqdata_bytes), (704, 682));
}
