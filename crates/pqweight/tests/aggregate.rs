//! Behavior of the public aggregate function: many raw transactions in,
//! summed totals out. Expected sums are hand-derived from per-transaction
//! numbers already established (and hand-derived themselves) in `migrate.rs`
//! and each fixture's Oracle, not by calling `migrate`/`transaction_weight`
//! again inside the test.

mod common;

use common::{der_signature, fixtures_dir};
use pqweight::{
    BaselineSpendType, BreakdownKind, BreakdownRow, ExposureRow, FeeRate, KeyExposure,
    ParameterSet, PricingRegime, ProposalSigner, UnmappedReason, aggregate,
};

/// A one-input, one-output segwit transaction with the given scriptSig and
/// witness items, built the same way as `migrate.rs`'s `segwit_tx` helper.
/// Contents are filler; only sizes matter.
fn segwit_tx(script_sig: &[u8], witness: &[&[u8]]) -> Vec<u8> {
    let mut tx = Vec::new();
    tx.extend_from_slice(&2u32.to_le_bytes()); // version
    tx.extend_from_slice(&[0x00, 0x01]); // segwit marker, flag
    tx.push(1); // input count
    tx.extend_from_slice(&[0u8; 36]); // prevout
    tx.push(u8::try_from(script_sig.len()).expect("short scriptSig"));
    tx.extend_from_slice(script_sig);
    tx.extend_from_slice(&[0xff; 4]); // sequence
    tx.push(1); // output count
    tx.extend_from_slice(&0u64.to_le_bytes()); // value
    tx.push(0); // empty scriptPubKey
    tx.push(u8::try_from(witness.len()).expect("few items"));
    for item in witness {
        tx.push(u8::try_from(item.len()).expect("short item"));
        tx.extend_from_slice(item);
    }
    tx.extend_from_slice(&0u32.to_le_bytes()); // locktime
    tx
}

/// A one-input, one-output legacy transaction with an empty scriptSig: a
/// pay-to-anchor spend in legacy form. Its input is 41 non-witness bytes.
fn legacy_anchor_tx() -> Vec<u8> {
    let mut tx = Vec::new();
    tx.extend_from_slice(&1u32.to_le_bytes()); // version
    tx.push(1); // input count
    tx.extend_from_slice(&[0u8; 36]); // prevout
    tx.push(0); // empty scriptSig
    tx.extend_from_slice(&[0xff; 4]); // sequence
    tx.push(1); // output count
    tx.extend_from_slice(&0u64.to_le_bytes()); // value
    tx.push(0); // empty scriptPubKey
    tx.extend_from_slice(&0u32.to_le_bytes()); // locktime
    tx
}

fn to_hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::new(), |mut hex, byte| {
        write!(hex, "{byte:02x}").expect("writing to a String never fails");
        hex
    })
}

fn fixture_hex(name: &str) -> String {
    let path = fixtures_dir().join(format!("{name}.hex"));
    std::fs::read_to_string(&path)
        .expect("fixture exists")
        .trim()
        .to_string()
}

#[test]
fn baseline_and_migrated_totals_are_summed_across_two_fixtures() {
    // p2wpkh: Oracle baseline weight 437, vsize 110. Migrated (ML-DSA-44):
    // weight 4107, vsize 1027 (see
    // migrate.rs::p2wpkh_input_is_migrated_to_a_depth_one_p2mr_leaf_spend).
    //
    // p2sh-p2wpkh: Oracle baseline weight 529, vsize 133. Migrated
    // (ML-DSA-44): the 23-byte scriptSig goes, so stripped_size falls from 105
    // bytes (weight 529 = 3*105 + 214) to 82. Migrated total_size = 82
    // (stripped) + 2 (marker/flag) + 3777 (ML-DSA-44 witness, same as the
    // P2WPKH case since there's one input) = 3861. Migrated weight = 3*82 +
    // 3861 = 4107, vsize = ceil(4107/4) = 1027.
    let lines = vec![fixture_hex("p2wpkh"), fixture_hex("p2sh-p2wpkh")];

    let result = aggregate(lines.into_iter(), ParameterSet::MlDsa44.sizes(), None);

    assert_eq!(result.baseline.weight, 437 + 529);
    assert_eq!(result.baseline.vsize, 110 + 133);
    let migrated = result.migrated.expect("both fixtures fully mapped");
    assert_eq!(migrated.weight, 4107 + 4107);
    assert_eq!(migrated.vsize, 1027 + 1027);
    assert_eq!(result.counts.parsed, 2);
    assert_eq!(result.counts.fully_mapped, 2);
    assert_eq!(result.counts.partially_mapped, 0);
    assert_eq!(result.counts.unmapped_inputs, 0);
    assert_eq!(result.counts.parse_errors, 0);
    assert!(result.errors.is_empty());
}

