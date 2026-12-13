//! The weight differential: pqweight against `rust-bitcoin` on the same bytes,
//! down to each input's **Input weight**. Shared by the Fixture tests and the
//! `weight-differential` example, so the comparison CI runs is the one the
//! Coverage samples are checked with. `rust-bitcoin` is a dev-dependency only
//! (ADR 0001), which is why this lives under `tests/` and not in the library.
//!
//! Each side is measured into the same plain struct, then the two are compared
//! field by field. Measuring and comparing are separate so a test can hand the
//! comparison two measures that differ and see it report the difference.

// Each test binary compiles this module separately and uses only some of it.
#![allow(dead_code)]

use std::fmt;

use pqweight::{ParameterSet, migrate, parse_block, transaction_weight, txid};

/// One transaction, as one implementation measures it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransactionMeasure {
    pub weight: u64,
    pub stripped_size: u64,
    pub total_size: u64,
    pub txid: String,
    /// Each input's **Input weight**, in transaction order.
    pub input_weights: Vec<u64>,
}

/// One block, as one implementation measures it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockMeasure {
    pub hash: String,
    /// **Block weight**.
    pub weight: u64,
    /// Each transaction's serialization, in block order: how the block splits.
    pub transaction_bytes: Vec<Vec<u8>>,
    pub transactions: Vec<TransactionMeasure>,
}

/// pqweight's measure of a raw block, after `parse_block` has checked it.
pub fn measure_block_ours(bytes: &[u8]) -> Result<BlockMeasure, String> {
    let block = parse_block(bytes).map_err(|e| format!("pqweight: {e:?}"))?;
    let transactions = block
        .transactions
        .iter()
        .map(|tx| measure_transaction_ours(tx))
        .collect::<Result<_, _>>()?;
    Ok(BlockMeasure {
        hash: block.hash.to_string(),
        weight: block.weight,
        transaction_bytes: block.transactions,
        transactions,
    })
}

/// `rust-bitcoin`'s measure of a raw block, after its own merkle root and
/// witness commitment checks.
pub fn measure_block_rust_bitcoin(bytes: &[u8]) -> Result<BlockMeasure, String> {
    let block: bitcoin::Block =
        bitcoin::consensus::deserialize(bytes).map_err(|e| format!("rust-bitcoin: {e}"))?;
    if !block.check_merkle_root() {
        return Err("rust-bitcoin: merkle root mismatch".to_string());
    }
    if !block.check_witness_commitment() {
        return Err("rust-bitcoin: witness commitment mismatch".to_string());
    }
    Ok(BlockMeasure {
        hash: block.block_hash().to_string(),
        weight: block.weight().to_wu(),
        transaction_bytes: block
            .txdata
            .iter()
            .map(bitcoin::consensus::serialize)
            .collect(),
        transactions: block
            .txdata
            .iter()
            .map(measure_rust_bitcoin_transaction)
            .collect(),
    })
}

/// pqweight's measure of a raw transaction. Input weight is the baseline
/// weight `migrate` reports, which is what every Added weight is built from;
/// it doesn't depend on the parameter set.
pub fn measure_transaction_ours(bytes: &[u8]) -> Result<TransactionMeasure, String> {
    let weight = transaction_weight(bytes).map_err(|e| format!("pqweight: {e:?}"))?;
    let migration = migrate(
        bytes,
        ParameterSet::MlDsa44.sizes(),
        &ParameterSet::MlDsa44.assumptions(),
    )
    .map_err(|e| format!("pqweight: {e:?}"))?;
    Ok(TransactionMeasure {
        weight: weight.weight,
        stripped_size: weight.stripped_size,
        total_size: weight.total_size,
        txid: txid(bytes)
            .map_err(|e| format!("pqweight: {e:?}"))?
            .to_string(),
        input_weights: migration
            .inputs
            .iter()
            .map(pqweight::InputResult::baseline_weight)
            .collect(),
    })
}

/// `rust-bitcoin`'s measure of a raw transaction.
pub fn measure_transaction_rust_bitcoin(bytes: &[u8]) -> Result<TransactionMeasure, String> {
    let tx: bitcoin::Transaction =
        bitcoin::consensus::deserialize(bytes).map_err(|e| format!("rust-bitcoin: {e}"))?;
    Ok(measure_rust_bitcoin_transaction(&tx))
}

