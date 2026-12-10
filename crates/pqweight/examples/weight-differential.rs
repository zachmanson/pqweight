//! The weight differential over a Coverage sample: every block parsed by both
//! pqweight and `rust-bitcoin`, compared down to each input's **Input weight**.
//!
//! ```text
//! python scripts/fetch-blocks.py <block hash>... > blocks.txt
//! cargo run --example weight-differential -- blocks.txt
//! ```
//!
//! Prints one line per block, every mismatch, and a summary. Exits 1 on any
//! mismatch or on a block either side can't parse, 2 on bad usage. Not run in
//! CI (it needs the downloaded blocks); the comparison itself is the shared
//! module CI runs on the Fixtures.

#[path = "../tests/common/mod.rs"]
mod common;
#[path = "../tests/differential/mod.rs"]
mod differential;

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [path] = args.as_slice() else {
        eprintln!("usage: cargo run --example weight-differential -- <blocks file>");
        eprintln!("The blocks file holds one block hex per line (scripts/fetch-blocks.py).");
        return ExitCode::from(2);
    };
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) => {
            eprintln!("{path}: {error}");
            return ExitCode::from(2);
        }
    };

    let (mut blocks, mut transactions, mut inputs) = (0, 0, 0);
    let (mut mismatch_count, mut unparsed) = (0, 0);
    for (index, line) in BufReader::new(file).lines().enumerate() {
        let line_number = index + 1;
        let line = match line {
            Ok(line) => line,
            Err(error) => {
                eprintln!("line {line_number}: {error}");
                return ExitCode::FAILURE;
            }
        };
        let hex = line.trim();
        if hex.is_empty() {
            continue;
        }
        let bytes = common::decode_hex(hex);
        let measured = differential::measure_block_ours(&bytes).and_then(|ours| {
            differential::measure_block_rust_bitcoin(&bytes).map(|theirs| (ours, theirs))
        });
        let (ours, theirs) = match measured {
            Ok(pair) => pair,
            Err(error) => {
                println!("line {line_number}: {error}");
                unparsed += 1;
                continue;
            }
        };
        let mismatches = differential::compare_block(&ours, &theirs);
        let block_inputs: usize = ours
            .transactions
            .iter()
            .map(|tx| tx.input_weights.len())
            .sum();
        println!(
            "{}: {} transactions, {} inputs, Block weight {}, {} mismatches",
            ours.hash,
            ours.transactions.len(),
            block_inputs,
            ours.weight,
            mismatches.len()
        );
        for mismatch in &mismatches {
            println!("  {mismatch}");
        }
        blocks += 1;
        transactions += ours.transactions.len();
        inputs += block_inputs;
        mismatch_count += mismatches.len();
    }

    println!("compared {blocks} blocks, {transactions} transactions, {inputs} inputs");
    println!("{mismatch_count} mismatches, {unparsed} blocks not parsed");
    if mismatch_count == 0 && unparsed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