#[test]
fn a_malformed_line_is_recorded_and_does_not_abort_the_batch() {
    let lines = vec![
        fixture_hex("p2wpkh"),
        "zz".to_string(), // invalid hex
        fixture_hex("p2sh-p2wpkh"),
    ];

    let result = aggregate(lines.into_iter(), ParameterSet::MlDsa44.sizes(), None);

    assert_eq!(result.counts.parsed, 2);
    assert_eq!(result.counts.parse_errors, 1);
    assert_eq!(result.errors.len(), 1);
    assert_eq!(result.errors[0].line, 2);
    assert!(result.errors[0].message.contains("invalid hex"));
    // The two valid lines are still aggregated.
    assert_eq!(result.baseline.weight, 437 + 529);
    let migrated = result.migrated.expect("both valid fixtures fully mapped");
    assert_eq!(migrated.weight, 4107 + 4107);
}

#[test]
fn an_unmapped_input_counts_toward_baseline_but_is_excluded_from_the_migrated_total() {
    // A P2WPKH-shaped witness plus an extra item is Unmapped (see
    // migrate.rs::p2wpkh_shape_with_an_extra_witness_item_or_a_script_sig_is_unmapped).
    // Hand-derived sizes: stripped_size = version 4 + input count 1 + input
    // (36 prevout + 1 empty scriptSig length + 4 sequence = 41) + output count
    // 1 + output (8 value + 1 empty scriptPubKey length = 9) + locktime 4 = 60
    // bytes. Witness: item count 1 + sig (1 + 72) + pubkey (1 + 33) + extra
    // (1 + 1) = 110 bytes. total_size = 60 + 2 (marker/flag) + 110 = 172.
    // weight = 3*60 + 172 = 352, vsize = ceil(352/4) = 88.
    let signature = der_signature(72);
    let pubkey = [0u8; 33];
    let extra = [0u8; 1];
    let unmapped_tx = segwit_tx(&[], &[&signature, &pubkey, &extra]);
    let lines = vec![fixture_hex("p2wpkh"), to_hex(&unmapped_tx)];

    let result = aggregate(lines.into_iter(), ParameterSet::MlDsa44.sizes(), None);

    assert_eq!(result.counts.parsed, 2);
    assert_eq!(result.counts.fully_mapped, 1);
    assert_eq!(result.counts.partially_mapped, 1);
    assert_eq!(result.counts.unmapped_inputs, 1);
    // Baseline weight/vsize don't depend on migration, so both transactions count.
    assert_eq!(result.baseline.weight, 437 + 352);
    assert_eq!(result.baseline.vsize, 110 + 88);
    // Migrated total is present (p2wpkh is fully mapped) and excludes the
    // unmapped transaction's weight entirely.
    let migrated = result.migrated.expect("one fully mapped transaction");
    assert_eq!(migrated.weight, 4107);
    assert_eq!(migrated.vsize, 1027);
}

#[test]
fn when_every_transaction_has_an_unmapped_input_the_migrated_total_is_none() {
    let signature = der_signature(72);
    let pubkey = [0u8; 33];
    let extra = [0u8; 1];
    let unmapped_tx = segwit_tx(&[], &[&signature, &pubkey, &extra]);
    let lines = vec![to_hex(&unmapped_tx), to_hex(&unmapped_tx)];

    let result = aggregate(lines.into_iter(), ParameterSet::MlDsa44.sizes(), None);

    assert_eq!(result.counts.parsed, 2);
    assert_eq!(result.counts.fully_mapped, 0);
    assert_eq!(result.counts.partially_mapped, 2);
    // Baseline is still summed; nothing to do with migration coverage.
    assert_eq!(result.baseline.weight, 352 * 2);
    assert_eq!(result.migrated, None);
}

#[test]
fn fee_totals_sum_per_transaction_fees_not_the_fee_of_a_summed_vsize() {
    // p2wpkh baseline vsize 110, p2sh-p2wpkh baseline vsize 133, at 1.25 sat/vB.
    // fee(110, 1.25) = ceil(137.5) = 138; fee(133, 1.25) = ceil(166.25) = 167.
    // Per-transaction sum: 305. Summing the vsizes first (243) and rounding
    // once gives ceil(303.75) = 304 -- the undercount this test guards against.
    let rate = FeeRate::parse("1.25").expect("valid rate");
    let lines = vec![fixture_hex("p2wpkh"), fixture_hex("p2sh-p2wpkh")];

    let result = aggregate(lines.into_iter(), ParameterSet::MlDsa44.sizes(), Some(rate));

    let fees = result.fees.expect("a fee rate was given");
    assert_eq!(fees.baseline, 138 + 167);
}

