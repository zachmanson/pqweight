//! The **Prevout check** over a Coverage sample: every input's Baseline spend
//! type or Unmapped reason against the output it spends.
//!
//! ```text
//! python scripts/fetch-blocks.py <block hash>... > blocks.txt
//! python scripts/fetch-prevouts.py <block hash>... > prevouts.jsonl
//! cargo run --release --example prevout-check -- blocks.txt prevouts.jsonl
//! ```
//!
//! Prints a summary by spend type (inputs, how many got a commitment check,
//! type only or neither), the output types Unknown inputs spend, and every
//! mismatch. Exits 1 on any mismatch, on a block either side can't parse, or on
//! a block whose prevouts are missing or don't line up with its transactions;
//! 2 on bad usage. Not run in CI (it needs the downloaded files); the check
//! itself is the shared module CI runs on the Fixtures.

#[path = "../tests/common/mod.rs"]
mod common;
#[path = "../tests/prevout/mod.rs"]
mod prevout;

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::process::ExitCode;

use prevout::{Commitment, InputCheck, Outcome, OutputType, Prevouts, check_block};

/// One transaction's line in the prevouts file: its txid and the scriptPubKey
/// of every output it spends (`None` for a coinbase input).
struct TransactionPrevouts {
    txid: String,
    prevouts: Prevouts,
}

/// Inputs of one spend type, by what the check could confirm.
#[derive(Default)]
struct Counts {
    inputs: usize,
    checked: usize,
    type_only: usize,
    not_checked: usize,
    mismatches: usize,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [blocks_path, prevouts_path] = args.as_slice() else {
        eprintln!("usage: cargo run --example prevout-check -- <blocks file> <prevouts file>");
        eprintln!("The blocks file holds one block hex per line (scripts/fetch-blocks.py),");
        eprintln!("the prevouts file one JSON line per block (scripts/fetch-prevouts.py).");
        return ExitCode::from(2);
    };
    let read =
        |path: &String| fs::read_to_string(path).map_err(|error| eprintln!("{path}: {error}"));
    let (Ok(blocks), Ok(prevouts)) = (read(blocks_path), read(prevouts_path)) else {
        return ExitCode::from(2);
    };
    let prevouts_by_block = match parse_prevouts(&prevouts) {
        Ok(prevouts) => prevouts,
        Err(error) => {
            eprintln!("{prevouts_path}: {error}");
            return ExitCode::from(2);
        }
    };

    let mut by_label: BTreeMap<&'static str, Counts> = BTreeMap::new();
    let mut unknown_outputs: BTreeMap<OutputType, usize> = BTreeMap::new();
    let (mut blocks_checked, mut transactions, mut coinbase_inputs) = (0, 0, 0);
    let (mut mismatch_count, mut failed_blocks) = (0, 0);
    for (index, line) in blocks.lines().enumerate() {
        let hex = line.trim();
        if hex.is_empty() {
            continue;
        }
        let line_number = index + 1;
        let bytes = common::decode_hex(hex);
        let CheckedBlock {
            hash,
            txids,
            checks,
        } = match check_block_line(&bytes, &prevouts_by_block) {
            Ok(checked) => checked,
            Err(error) => {
                println!("line {line_number}: {error}");
                failed_blocks += 1;
                continue;
            }
        };
        let block_inputs: usize = checks.iter().map(Vec::len).sum();
        let mut block_mismatches = 0;
        for (tx_index, (txid, tx_checks)) in txids.iter().zip(&checks).enumerate() {
            for (input, check) in tx_checks.iter().enumerate() {
                tally(
                    check,
                    &mut by_label,
                    &mut unknown_outputs,
                    &mut coinbase_inputs,
                );
                if check.outcome.is_mismatch() {
                    block_mismatches += 1;
                    println!(
                        "  tx {tx_index} {txid} input {input}: {} spends {}: {}",
                        check.label,
                        check
                            .output
                            .map_or("no output".to_string(), |o| o.to_string()),
                        describe(&check.outcome)
                    );
                }
            }
        }
        println!(
            "{hash}: {} transactions, {block_inputs} inputs, {block_mismatches} mismatches",
            checks.len()
        );
        blocks_checked += 1;
        transactions += checks.len();
        mismatch_count += block_mismatches;
    }