fn measure_rust_bitcoin_transaction(tx: &bitcoin::Transaction) -> TransactionMeasure {
    // A transaction is serialized with marker, flag and witnesses only when
    // some input has a witness. `TxIn::total_size` always counts a witness,
    // one byte even when empty, so in a legacy transaction an input is its
    // base size alone.
    let segwit = tx.input.iter().any(|input| !input.witness.is_empty());
    let input_weight = |input: &bitcoin::TxIn| {
        let base = input.base_size() as u64;
        if segwit {
            3 * base + input.total_size() as u64
        } else {
            4 * base
        }
    };
    TransactionMeasure {
        weight: tx.weight().to_wu(),
        stripped_size: tx.base_size() as u64,
        total_size: tx.total_size() as u64,
        txid: tx.compute_txid().to_string(),
        input_weights: tx.input.iter().map(input_weight).collect(),
    }
}

/// One value the two implementations disagree on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mismatch {
    /// The transaction's index in its block, when there is a block.
    pub transaction: Option<usize>,
    /// The input's index in its transaction, for an Input weight mismatch.
    pub input: Option<usize>,
    pub field: &'static str,
    pub ours: String,
    pub theirs: String,
}

impl fmt::Display for Mismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(transaction) = self.transaction {
            write!(f, "tx {transaction} ")?;
        }
        if let Some(input) = self.input {
            write!(f, "input {input} ")?;
        }
        write!(
            f,
            "{}: pqweight {} rust-bitcoin {}",
            self.field, self.ours, self.theirs
        )
    }
}

/// Every field of one transaction the two measures disagree on.
pub fn compare_transaction(
    ours: &TransactionMeasure,
    theirs: &TransactionMeasure,
) -> Vec<Mismatch> {
    let mut mismatches = Vec::new();
    let mut check = |field, input, ours: String, theirs: String| {
        if ours != theirs {
            mismatches.push(Mismatch {
                transaction: None,
                input,
                field,
                ours,
                theirs,
            });
        }
    };
    check(
        "Weight",
        None,
        ours.weight.to_string(),
        theirs.weight.to_string(),
    );
    check(
        "stripped size",
        None,
        ours.stripped_size.to_string(),
        theirs.stripped_size.to_string(),
    );
    check(
        "total size",
        None,
        ours.total_size.to_string(),
        theirs.total_size.to_string(),
    );
    check("txid", None, ours.txid.clone(), theirs.txid.clone());
    check(
        "input count",
        None,
        ours.input_weights.len().to_string(),
        theirs.input_weights.len().to_string(),
    );
    for (index, (o, t)) in ours
        .input_weights
        .iter()
        .zip(&theirs.input_weights)
        .enumerate()
    {
        check("Input weight", Some(index), o.to_string(), t.to_string());
    }
    mismatches
}

/// Every value of one block the two measures disagree on. Transactions are
/// compared only when both sides split the block into the same bytes, since
/// otherwise their fields describe different transactions.
pub fn compare_block(ours: &BlockMeasure, theirs: &BlockMeasure) -> Vec<Mismatch> {
    let block_level = |field, ours: String, theirs: String| Mismatch {
        transaction: None,
        input: None,
        field,
        ours,
        theirs,
    };
    let mut mismatches = Vec::new();
    if ours.hash != theirs.hash {
        mismatches.push(block_level(
            "block hash",
            ours.hash.clone(),
            theirs.hash.clone(),
        ));
    }
    if ours.weight != theirs.weight {
        mismatches.push(block_level(
            "Block weight",
            ours.weight.to_string(),
            theirs.weight.to_string(),
        ));
    }
    if ours.transaction_bytes.len() != theirs.transaction_bytes.len() {
        mismatches.push(block_level(
            "transaction count",
            ours.transaction_bytes.len().to_string(),
            theirs.transaction_bytes.len().to_string(),
        ));
        return mismatches;
    }
    for (index, (o, t)) in ours
        .transaction_bytes
        .iter()
        .zip(&theirs.transaction_bytes)
        .enumerate()
    {
        if o != t {
            mismatches.push(Mismatch {
                transaction: Some(index),
                input: None,
                field: "transaction bytes",
                ours: format!("{} bytes", o.len()),
                theirs: format!("{} bytes", t.len()),
            });
        }
    }
    if !mismatches.is_empty() {
        return mismatches;
    }
    for (index, (o, t)) in ours
        .transactions
        .iter()
        .zip(&theirs.transactions)
        .enumerate()
    {
        mismatches.extend(
            compare_transaction(o, t)
                .into_iter()
                .map(|mismatch| Mismatch {
                    transaction: Some(index),
                    ..mismatch
                }),
        );
    }
    mismatches
}