#[test]
fn breakdown_has_one_row_per_spend_type_and_unmapped_reason_in_order_of_first_appearance() {
    // p2wpkh: Input weight 271 (41 non-witness bytes x 4 + 107 witness bytes),
    // ML-DSA-44 template weight 3941 (see migrate.rs).
    // p2tr-keypath-annex: 41 non-witness bytes x 4 = 164, witness: item count 1
    // + (1 + 64 signature) + (1 + 3 annex) = 70.
    let lines = vec![
        fixture_hex("p2wpkh"),
        fixture_hex("p2tr-keypath-annex"),
        fixture_hex("p2wpkh"),
    ];

    let result = aggregate(lines.into_iter(), ParameterSet::MlDsa44.sizes(), None);

    assert_eq!(
        result.breakdown,
        vec![
            BreakdownRow {
                kind: BreakdownKind::Mapped(BaselineSpendType::P2wpkh),
                inputs: 2,
                baseline_weight: 2 * 271,
                migrated_weight: Some(2 * 3941),
            },
            BreakdownRow {
                kind: BreakdownKind::Unmapped(UnmappedReason::P2trKeyPathAnnex),
                inputs: 1,
                baseline_weight: 164 + 70,
                migrated_weight: None,
            },
        ]
    );
}

#[test]
fn partially_mapped_transactions_have_their_own_baseline_totals() {
    // Only p2tr-keypath-annex is partially mapped: Oracle weight 400, vsize 100
    // (p2tr-keypath-annex.json). The report needs this to weigh the all-or-nothing
    // migrated-total rule by weight, not only by transaction count.
    let lines = vec![fixture_hex("p2wpkh"), fixture_hex("p2tr-keypath-annex")];

    let result = aggregate(lines.into_iter(), ParameterSet::MlDsa44.sizes(), None);

    assert_eq!(result.partially_mapped.weight, 400);
    assert_eq!(result.partially_mapped.vsize, 100);
}

#[test]
fn exposure_has_one_row_per_key_exposure_summing_its_inputs_and_counting_unmapped_ones_apart() {
    // Input weights at ML-DSA-44, each 41 non-witness bytes x 4 = 164 WU plus witness:
    // - P2TR key-path, built: witness 1 + (1 + 64) = 66, so 230. Template 3941
    //   (same P2MR leaf spend as P2WPKH, see migrate.rs).
    // - p2tr-keypath-annex fixture: Unmapped, 164 + 70 = 234 (see the breakdown test).
    // - p2wpkh fixture: 271, template 3941.
    // - legacy anchor: 164, no witness before or after, so 164.
    let lines = vec![
        to_hex(&segwit_tx(&[], &[&[0u8; 64]])),
        fixture_hex("p2tr-keypath-annex"),
        fixture_hex("p2wpkh"),
        to_hex(&legacy_anchor_tx()),
    ];

    let result = aggregate(lines.into_iter(), ParameterSet::MlDsa44.sizes(), None);

    let row = |key_exposure, mapped: (usize, u64, u64), unmapped: (usize, u64)| ExposureRow {
        key_exposure,
        mapped_inputs: mapped.0,
        baseline_weight: mapped.1,
        migrated_weight: mapped.2,
        unmapped_inputs: unmapped.0,
        unmapped_baseline_weight: unmapped.1,
    };
    assert_eq!(
        result.exposure,
        vec![
            row(KeyExposure::ExposedInOutput, (1, 230, 3941), (1, 234)),
            row(KeyExposure::HashedUntilSpend, (1, 271, 3941), (0, 0)),
            row(KeyExposure::NoKey, (1, 164, 164), (0, 0)),
            row(KeyExposure::Undetermined, (0, 0, 0), (0, 0)),
        ]
    );
    let added: Vec<i64> = result
        .exposure
        .iter()
        .map(ExposureRow::added_weight)
        .collect();
    assert_eq!(added, vec![3941 - 230, 3941 - 271, 0, 0]);
}