    print_summary(&by_label, &unknown_outputs, coinbase_inputs);
    println!(
        "checked {blocks_checked} blocks, {transactions} transactions, {} non-coinbase inputs",
        by_label.values().map(|counts| counts.inputs).sum::<usize>()
    );
    println!("{mismatch_count} mismatches, {failed_blocks} blocks not checked");
    if mismatch_count == 0 && failed_blocks == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// The prevouts file, by block hash.
fn parse_prevouts(text: &str) -> Result<HashMap<String, Vec<TransactionPrevouts>>, String> {
    let mut by_block = HashMap::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let at = |what: &str| format!("line {}: {what}", index + 1);
        let block: serde_json::Value =
            serde_json::from_str(line).map_err(|error| at(&error.to_string()))?;
        let hash = block["hash"].as_str().ok_or_else(|| at("no block hash"))?;
        let transactions = block["transactions"]
            .as_array()
            .ok_or_else(|| at("no transactions"))?
            .iter()
            .map(|tx| {
                let txid = tx["txid"].as_str().ok_or_else(|| at("no txid"))?;
                let prevouts = tx["prevouts"]
                    .as_array()
                    .ok_or_else(|| at("no prevouts"))?
                    .iter()
                    .map(|prevout| prevout.as_str().map(common::decode_hex))
                    .collect();
                Ok(TransactionPrevouts {
                    txid: txid.to_string(),
                    prevouts,
                })
            })
            .collect::<Result<_, String>>()?;
        by_block.insert(hash.to_string(), transactions);
    }
    Ok(by_block)
}

/// One block, checked: its hash, each transaction's txid and per-input checks.
struct CheckedBlock {
    hash: String,
    txids: Vec<String>,
    checks: Vec<Vec<InputCheck>>,
}

/// Checks one block from the blocks file. The prevouts are found by the hash pqweight computes from the
/// block's bytes, and each txid must match the one pqweight computes, so a
/// prevouts file for another block, or out of order, is an error.
fn check_block_line(
    bytes: &[u8],
    prevouts_by_block: &HashMap<String, Vec<TransactionPrevouts>>,
) -> Result<CheckedBlock, String> {
    let block = pqweight::parse_block(bytes).map_err(|e| format!("pqweight: {e:?}"))?;
    let hash = block.hash.to_string();
    let transactions = prevouts_by_block
        .get(&hash)
        .ok_or_else(|| format!("{hash}: no prevouts for this block"))?;
    if transactions.len() != block.transactions.len() {
        return Err(format!(
            "{hash}: prevouts for {} transactions, the block has {}",
            transactions.len(),
            block.transactions.len()
        ));
    }
    let mut txids = Vec::with_capacity(transactions.len());
    for (index, (tx, from_file)) in block.transactions.iter().zip(transactions).enumerate() {
        let txid = pqweight::txid(tx)
            .map_err(|e| format!("{hash}: tx {index}: pqweight: {e:?}"))?
            .to_string();
        if txid != from_file.txid {
            return Err(format!(
                "{hash}: tx {index} is {txid}, the prevouts file says {}",
                from_file.txid
            ));
        }
        txids.push(txid);
    }
    let prevouts: Vec<_> = transactions.iter().map(|tx| tx.prevouts.clone()).collect();
    let checks = check_block(bytes, &prevouts).map_err(|error| format!("{hash}: {error}"))?;
    Ok(CheckedBlock {
        hash,
        txids,
        checks,
    })
}

fn tally(
    check: &InputCheck,
    by_label: &mut BTreeMap<&'static str, Counts>,
    unknown_outputs: &mut BTreeMap<OutputType, usize>,
    coinbase_inputs: &mut usize,
) {
    if check.outcome == Outcome::Coinbase {
        *coinbase_inputs += 1;
        return;
    }
    let counts = by_label.entry(check.label).or_default();
    counts.inputs += 1;
    match check.outcome {
        Outcome::Agrees(Commitment::Checked) => counts.checked += 1,
        Outcome::Agrees(Commitment::TypeOnly) => counts.type_only += 1,
        Outcome::Agrees(Commitment::NotChecked) => counts.not_checked += 1,
        Outcome::WrongOutputType | Outcome::CommitmentMismatch(_) => counts.mismatches += 1,
        Outcome::Coinbase => unreachable!("counted above"),
    }
    if check.label == prevout::UNKNOWN
        && let Some(output) = check.output
    {
        *unknown_outputs.entry(output).or_default() += 1;
    }
}

fn describe(outcome: &Outcome) -> String {
    match outcome {
        Outcome::WrongOutputType => "an output type this classification doesn't allow".into(),
        Outcome::CommitmentMismatch(failed) => format!("commitment fails: {failed}"),
        Outcome::Agrees(_) | Outcome::Coinbase => "agrees".into(),
    }
}

fn print_summary(
    by_label: &BTreeMap<&'static str, Counts>,
    unknown_outputs: &BTreeMap<OutputType, usize>,
    coinbase_inputs: usize,
) {
    println!();
    println!(
        "{:<44} {:>8} {:>10} {:>10} {:>12} {:>11}",
        "spend type", "inputs", "committed", "type only", "not checked", "mismatches"
    );
    for (label, counts) in by_label {
        println!(
            "{label:<44} {:>8} {:>10} {:>10} {:>12} {:>11}",
            counts.inputs, counts.checked, counts.type_only, counts.not_checked, counts.mismatches
        );
    }
    println!("coinbase inputs (no prevout, skipped): {coinbase_inputs}");
    if !unknown_outputs.is_empty() {
        println!("Unmapped: unknown, by the output type spent:");
        for (output, count) in unknown_outputs {
            println!("  {output}: {count}");
        }
    }
    println!();
}