#[test]
fn a_mapped_breakdown_row_has_added_weight_and_an_unmapped_one_has_none() {
    // Same batch and Input weights as the exposure test above: P2TR key-path 230
    // -> 3941, p2tr-keypath-annex Unmapped at 234, P2WPKH 271 -> 3941, legacy
    // anchor 164 -> 164.
    let lines = vec![
        to_hex(&segwit_tx(&[], &[&[0u8; 64]])),
        fixture_hex("p2tr-keypath-annex"),
        fixture_hex("p2wpkh"),
        to_hex(&legacy_anchor_tx()),
    ];

    let result = aggregate(lines.into_iter(), ParameterSet::MlDsa44.sizes(), None);

    let added: Vec<(BreakdownKind, Option<i64>)> = result
        .breakdown
        .iter()
        .map(|row| (row.kind, row.added_weight()))
        .collect();
    assert_eq!(
        added,
        vec![
            (
                BreakdownKind::Mapped(BaselineSpendType::P2trKeyPath),
                Some(3941 - 230)
            ),
            (
                BreakdownKind::Unmapped(UnmappedReason::P2trKeyPathAnnex),
                None
            ),
            (
                BreakdownKind::Mapped(BaselineSpendType::P2wpkh),
                Some(3941 - 271)
            ),
            (
                BreakdownKind::Mapped(BaselineSpendType::PayToAnchor),
                Some(0)
            ),
        ]
    );
    // The mapped rows' Added weight is the same block space as the Key exposure
    // rows', just grouped differently.
    let by_spend_type: i64 = result
        .breakdown
        .iter()
        .filter_map(BreakdownRow::added_weight)
        .sum();
    let by_exposure: i64 = result.exposure.iter().map(ExposureRow::added_weight).sum();
    assert_eq!(by_spend_type, by_exposure);
}

#[test]
fn regimes_sum_fully_mapped_transactions_each_rounded_and_priced_on_its_own() {
    // Per-transaction values are hand-derived in migrate.rs (ML-DSA-44):
    //            (a) WU / vB    (b) WU / vB    (c) WU / vB / pqdata
    // P2WPKH     4,107 / 1,027  3,301 / 826    1,684 / 421 / 2,423
    // multisig   9,129 / 2,283  7,516 / 1,879  4,283 / 1,071 / 4,846
    // The annex spend is partially mapped, so no regime counts it.
    // Fees at 1.5 sat/vB, each rounded up per transaction:
    // (a) ceil(1,540.5) + ceil(3,424.5) = 1,541 + 3,425 = 4,966
    // (b) 1,239 + ceil(2,818.5) = 1,239 + 2,819 = 4,058
    // (a) vsize 1,027 + 2,283 = 3,310, where one round-up of 13,236 / 4 gives 3,309.
    let rate = FeeRate::parse("1.5").expect("valid rate");
    let lines = vec![
        fixture_hex("p2wpkh"),
        fixture_hex("p2tr-keypath-annex"),
        fixture_hex("p2wsh-multisig"),
    ];
    let result = aggregate(lines.into_iter(), ParameterSet::MlDsa44.sizes(), Some(rate));

    let regimes = result.regimes.expect("two transactions are fully mapped");
    let summary: Vec<_> = regimes
        .iter()
        .map(|r| (r.regime, r.weight, r.vsize, r.pqdata_bytes, r.fee))
        .collect();
    assert_eq!(
        summary,
        vec![
            (PricingRegime::Today, 13_236, 3_310, 0, Some(4_966)),
            (PricingRegime::OneToSix, 10_817, 2_705, 0, Some(4_058)),
            (PricingRegime::PqdataArea, 5_967, 1_492, 7_269, None),
        ]
    );
}

#[test]
fn regimes_are_absent_when_no_transaction_is_fully_mapped() {
    let lines = vec![fixture_hex("p2tr-keypath-annex")];
    let result = aggregate(lines.into_iter(), ParameterSet::MlDsa44.sizes(), None);
    assert_eq!(result.regimes, None);
}

#[test]
fn regime_fees_are_absent_without_a_fee_rate() {
    let result = aggregate(
        vec![fixture_hex("p2wpkh")].into_iter(),
        ParameterSet::MlDsa44.sizes(),
        None,
    );
    let regimes = result.regimes.expect("fully mapped");
    assert!(regimes.iter().all(|r| r.fee.is_none()));
}

#[test]
fn regimes_leave_signatures_that_are_not_post_quantum_at_full_weight() {
    // p2wpkh at P-521: 567 WU, 142 vB (hand-derived in migrate.rs), under
    // every regime.
    let result = aggregate(
        vec![fixture_hex("p2wpkh")].into_iter(),
        ProposalSigner::P521.sizes(),
        None,
    );
    let regimes = result.regimes.expect("fully mapped");
    for totals in regimes {
        assert_eq!(
            (totals.weight, totals.vsize, totals.pqdata_bytes),
            (567, 142, 0),
            "{:?}",
            totals.regime
        );
    }
}
