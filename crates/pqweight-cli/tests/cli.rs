//! Smoke tests for the `pqweight` binary: arguments and stdin in; stdout, stderr and
//! exit code out. The CLI computes no weights, so these check the wiring and
//! what only the CLI decides: output formats and the order of report rows. Weight
//! correctness is covered by the library's Fixture test.

use std::fmt::Write as _;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

/// A real Fixture: its raw hex and the Oracle's recorded numbers.
struct Fixture {
    hex: String,
    weight: u64,
    vsize: u64,
    size: u64,
}

fn p2wpkh_fixture() -> Fixture {
    fixture("p2wpkh")
}

fn fixture(name: &str) -> Fixture {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../pqweight/tests/fixtures");
    let hex = std::fs::read_to_string(dir.join(format!("{name}.hex"))).unwrap();
    let meta: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join(format!("{name}.json"))).unwrap())
            .unwrap();
    Fixture {
        hex: hex.trim().to_string(),
        weight: meta["oracle"]["weight"].as_u64().unwrap(),
        vsize: meta["oracle"]["vsize"].as_u64().unwrap(),
        size: meta["oracle"]["size"].as_u64().unwrap(),
    }
}

fn run(args: &[&str], stdin: Option<&str>) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_pqweight"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("binary starts");
    let mut pipe = child.stdin.take().unwrap();
    if let Some(text) = stdin {
        // A command may fail (an unknown flag, say) and exit before reading
        // stdin; writing to it is then a broken pipe, which is not an error.
        match pipe.write_all(text.as_bytes()) {
            Err(err) if err.kind() != std::io::ErrorKind::BrokenPipe => panic!("{err}"),
            _ => {}
        }
    }
    drop(pipe); // close stdin so a command reading it sees EOF
    child.wait_with_output().unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

#[test]
fn weight_command_prints_weight_and_vsize_for_a_hex_argument() {
    let fx = p2wpkh_fixture();

    let output = run(&["weight", &fx.hex], None);

    assert!(output.status.success());
    let text = stdout(&output);
    assert!(text.contains(&format!("weight: {}", fx.weight)), "{text}");
    assert!(text.contains(&format!("vsize: {}", fx.vsize)), "{text}");
    assert!(text.contains(&format!("total size: {}", fx.size)), "{text}");
}

#[test]
fn weight_command_reads_hex_from_stdin_when_no_argument_is_given() {
    let fx = p2wpkh_fixture();

    // A trailing newline is what `bitcoin-cli ... | pqweight weight` would send.
    let output = run(&["weight"], Some(&format!("{}\n", fx.hex)));

    assert!(output.status.success());
    let text = stdout(&output);
    assert!(text.contains(&format!("weight: {}", fx.weight)), "{text}");
}

#[test]
fn json_flag_prints_machine_readable_output() {
    let fx = p2wpkh_fixture();

    let output = run(&["weight", "--json", &fx.hex], None);

    assert!(output.status.success());
    let json: serde_json::Value = serde_json::from_str(&stdout(&output)).expect("valid JSON");
    assert_eq!(json["weight"], fx.weight);
    assert_eq!(json["vsize"], fx.vsize);
    assert_eq!(json["total_size"], fx.size);
    assert!(json["stripped_size"].is_u64());
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

#[test]
fn invalid_hex_fails_with_a_message_that_says_so() {
    let output = run(&["weight", "zz"], None);

    assert!(!output.status.success());
    assert!(stdout(&output).is_empty());
    assert!(
        stderr(&output).contains("invalid hex"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn incomplete_transaction_fails_with_what_was_being_read_and_where() {
    // Valid hex, but only a version and an input count: the previous output starts at byte 5.
    let output = run(&["weight", "0100000001"], None);

    assert!(!output.status.success());
    assert!(stdout(&output).is_empty());
    assert!(
        stderr(&output).contains("unexpected end of input while reading previous output at byte 5"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn migrate_command_prints_the_migrated_total_and_assumptions() {
    let fx = p2wpkh_fixture();

    let output = run(&["migrate", "--scheme", "ml-dsa-44", &fx.hex], None);

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    // Weights hand-derived the same way as
    // pqweight::tests::migrate::p2wpkh_input_is_migrated_to_a_depth_one_p2mr_leaf_spend.
    // Columns: today, migrated.
    assert_eq!(row_after(&text, "weight (WU)"), ["437", "4,107"], "{text}");
    assert_eq!(row_after(&text, "vsize (vB)"), ["110", "1,027"], "{text}");
    // 4107 / 437 = 9.40.
    assert_eq!(
        text.lines().next(),
        Some("ml-dsa-44: 9.4x the weight"),
        "{text}"
    );
    assert!(
        text.contains("fits the 400,000 WU relay limit: yes"),
        "{text}"
    );
    assert!(text.contains("assumptions"), "{text}");
}

#[test]
fn migrate_command_states_falcon_padding_for_falcon_512_only() {
    let fx = p2wpkh_fixture();

    let falcon = run(&["migrate", "--scheme", "falcon-512", &fx.hex], None);
    let ml_dsa = run(&["migrate", "--scheme", "ml-dsa-44", &fx.hex], None);

    assert!(falcon.status.success(), "{}", stderr(&falcon));
    assert!(ml_dsa.status.success(), "{}", stderr(&ml_dsa));
    let padding = "Falcon-512 signatures are padded to a fixed 666 bytes";
    assert!(stdout(&falcon).contains(padding), "{}", stdout(&falcon));
    assert!(!stdout(&ml_dsa).contains(padding), "{}", stdout(&ml_dsa));
}

#[test]
fn migrate_command_reports_fees_when_a_fee_rate_is_given() {
    let fx = p2wpkh_fixture();

    let output = run(
        &[
            "migrate",
            "--scheme",
            "ml-dsa-44",
            "--fee-rate",
            "2",
            &fx.hex,
        ],
        None,
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    // Baseline vsize is the fixture's oracle vsize (110); PQ vsize is 1027
    // (see the test above), both at 2 sat/vB.
    assert_eq!(
        row_after(&text, "fee (sat, 2 sat/vB)"),
        [(2 * fx.vsize).to_string().as_str(), "2,054"],
        "{text}"
    );
    // 2054 / 220 = 9.34.
    assert_eq!(
        text.lines().next(),
        Some("ml-dsa-44: 9.4x the weight, 9.3x the fee"),
        "{text}"
    );
}

#[test]
fn migrate_command_json_flag_prints_machine_readable_output() {
    let fx = p2wpkh_fixture();

    let output = run(
        &["migrate", "--scheme", "ml-dsa-44", "--json", &fx.hex],
        None,
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let json: serde_json::Value = serde_json::from_str(&stdout(&output)).expect("valid JSON");
    assert_eq!(json["migrated"]["weight"], 4107);
    assert_eq!(json["migrated"]["vsize"], 1027);
    assert_eq!(json["exceeds_relay_limit"], false);
    assert!(
        json["assumptions"]
            .as_array()
            .is_some_and(|a| !a.is_empty())
    );
    assert_eq!(json["inputs"][0]["spend_type"], "P2WPKH");
}

#[test]
fn migrate_command_json_reports_the_baseline_transaction_and_each_input_baseline_weight() {
    let fx = p2wpkh_fixture();
    let annex = fixture("p2tr-keypath-annex");

    let mapped = run(
        &["migrate", "--scheme", "ml-dsa-44", "--json", &fx.hex],
        None,
    );
    let unmapped = run(
        &["migrate", "--scheme", "ml-dsa-44", "--json", &annex.hex],
        None,
    );

    let mapped: serde_json::Value = serde_json::from_str(&stdout(&mapped)).expect("valid JSON");
    // The Oracle's numbers; stripped size from weight = 3 x stripped + total.
    assert_eq!(mapped["baseline"]["weight"], fx.weight);
    assert_eq!(mapped["baseline"]["vsize"], fx.vsize);
    assert_eq!(mapped["baseline"]["total_size"], fx.size);
    assert_eq!(
        mapped["baseline"]["stripped_size"],
        (fx.weight - fx.size) / 3
    );
    // Input weights as in the library's breakdown test: P2WPKH 271, P2TR
    // key-path with annex 234.
    assert_eq!(mapped["inputs"][0]["baseline_weight"], 271);
    let unmapped: serde_json::Value = serde_json::from_str(&stdout(&unmapped)).expect("valid JSON");
    assert_eq!(unmapped["inputs"][0]["baseline_weight"], 234);
    assert_eq!(unmapped["baseline"]["weight"], annex.weight);
}

#[test]
fn migrate_command_names_a_multisig_input_with_its_threshold() {
    let fx = fixture("p2wsh-multisig");

    let output = run(&["migrate", "--scheme", "ml-dsa-44", &fx.hex], None);

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    // Template weight hand-derived in pqweight::tests::migrate::
    // p2wsh_multisig_input_is_migrated_to_a_checksigadd_leaf_with_every_public_key.
    let line = input_line(&text, 0);
    assert!(line.contains("P2WSH multisig 2-of-3"), "{text}");
    assert!(line.contains("-> 8,999 WU"), "{text}");
}

#[test]
fn migrate_command_json_reports_the_multisig_threshold_as_its_own_object() {
    let fx = fixture("p2wsh-multisig");

    let output = run(
        &["migrate", "--scheme", "ml-dsa-44", "--json", &fx.hex],
        None,
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let json: serde_json::Value = serde_json::from_str(&stdout(&output)).expect("valid JSON");
    let input = &json["inputs"][0];
    assert_eq!(input["spend_type"], "P2WSH multisig");
    assert_eq!(input["threshold"]["m"], 2);
    assert_eq!(input["threshold"]["n"], 3);
    assert_eq!(input["template_weight"], 8999);
}

#[test]
fn migrate_command_json_has_no_threshold_for_a_single_key_input() {
    let fx = p2wpkh_fixture();

    let output = run(
        &["migrate", "--scheme", "ml-dsa-44", "--json", &fx.hex],
        None,
    );

    let json: serde_json::Value = serde_json::from_str(&stdout(&output)).expect("valid JSON");
    assert!(json["inputs"][0].get("threshold").is_none());
}

#[test]
fn migrate_command_rejects_an_unknown_scheme() {
    let fx = p2wpkh_fixture();

    let output = run(&["migrate", "--scheme", "rsa-2048", &fx.hex], None);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("rsa-2048"), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("slh-dsa-128f"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn migrate_command_rejects_a_bad_fee_rate() {
    let fx = p2wpkh_fixture();

    let output = run(
        &[
            "migrate",
            "--scheme",
            "ml-dsa-44",
            "--fee-rate",
            "-1",
            &fx.hex,
        ],
        None,
    );

    assert!(!output.status.success());
    assert!(stderr(&output).contains("fee"), "{}", stderr(&output));
}

#[test]
fn stdin_starting_with_a_byte_order_mark_is_read_as_if_it_had_none() {
    // Windows PowerShell 5.1 puts a UTF-8 BOM in front of whatever it pipes
    // into a program (`Get-Content tx.hex | pqweight weight`).
    let fx = p2wpkh_fixture();

    let output = run(&["weight"], Some(&format!("\u{feff}{}\r\n", fx.hex)));

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains(&format!("weight: {}", fx.weight)), "{text}");
}

#[test]
fn a_file_starting_with_a_byte_order_mark_is_read_as_if_it_had_none() {
    // Notepad and PowerShell's `Out-File -Encoding utf8` save UTF-8 with a BOM.
    let fx = p2wpkh_fixture();
    let path = scratch_file("bom");
    std::fs::write(&path, format!("\u{feff}{}\r\n{}\r\n", fx.hex, fx.hex)).unwrap();

    let output = run(
        &["aggregate", "--scheme", "ml-dsa-44", path.to_str().unwrap()],
        None,
    );
    std::fs::remove_file(&path).ok();

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("transactions parsed: 2"), "{text}");
    assert!(text.contains("parse errors: 0"), "{text}");
}

/// A path in the OS temp directory unique to this test process and name, so
/// parallel test runs never collide.
fn scratch_file(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "pqweight-cli-test-{name}-{}.txt",
        std::process::id()
    ))
}

#[test]
fn aggregate_command_sums_totals_over_a_multi_line_file() {
    let fx = p2wpkh_fixture();
    let path = scratch_file("sums-totals");
    // Two lines, the same fixture twice, so the expected sums are just double
    // the fixture's own already-verified numbers.
    std::fs::write(&path, format!("{}\n{}\n", fx.hex, fx.hex)).unwrap();

    let output = run(
        &["aggregate", "--scheme", "ml-dsa-44", path.to_str().unwrap()],
        None,
    );
    std::fs::remove_file(&path).ok();

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("transactions parsed: 2"), "{text}");
    assert!(text.contains("fully mapped: 2"), "{text}");
    assert!(text.contains("parse errors: 0"), "{text}");
    assert!(
        text.contains(&format!("baseline weight: {}", 2 * fx.weight)),
        "{text}"
    );
    // PQ weight per p2wpkh input at ML-DSA-44 is 4107 WU (see
    // pqweight::tests::migrate::p2wpkh_input_is_migrated_to_a_depth_one_p2mr_leaf_spend).
    assert!(
        text.contains(&format!("migrated weight: {}", 2 * 4107)),
        "{text}"
    );
}

#[test]
fn aggregate_command_reads_from_stdin_when_no_path_is_given() {
    let fx = p2wpkh_fixture();

    let output = run(
        &["aggregate", "--scheme", "ml-dsa-44"],
        Some(&format!("{}\n{}\n", fx.hex, fx.hex)),
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("transactions parsed: 2"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn aggregate_command_records_a_bad_line_without_aborting_the_batch() {
    let fx = p2wpkh_fixture();
    let path = scratch_file("bad-line");
    std::fs::write(&path, format!("{}\nzz\n{}\n", fx.hex, fx.hex)).unwrap();

    let output = run(
        &["aggregate", "--scheme", "ml-dsa-44", path.to_str().unwrap()],
        None,
    );
    std::fs::remove_file(&path).ok();

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("transactions parsed: 2"), "{text}");
    assert!(text.contains("parse errors: 1"), "{text}");
    assert!(text.contains("line 2"), "{text}");
}

#[test]
fn migrate_command_names_a_p2tr_single_key_leaf_input_and_states_its_output_assumption() {
    let fx = fixture("p2tr-scriptpath");

    let output = run(&["migrate", "--scheme", "ml-dsa-44", &fx.hex], None);

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    // Template weight hand-derived in pqweight::tests::migrate::
    // p2tr_single_key_leaf_is_migrated_with_the_pq_key_in_the_leaf_and_no_internal_key.
    let line = input_line(&text, 0);
    assert!(line.contains("P2TR script-path single-key"), "{text}");
    assert!(line.contains("-> 3,909 WU"), "{text}");
    assert!(text.contains("Merkle root directly"), "{text}");
}

#[test]
fn migrate_command_names_a_p2tr_multi_key_leaf_input_and_states_how_its_leaf_is_read() {
    let fx = fixture("p2tr-multi-a");

    let output = run(&["migrate", "--scheme", "ml-dsa-44", &fx.hex], None);

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    // Template weight hand-derived in pqweight::tests::migrate::
    // p2tr_multi_a_leaf_swaps_every_key_and_signature_and_keeps_the_empty_slot.
    let line = input_line(&text, 0);
    assert!(line.contains("P2TR script-path multi-key"), "{text}");
    assert!(line.contains("-> 8,967 WU"), "{text}");
    assert!(
        text.contains("every 32-byte push directly before CHECKSIG, CHECKSIGVERIFY or CHECKSIGADD is a public key"),
        "{text}"
    );

    let output = run(
        &["migrate", "--scheme", "ml-dsa-44", "--json", &fx.hex],
        None,
    );
    assert!(output.status.success(), "{}", stderr(&output));
    let json: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(
        json["inputs"][0]["spend_type"],
        "P2TR script-path multi-key"
    );
    assert!(json["inputs"][0].get("threshold").is_none(), "{json}");
    let assumptions = json["assumptions"].as_array().unwrap();
    assert!(
        assumptions
            .iter()
            .any(|a| a.as_str().unwrap().contains("CHECKSIGADD")),
        "{json}"
    );
}

#[test]
fn migrate_and_aggregate_explain_why_a_p2pk_spend_is_unmapped() {
    let p2pk = fixture("p2pk");

    let migrate = stdout(&run(&["migrate", "--scheme", "ml-dsa-44", &p2pk.hex], None));
    let aggregate = stdout(&run(
        &["aggregate", "--scheme", "ml-dsa-44"],
        Some(&format!("{}\n", p2pk.hex)),
    ));

    for text in [migrate, aggregate] {
        assert!(text.contains("\nnotes\n"), "{text}");
        assert!(text.contains("  - P2PK is unmapped:"), "{text}");
        assert!(
            text.contains("neither mainnet Coverage sample has one"),
            "{text}"
        );
        assert!(!text.contains("hash to swap"), "{text}");
        assert!(text.contains("pqweight move-cost"), "{text}");
    }
}

#[test]
fn migrate_prints_no_notes_when_nothing_needs_explaining() {
    let fx = p2wpkh_fixture();

    let text = stdout(&run(&["migrate", "--scheme", "ml-dsa-44", &fx.hex], None));

    assert!(!text.contains("notes"), "{text}");
}

#[test]
fn migrate_command_names_the_unmapped_reason_of_an_unmapped_input() {
    let fx = fixture("p2tr-keypath-annex");

    let human = run(&["migrate", "--scheme", "ml-dsa-44", &fx.hex], None);
    let json = run(
        &["migrate", "--scheme", "ml-dsa-44", "--json", &fx.hex],
        None,
    );

    let text = stdout(&human);
    assert!(
        input_line(&text, 0).contains("unmapped: P2TR key-path with annex"),
        "{text}"
    );
    // No migrated total, so nothing in the migrated column.
    assert_eq!(row_after(&text, "weight (WU)")[1], "-", "{text}");
    assert_eq!(
        text.lines().next(),
        Some("ml-dsa-44: no migrated total, 1 of 1 inputs unmapped"),
        "{text}"
    );
    let parsed: serde_json::Value = serde_json::from_str(&stdout(&json)).unwrap();
    assert_eq!(parsed["inputs"][0]["status"], "unmapped");
    assert_eq!(parsed["inputs"][0]["reason"], "P2TR key-path with annex");
}

/// The line for input `i` in `migrate`'s human output.
fn input_line(text: &str, i: usize) -> &str {
    let label = format!("#{i} ");
    text.lines()
        .find(|line| line.trim_start().starts_with(&label))
        .unwrap_or_else(|| {
            panic!(
                "no line for input {i} in:
{text}"
            )
        })
}

/// The whitespace-separated columns after `label` on the line that starts with
/// it, so the check doesn't depend on column padding.
fn row_after<'a>(text: &'a str, label: &str) -> Vec<&'a str> {
    let line = text
        .lines()
        .find(|line| line.trim_start().starts_with(label))
        .unwrap_or_else(|| panic!("no row for {label} in:\n{text}"));
    line.trim_start()[label.len()..]
        .split_whitespace()
        .collect()
}

#[test]
fn aggregate_command_prints_a_breakdown_by_spend_type_and_unmapped_reason() {
    let p2wpkh = p2wpkh_fixture();
    let key_path_annex = fixture("p2tr-keypath-annex");
    let path = scratch_file("breakdown");
    std::fs::write(
        &path,
        format!("{}\n{}\n{}\n", p2wpkh.hex, key_path_annex.hex, p2wpkh.hex),
    )
    .unwrap();

    let output = run(
        &["aggregate", "--scheme", "ml-dsa-44", path.to_str().unwrap()],
        None,
    );
    std::fs::remove_file(&path).ok();

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    // Input weights from the library's breakdown test: P2WPKH 271 each (template
    // 3941 each), P2TR key-path with annex 234. 542 / 776 = 69.8%,
    // 234 / 776 = 30.2%.
    // Columns: inputs, % inputs, today WU, % today, migrated WU, added WU,
    // % added (of all Added weight). 2 x (3941 - 271) = 7340 added.
    assert_eq!(
        row_after(&text, "P2WPKH"),
        ["2", "66.7%", "542", "69.8%", "7,882", "7,340", "100.0%"]
    );
    assert_eq!(
        row_after(&text, "P2TR key-path with annex"),
        ["1", "33.3%", "234", "30.2%", "-", "-", "-"]
    );
    // The partially mapped transaction's Oracle weight, 400 of 437 + 400 + 437
    // = 1274 baseline weight, is 31.4%.
    assert!(
        text.contains("partially mapped baseline weight: 400 (31.4% of baseline)"),
        "{text}"
    );
}

/// Each column's header ends where the column's values end (values are
/// right-aligned), so a reader can match numbers to headers by eye.
fn assert_header_lines_up(text: &str, header: &str, row_label: &str, columns: &[&str]) {
    let header_line = text
        .lines()
        .find(|line| line.trim_start().starts_with(header))
        .unwrap_or_else(|| {
            panic!(
                "no {header} header in:
{text}"
            )
        });
    let row_line = text
        .lines()
        .find(|line| line.trim_start().starts_with(row_label))
        .unwrap_or_else(|| {
            panic!(
                "no {row_label} row in:
{text}"
            )
        });
    let value_ends: Vec<usize> = row_line
        .char_indices()
        .filter(|&(i, c)| {
            c != ' ' && row_line[i + c.len_utf8()..].starts_with(' ')
                || i + c.len_utf8() == row_line.len()
        })
        .map(|(i, c)| i + c.len_utf8())
        .collect();
    for column in columns {
        let end = header_line
            .find(column)
            .unwrap_or_else(|| panic!("no {column} in {header_line}"))
            + column.len();
        assert!(
            value_ends.contains(&end),
            "{column} doesn't line up:
{header_line}
{row_line}"
        );
    }
}

#[test]
fn aggregate_command_tables_have_headers_lined_up_with_their_columns() {
    let (block_170, _) = block_fixture("block-170");
    let p2wpkh = p2wpkh_fixture();

    let output = run(
        &["aggregate", "--scheme", "ml-dsa-44", "--blocks"],
        Some(&format!(
            "{block_170}
"
        )),
    );
    let blocks = stdout(&output);
    let output = run(
        &["aggregate", "--scheme", "ml-dsa-44"],
        Some(&format!(
            "{}
",
            p2wpkh.hex
        )),
    );
    let text = stdout(&output);

    assert_header_lines_up(
        &text,
        "spend type",
        "P2WPKH",
        &[
            "inputs",
            "% inputs",
            "today WU",
            "% today",
            "migrated WU",
            "added WU",
            "% added",
        ],
    );
    assert_header_lines_up(
        &text,
        "key exposure",
        "Hashed until spend",
        &[
            "mapped",
            "today WU",
            "migrated WU",
            "added WU",
            "% added",
            "unmapped",
            "unmapped WU",
        ],
    );
    assert_header_lines_up(
        &blocks,
        "block hash",
        "00000000d1145790",
        &["txs", "today WU", "migrated WU", "x limit"],
    );
}

#[test]
fn aggregate_command_sorts_mapped_breakdown_rows_by_added_weight() {
    let p2wpkh = p2wpkh_fixture();
    let key_path = fixture("p2tr-keypath");
    let key_path_annex = fixture("p2tr-keypath-annex");
    let path = scratch_file("breakdown-added");
    std::fs::write(
        &path,
        format!(
            "{}
{}
{}
",
            p2wpkh.hex, key_path.hex, key_path_annex.hex
        ),
    )
    .unwrap();

    let output = run(
        &["aggregate", "--scheme", "ml-dsa-44", path.to_str().unwrap()],
        None,
    );
    std::fs::remove_file(&path).ok();

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    // Input weights: P2WPKH 271 -> 3941 (3670 added), P2TR key-path 41 x 4 +
    // witness 1 + (1 + 64) = 230 -> 3941 (3711 added), P2TR key-path with annex
    // Unmapped at 234. 735 baseline Input weight, 7381 Added weight in all.
    // P2WPKH is larger today but P2TR key-path adds more, so it comes first.
    assert_eq!(
        row_after(&text, "P2TR key-path"),
        ["1", "33.3%", "230", "31.3%", "3,941", "3,711", "50.3%"]
    );
    assert_eq!(
        row_after(&text, "P2WPKH"),
        ["1", "33.3%", "271", "36.9%", "3,941", "3,670", "49.7%"]
    );
    assert_eq!(
        row_after(&text, "P2TR key-path with annex"),
        ["1", "33.3%", "234", "31.8%", "-", "-", "-"]
    );
    let position = |label: &str| {
        text.lines()
            .position(|line| line.trim_start().starts_with(label))
            .unwrap()
    };
    assert!(position("P2TR key-path") < position("P2WPKH"), "{text}");
}

#[test]
fn migrate_json_fee_difference_is_negative_when_the_migrated_transaction_is_cheaper() {
    let p2pkh = fixture("p2pkh");

    let output = run(
        &[
            "migrate",
            "--scheme",
            "secp256k1",
            "--json",
            "--fee-rate",
            "10",
            &p2pkh.hex,
        ],
        None,
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let json: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
    // The Oracle's 188 vB today. Migrated: the 588 WU input becomes the P2MR
    // leaf spend's 299, so 752 - 588 + 299 = 463, + 2 for the segwit marker
    // and flag = 465 WU = 117 vB. 1,170 - 1,880 = -710.
    assert_eq!(
        json["fee"],
        serde_json::json!({"baseline": 1880, "pq": 1170, "difference": -710})
    );
}

#[test]
fn migrate_command_names_the_key_exposure_of_every_input() {
    // (fixture, text on its human input line, Key exposure). Weights and
    // reasons as in the tests above.
    let cases = [
        (
            "p2wpkh",
            "P2WPKH  271 -> 3,941 WU  key: Hashed until spend",
            "Hashed until spend",
        ),
        (
            "p2tr-keypath-annex",
            "key: Exposed in output",
            "Exposed in output",
        ),
    ];
    for (name, line, key_exposure) in cases {
        let fx = fixture(name);

        let human = run(&["migrate", "--scheme", "ml-dsa-44", &fx.hex], None);
        let json = run(
            &["migrate", "--scheme", "ml-dsa-44", "--json", &fx.hex],
            None,
        );

        let text = stdout(&human);
        assert!(input_line(&text, 0).contains(line), "{text}");
        let parsed: serde_json::Value = serde_json::from_str(&stdout(&json)).unwrap();
        assert_eq!(parsed["inputs"][0]["key_exposure"], key_exposure, "{name}");
    }
}

#[test]
fn aggregate_command_prints_added_weight_by_key_exposure() {
    let p2wpkh = p2wpkh_fixture();
    let key_path_annex = fixture("p2tr-keypath-annex");
    let path = scratch_file("exposure");
    std::fs::write(
        &path,
        format!("{}\n{}\n{}\n", p2wpkh.hex, key_path_annex.hex, p2wpkh.hex),
    )
    .unwrap();

    let output = run(
        &["aggregate", "--scheme", "ml-dsa-44", path.to_str().unwrap()],
        None,
    );
    std::fs::remove_file(&path).ok();

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    // Columns: mapped, today WU, migrated WU, added WU, % added (of all
    // Added weight), unmapped, unmapped WU (their baseline Input weight).
    // P2WPKH: 2 x 271 = 542 today, 2 x 3941 = 7882 migrated, 7340 added: all of it.
    // P2TR key-path with annex: Unmapped, 234.
    assert_eq!(
        row_after(&text, "Hashed until spend"),
        ["2", "542", "7,882", "7,340", "100.0%", "0", "0"]
    );
    assert_eq!(
        row_after(&text, "Exposed in output"),
        ["0", "0", "0", "0", "0.0%", "1", "234"]
    );
    assert_eq!(
        row_after(&text, "No key"),
        ["0", "0", "0", "0", "0.0%", "0", "0"]
    );
    assert_eq!(
        row_after(&text, "Undetermined"),
        ["0", "0", "0", "0", "0.0%", "0", "0"]
    );
}

/// The human `aggregate --scheme secp256k1` report on these Fixtures. At 64 /
/// 32 bytes a template can be smaller than today's spend: P2PKH goes from 588
/// WU to 299 (-289), P2WPKH from 271 to 299 (+28), P2TR key-path from 230 to
/// 299 (+69).
fn aggregate_at_secp256k1(fixtures: &[&str]) -> String {
    let sample: String = fixtures
        .iter()
        .map(|name| fixture(name).hex + "\n")
        .collect();
    let output = run(&["aggregate", "--scheme", "secp256k1"], Some(&sample));
    assert!(output.status.success(), "{}", stderr(&output));
    stdout(&output)
}

#[test]
fn aggregate_command_prints_no_added_shares_when_some_rows_shrink() {
    // Two P2TR key-paths and a P2PKH would share out 138 - 289 = -151; five
    // and a P2PKH, a positive 345 - 289 = 56 of which P2TR would be 616.1%.
    for (key_paths, added) in [(2, "138"), (5, "345")] {
        let mut fixtures = vec!["p2tr-keypath"; key_paths];
        fixtures.push("p2pkh");

        let text = aggregate_at_secp256k1(&fixtures);

        // Columns end: added WU, % added.
        assert_eq!(row_after(&text, "P2TR key-path")[5..], [added, "-"]);
        assert_eq!(row_after(&text, "P2PKH")[5..], ["-289", "-"]);
        // Columns: mapped, today, migrated, added WU, % added, unmapped (2).
        assert_eq!(row_after(&text, "Exposed in output")[3..5], [added, "-"]);
        assert_eq!(row_after(&text, "Hashed until spend")[3..5], ["-289", "-"]);
        assert_eq!(row_after(&text, "No key")[3..5], ["0", "-"]);
    }
}

#[test]
fn aggregate_command_prints_no_added_shares_when_every_row_shrinks() {
    let text = aggregate_at_secp256k1(&["p2pkh"]);

    // -289 of -289 is not "100.0%" of any added weight.
    assert_eq!(row_after(&text, "P2PKH")[5..], ["-289", "-"]);
    assert_eq!(row_after(&text, "Hashed until spend")[3..5], ["-289", "-"]);
}

#[test]
fn aggregate_command_still_prints_added_shares_when_every_row_grows() {
    let text = aggregate_at_secp256k1(&["p2tr-keypath", "p2wpkh"]);

    // 69 / 97 = 71.1%, 28 / 97 = 28.9%.
    assert_eq!(row_after(&text, "P2TR key-path")[5..], ["69", "71.1%"]);
    assert_eq!(row_after(&text, "P2WPKH")[5..], ["28", "28.9%"]);
    assert_eq!(row_after(&text, "Exposed in output")[3..5], ["69", "71.1%"]);
    assert_eq!(
        row_after(&text, "Hashed until spend")[3..5],
        ["28", "28.9%"]
    );
    assert_eq!(row_after(&text, "No key")[3..5], ["0", "0.0%"]);
}

#[test]
fn aggregate_command_judges_each_table_by_its_own_rows() {
    // P2PKH and P2WPKH are both Hashed until spend: 11 x 28 - 289 = 19 net. The
    // breakdown has a shrinking row, the key exposure table doesn't.
    let mut fixtures = vec!["p2wpkh"; 11];
    fixtures.push("p2pkh");

    let text = aggregate_at_secp256k1(&fixtures);

    assert_eq!(row_after(&text, "P2WPKH")[5..], ["308", "-"]);
    assert_eq!(row_after(&text, "P2PKH")[5..], ["-289", "-"]);
    assert_eq!(
        row_after(&text, "Hashed until spend")[3..5],
        ["19", "100.0%"]
    );
}

#[test]
fn migrate_json_lines_prints_one_migrate_json_object_per_line_of_a_file() {
    let wpkh = p2wpkh_fixture();
    let multisig = fixture("p2wsh-multisig");
    let path = scratch_file("json-lines");
    std::fs::write(&path, format!("{}\n{}\n", wpkh.hex, multisig.hex)).unwrap();

    let output = run(
        &[
            "migrate",
            "--scheme",
            "ml-dsa-44",
            "--json-lines",
            path.to_str().unwrap(),
        ],
        None,
    );
    std::fs::remove_file(&path).ok();

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "{text}");
    // Each line is what `migrate --json` prints for that transaction, with its
    // 1-indexed line number as the first field.
    for (number, (line, fx)) in lines.iter().zip([&wpkh, &multisig]).enumerate() {
        let single = run(
            &["migrate", "--scheme", "ml-dsa-44", "--json", &fx.hex],
            None,
        );
        let single = stdout(&single);
        let expected = format!(
            r#"{{"line":{},{}"#,
            number + 1,
            single.trim_end().strip_prefix('{').unwrap()
        );
        assert_eq!(*line, expected);
    }
    let first: serde_json::Value = serde_json::from_str(lines[0]).expect("valid JSON");
    assert_eq!(first["migrated"]["weight"], 4107);
}

#[test]
fn migrate_json_lines_reads_stdin_skips_blank_lines_and_reports_a_bad_line_in_place() {
    let fx = p2wpkh_fixture();

    let output = run(
        &["migrate", "--scheme", "ml-dsa-44", "--json-lines"],
        Some(&format!("{}\n\nzz\n{}\n", fx.hex, fx.hex)),
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    let lines: Vec<serde_json::Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).expect("valid JSON"))
        .collect();
    assert_eq!(lines.len(), 3, "{text}");
    assert_eq!(lines[0]["migrated"]["weight"], 4107);
    assert_eq!(lines[0]["line"], 1);
    // Line numbers count the blank line, as `aggregate`'s do.
    assert_eq!(lines[1]["line"], 3);
    assert!(
        lines[1]["error"]
            .as_str()
            .is_some_and(|e| e.contains("hex")),
        "{text}"
    );
    assert_eq!(lines[2]["migrated"]["weight"], 4107);
    assert_eq!(lines[2]["line"], 4);
}

#[test]
fn migrate_json_lines_fails_when_the_file_cannot_be_read() {
    let output = run(
        &[
            "migrate",
            "--scheme",
            "ml-dsa-44",
            "--json-lines",
            "no-such-file.txt",
        ],
        None,
    );

    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("no-such-file.txt"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn migrate_json_lines_with_a_path_and_a_hex_argument_is_a_usage_error() {
    let fx = p2wpkh_fixture();

    let output = run(
        &[
            "migrate",
            "--scheme",
            "ml-dsa-44",
            "--json-lines",
            "sample.txt",
            &fx.hex,
        ],
        None,
    );

    assert!(!output.status.success());
    assert!(stderr(&output).contains("usage"), "{}", stderr(&output));
}

/// The source line `migrate` and `aggregate` state for every ML-DSA Parameter set.
const ML_DSA_SOURCE: &str = "ML-DSA sizes are from FIPS 204 Table 2";

/// `aggregate`'s last assumption, whatever the scheme.
const TEMPLATE_POINTER: &str = "how each spend type migrates is assumed too, such as pricing a contract as one leaf, which usually overstates one whose branches would be split into separate leaves: `pqweight migrate` states those assumptions for a transaction, and docs/migration-templates.md has every layout";

fn aggregate_json(args: &[&str], lines: &str) -> serde_json::Value {
    let mut all = vec!["aggregate", "--scheme", "ml-dsa-44", "--json"];
    all.extend_from_slice(args);
    let output = run(&all, Some(lines));
    assert!(output.status.success(), "{}", stderr(&output));
    serde_json::from_str(&stdout(&output)).expect("valid JSON")
}

#[test]
fn aggregate_command_json_reports_totals_breakdown_key_exposure_and_errors() {
    let p2wpkh = p2wpkh_fixture();
    let key_path = fixture("p2tr-keypath");
    let key_path_annex = fixture("p2tr-keypath-annex");

    let mut json = aggregate_json(
        &["--fee-rate", "1.5"],
        &format!(
            "{}\n{}\n\nzz\n{}\n",
            p2wpkh.hex, key_path.hex, key_path_annex.hex
        ),
    );

    // Oracle weight/vsize: p2wpkh 437/110, p2tr-keypath 396/99,
    // p2tr-keypath-annex 400/100 (partially mapped). Migrated: 4107/1027 for
    // each of the first two (see migrate_command_prints_the_migrated_total_and_assumptions).
    // Fees at 1.5 sat/vB, rounded up per transaction: 165 + 149 + 150 = 464
    // today, 1541 + 1541 = 3082 migrated. Input weights as in
    // aggregate_command_sorts_mapped_breakdown_rows_by_added_weight.
    // Regimes: each migrated transaction is 4107/1027 (a), 3301/826 (b),
    // 1684/421 with 2423 pqdata bytes (c), hand-derived in the library's
    // migrate.rs. (b) fee 2 x 1239. Blocks needed is the exact
    // max(weight / 4,000,000, pqdata / 10,000,000): (a) 8214 / 4 M = 0.0020535,
    // (b) 6602 / 4 M = 0.0016505, (c) max(3368 / 4 M, 4846 / 10 M) = 0.000842.
    let errors = json
        .as_object_mut()
        .unwrap()
        .remove("errors")
        .expect("errors field");
    assert_eq!(
        json,
        serde_json::json!({
            "scheme": "ml-dsa-44",
            "post_quantum": true,
            "assumptions": [ML_DSA_SOURCE, TEMPLATE_POINTER],
            "signature_sizes": {"signature": 2420, "public_key": 1312},
            "fee_rate": 1.5,
            "counts": {"parsed": 3, "fully_mapped": 2, "partially_mapped": 1,
                       "unmapped_inputs": 1, "parse_errors": 1},
            "baseline": {"weight": 1233, "vsize": 309},
            "migrated": {"weight": 8214, "vsize": 2054},
            "partially_mapped": {"weight": 400, "vsize": 100},
            "fee": {"baseline": 464, "migrated": 3082},
            "regimes": [
                {"regime": "today", "weight": 8214, "vsize": 2054, "pqdata_bytes": 0,
                 "fee": 3082, "blocks_needed": 0.002_053_5},
                {"regime": "one_to_six", "weight": 6602, "vsize": 1652, "pqdata_bytes": 0,
                 "fee": 2478, "blocks_needed": 0.001_650_5},
                {"regime": "pqdata_area", "weight": 3368, "vsize": 842, "pqdata_bytes": 4846,
                 "fee": null, "blocks_needed": 0.000_842},
            ],
            "breakdown": [
                {"status": "mapped", "spend_type": "P2TR key-path",
                 "key_exposure": "Exposed in output", "inputs": 1,
                 "baseline_weight": 230, "migrated_weight": 3941, "added_weight": 3711},
                {"status": "mapped", "spend_type": "P2WPKH",
                 "key_exposure": "Hashed until spend", "inputs": 1,
                 "baseline_weight": 271, "migrated_weight": 3941, "added_weight": 3670},
                {"status": "unmapped", "reason": "P2TR key-path with annex",
                 "key_exposure": "Exposed in output", "inputs": 1, "baseline_weight": 234},
            ],
            "key_exposure": [
                {"key_exposure": "Exposed in output", "mapped_inputs": 1,
                 "baseline_weight": 230, "migrated_weight": 3941, "added_weight": 3711,
                 "unmapped_inputs": 1, "unmapped_baseline_weight": 234},
                {"key_exposure": "Hashed until spend", "mapped_inputs": 1,
                 "baseline_weight": 271, "migrated_weight": 3941, "added_weight": 3670,
                 "unmapped_inputs": 0, "unmapped_baseline_weight": 0},
                {"key_exposure": "No key", "mapped_inputs": 0,
                 "baseline_weight": 0, "migrated_weight": 0, "added_weight": 0,
                 "unmapped_inputs": 0, "unmapped_baseline_weight": 0},
                {"key_exposure": "Undetermined", "mapped_inputs": 0,
                 "baseline_weight": 0, "migrated_weight": 0, "added_weight": 0,
                 "unmapped_inputs": 0, "unmapped_baseline_weight": 0},
            ],
        })
    );
    // Line numbers count the blank line.
    assert_eq!(errors.as_array().map(Vec::len), Some(1), "{errors}");
    assert_eq!(errors[0]["line"], 4);
    assert!(
        errors[0]["message"]
            .as_str()
            .is_some_and(|m| m.contains("hex")),
        "{errors}"
    );
}

#[test]
fn aggregate_command_json_without_a_fee_rate_or_a_fully_mapped_transaction() {
    let key_path_annex = fixture("p2tr-keypath-annex");

    let json = aggregate_json(&[], &format!("{}\n", key_path_annex.hex));

    assert_eq!(json["fee_rate"], serde_json::Value::Null);
    assert!(json.get("fee").is_none(), "{json}");
    assert_eq!(json["migrated"], serde_json::Value::Null);
    assert_eq!(json["regimes"], serde_json::Value::Null);
    assert_eq!(json["counts"]["fully_mapped"], 0);
    assert_eq!(json["baseline"]["weight"], key_path_annex.weight);
    assert_eq!(json["errors"], serde_json::json!([]));
}

#[test]
fn aggregate_command_json_fee_is_null_when_nothing_is_fully_mapped() {
    let key_path_annex = fixture("p2tr-keypath-annex");

    let json = aggregate_json(&["--fee-rate", "2"], &format!("{}\n", key_path_annex.hex));

    assert_eq!(json["fee_rate"], 2);
    // Oracle vsize 100 at 2 sat/vB.
    assert_eq!(
        json["fee"],
        serde_json::json!({"baseline": 200, "migrated": null})
    );
}

/// Every Fixture's hex, one per line, in file-name order.
fn all_fixture_lines() -> String {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../pqweight/tests/fixtures");
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "hex"))
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|path| std::fs::read_to_string(path).unwrap().trim().to_string() + "\n")
        .collect()
}

#[test]
fn aggregate_json_breakdown_is_migrate_json_lines_inputs_grouped_by_kind() {
    use std::collections::BTreeMap;

    let lines = all_fixture_lines();
    for scheme in ["ml-dsa-44", "falcon-512", "slh-dsa-128s"] {
        let per_tx = run(
            &["migrate", "--scheme", scheme, "--json-lines"],
            Some(&lines),
        );
        let aggregate = run(&["aggregate", "--scheme", scheme, "--json"], Some(&lines));
        assert!(per_tx.status.success(), "{}", stderr(&per_tx));
        assert!(aggregate.status.success(), "{}", stderr(&aggregate));

        // Regroup every input by the fields that name its row, summing the rest
        // the way the breakdown documents it.
        let mut grouped: BTreeMap<String, serde_json::Value> = BTreeMap::new();
        for line in stdout(&per_tx).lines() {
            let tx: serde_json::Value = serde_json::from_str(line).unwrap();
            for input in tx["inputs"].as_array().unwrap() {
                let mut key = input.clone();
                let key_fields = key.as_object_mut().unwrap();
                let baseline = key_fields
                    .remove("baseline_weight")
                    .unwrap()
                    .as_i64()
                    .unwrap();
                let template = key_fields
                    .remove("template_weight")
                    .map(|w| w.as_i64().unwrap());
                let row = grouped.entry(key.to_string()).or_insert_with(|| {
                    let mut row = key.clone();
                    let fields = row.as_object_mut().unwrap();
                    fields.insert("inputs".into(), 0.into());
                    fields.insert("baseline_weight".into(), 0.into());
                    if template.is_some() {
                        fields.insert("migrated_weight".into(), 0.into());
                        fields.insert("added_weight".into(), 0.into());
                    }
                    row
                });
                let add = |row: &mut serde_json::Value, field: &str, by: i64| {
                    row[field] = (row[field].as_i64().unwrap() + by).into();
                };
                add(row, "inputs", 1);
                add(row, "baseline_weight", baseline);
                if let Some(template) = template {
                    add(row, "migrated_weight", template);
                    add(row, "added_weight", template - baseline);
                }
            }
        }

        let aggregate: serde_json::Value = serde_json::from_str(&stdout(&aggregate)).unwrap();
        let mut from_aggregate: Vec<serde_json::Value> =
            aggregate["breakdown"].as_array().unwrap().clone();
        let mut from_migrate: Vec<serde_json::Value> = grouped.into_values().collect();
        from_aggregate.sort_by_key(ToString::to_string);
        from_migrate.sort_by_key(ToString::to_string);
        assert!(
            from_migrate.len() > 5,
            "{scheme}: too few kinds to be a real check"
        );
        assert_eq!(from_aggregate, from_migrate, "{scheme}");
    }
}

fn snapshot_fixture_path() -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../pqweight/tests/fixtures/snapshot/regtest-utxo.dat")
        .to_string_lossy()
        .into_owned()
}

#[test]
fn move_cost_json_reports_each_exposed_type_with_dust_cut_and_total() {
    let output = run(&["move-cost", "--json", &snapshot_fixture_path()], None);

    assert!(output.status.success(), "stderr: {}", stderr(&output));
    let json: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(json["scanned"]["coins"], 118);
    assert_eq!(json["snapshot"]["coins"], 118);
    assert_eq!(
        json["snapshot"]["base_block_hash"].as_str().unwrap().len(),
        64
    );

    let rows = json["rows"].as_array().unwrap();
    let names: Vec<&str> = rows
        .iter()
        .map(|row| row["exposed_type"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "P2PK compressed",
            "P2PK uncompressed",
            "bare multisig",
            "bare multisig",
            "bare multisig",
            "bare multisig",
            "bare multisig",
            "P2TR"
        ]
    );
    assert_eq!(rows[2]["threshold"], serde_json::json!({"m": 1, "n": 1}));
    assert!(rows[0].get("threshold").is_none());

    let p2tr = &rows[7];
    assert_eq!(p2tr["all"]["coins"], 3);
    assert_eq!(p2tr["all"]["floor_weight"], 690);
    assert_eq!(p2tr["all"]["ceiling_weight"], 1_332);
    assert_eq!(p2tr["above_dust"]["coins"], 2);
    assert_eq!(p2tr["above_dust"]["floor_blocks"], 460.0 / 4_000_000.0);

    let floor_sum: u64 = rows
        .iter()
        .map(|row| row["all"]["floor_weight"].as_u64().unwrap())
        .sum();
    assert_eq!(json["total"]["all"]["floor_weight"], floor_sum);
    assert!(!json["assumptions"].as_array().unwrap().is_empty());
}

#[test]
fn move_cost_text_lists_rows_in_order_with_assumptions() {
    let output = run(&["move-cost", &snapshot_fixture_path()], None);

    assert!(output.status.success(), "stderr: {}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("coins scanned: 118"), "{text}");
    let position = |needle: &str| {
        text.find(needle)
            .unwrap_or_else(|| panic!("{needle:?} missing from:\n{text}"))
    };
    assert!(position("P2PK compressed") < position("P2PK uncompressed"));
    assert!(position("P2PK uncompressed") < position("bare multisig 1-of-1"));
    assert!(position("bare multisig 3-of-3") < position("P2TR"));
    assert!(position("coins of at least 546 sats:") > position("P2TR"));
    assert!(position("assumptions:") > position("coins of at least 546 sats:"));
}

#[test]
fn move_cost_on_a_file_that_is_not_a_snapshot_fails_with_the_reason() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../pqweight/tests/fixtures");
    let not_a_snapshot = dir.join("p2wpkh.hex");

    let output = run(&["move-cost", &not_a_snapshot.to_string_lossy()], None);

    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("not a UTXO snapshot"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn move_cost_without_a_path_prints_usage() {
    let output = run(&["move-cost"], None);

    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("pqweight move-cost"),
        "{}",
        stderr(&output)
    );
}

/// A block Fixture's hex and its known hash.
fn block_fixture(name: &str) -> (String, String) {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../pqweight/tests/fixtures/block");
    let hex = std::fs::read_to_string(dir.join(format!("{name}.hex"))).unwrap();
    let meta: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join(format!("{name}.json"))).unwrap())
            .unwrap();
    (
        hex.trim().to_string(),
        meta["oracle"]["hash"].as_str().unwrap().to_string(),
    )
}

#[test]
fn aggregate_blocks_prints_a_row_per_block_and_what_over_the_limit_means() {
    let (regtest, regtest_hash) = block_fixture("regtest-block");
    let (block_170, block_170_hash) = block_fixture("block-170");

    let output = run(
        &["aggregate", "--scheme", "ml-dsa-44", "--blocks"],
        Some(&format!("{regtest}\n{block_170}\n")),
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("transactions parsed: 5"), "{text}");
    let regtest_row = row_after(&text, &regtest_hash);
    assert_eq!(regtest_row[0], "3", "{text}");
    assert!(regtest_row[3].starts_with('x'), "{text}");
    // Block 170's P2PK spend is Unmapped: no migrated weight, and the count.
    let block_170_row = row_after(&text, &block_170_hash);
    assert_eq!(block_170_row[..4], ["2", "1,960", "-", "-"], "{text}");
    assert!(text.contains("1 partially mapped"), "{text}");
    assert!(text.contains("wouldn't fit in one block"), "{text}");
}

#[test]
fn aggregate_blocks_json_has_a_row_per_block() {
    let (regtest, regtest_hash) = block_fixture("regtest-block");
    let (block_170, block_170_hash) = block_fixture("block-170");

    let json = aggregate_json(&["--blocks"], &format!("{regtest}\n{block_170}\n"));

    let blocks = json["blocks"].as_array().unwrap();
    assert_eq!(blocks.len(), 2);
    assert_eq!(blocks[0]["hash"], regtest_hash.as_str());
    assert_eq!(blocks[0]["transactions"], 3);
    assert_eq!(blocks[0]["partially_mapped"], 0);
    let migrated = blocks[0]["migrated_weight"].as_u64().unwrap();
    let multiple = blocks[0]["migrated_limit_multiple"].as_f64().unwrap();
    let migrated = f64::from(u32::try_from(migrated).unwrap());
    assert!((multiple * 4_000_000.0 - migrated).abs() < 1e-6);
    assert_eq!(blocks[1]["hash"], block_170_hash.as_str());
    assert_eq!(blocks[1]["weight"], 1960);
    assert_eq!(blocks[1]["migrated_weight"], serde_json::Value::Null);
    assert_eq!(
        blocks[1]["migrated_limit_multiple"],
        serde_json::Value::Null
    );
    assert_eq!(blocks[1]["partially_mapped"], 1);
}

#[test]
fn aggregate_without_blocks_has_no_block_rows() {
    let json = aggregate_json(&[], &format!("{}\n", p2wpkh_fixture().hex));

    assert!(json.get("blocks").is_none(), "{json}");
}

#[test]
fn split_blocks_prints_each_transaction_and_each_block_hash_on_stderr() {
    let (regtest, regtest_hash) = block_fixture("regtest-block");
    let (block_170, block_170_hash) = block_fixture("block-170");

    let output = run(
        &["split-blocks"],
        Some(&format!("{regtest}\n\n{block_170}\n")),
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    let lines: Vec<&str> = text.lines().collect();
    // Every transaction of both blocks, in block order (the library's own
    // tests check `parse_block`'s split against Core and rust-bitcoin).
    let expected: Vec<String> = [&regtest, &block_170]
        .iter()
        .flat_map(|hex| {
            let bytes = (0..hex.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                .collect::<Vec<u8>>();
            pqweight::parse_block(&bytes).unwrap().transactions
        })
        .map(|tx| {
            tx.iter().fold(String::new(), |mut hex, byte| {
                let _ = write!(hex, "{byte:02x}");
                hex
            })
        })
        .collect();
    assert_eq!(lines, expected, "{text}");
    // Block 170's second transaction is the p2pk Fixture (Satoshi to Hal Finney).
    assert_eq!(lines[4], fixture("p2pk").hex);
    let err = stderr(&output);
    assert!(
        err.contains(&format!("{regtest_hash}: 3 transactions")),
        "{err}"
    );
    assert!(
        err.contains(&format!("{block_170_hash}: 2 transactions")),
        "{err}"
    );
}

#[test]
fn aggregating_split_blocks_gives_the_same_totals_as_aggregate_blocks() {
    let (regtest, _) = block_fixture("regtest-block");
    let (block_170, _) = block_fixture("block-170");
    let blocks = format!("{regtest}\n{block_170}\n");
    let split = run(&["split-blocks"], Some(&blocks));
    assert!(split.status.success(), "{}", stderr(&split));

    let by_transaction = aggregate_json(&["--fee-rate", "3"], &stdout(&split));
    let mut by_block = aggregate_json(&["--fee-rate", "3", "--blocks"], &blocks);

    by_block.as_object_mut().unwrap().remove("blocks");
    assert_eq!(by_block, by_transaction);
}

#[test]
fn split_blocks_stops_at_a_block_that_fails_verification() {
    let (regtest, _) = block_fixture("regtest-block");
    let (block_170, _) = block_fixture("block-170");
    // Flip the last hex digit: the last transaction's locktime.
    let mut corrupted = block_170.clone();
    let last = corrupted.pop().unwrap();
    corrupted.push(if last == '0' { '1' } else { '0' });

    let output = run(
        &["split-blocks"],
        Some(&format!("{regtest}\n{corrupted}\n")),
    );

    assert!(!output.status.success());
    assert_eq!(stdout(&output), "", "no partial output to feed other tools");
    let err = stderr(&output);
    assert!(err.contains("line 2"), "{err}");
    assert!(err.contains("merkle root mismatch"), "{err}");
}

#[test]
fn every_scheme_name_is_accepted_and_echoed_back() {
    let fx = p2wpkh_fixture();
    let stdin = format!("{}\n", fx.hex);

    let proposals = PROPOSAL_SCHEMES.map(|(scheme, ..)| scheme);
    for scheme in PARAMETER_SETS.into_iter().chain(proposals) {
        let output = run(&["aggregate", "--scheme", scheme, "--json"], Some(&stdin));
        assert!(output.status.success(), "{scheme}: {}", stderr(&output));
        let json: serde_json::Value = serde_json::from_str(&stdout(&output)).expect("valid JSON");
        assert_eq!(json["scheme"], scheme);
    }
}

#[test]
fn table_json_has_every_shape_and_signer_under_all_three_regimes() {
    let output = run(&["table", "--json"], None);

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let json: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
    let rows = json["rows"].as_array().unwrap();
    // 3 shapes × 13 signers (7 from the proposals, 6 parameter sets).
    assert_eq!(rows.len(), 39);
    let not_post_quantum: Vec<&str> = rows[..13]
        .iter()
        .filter(|row| row["post_quantum"] == false)
        .map(|row| row["signer"].as_str().unwrap())
        .collect();
    assert_eq!(not_post_quantum, ["secp256k1", "P-521"]);
    let first = &rows[7];
    assert_eq!(first["post_quantum"], true);
    assert_eq!(
        first["shape"],
        serde_json::json!({"inputs": 1, "outputs": 1})
    );
    assert_eq!(first["signer"], "ML-DSA-44");
    assert_eq!(first["baseline_weight"], 444);
    // The library test works this row out by hand: 4,155 WU today.
    assert_eq!(first["today"]["weight"], 4155);
    assert_eq!(first["today"]["ratio"], 9.36);
    assert!(first["one_to_six"]["fee"].is_u64());
    assert!(first["pqdata_area"]["fee"].is_null());
    assert!(first["pqdata_area"]["pqdata_bytes"].is_u64());
    assert_eq!(json["fee_rate"], 10);
}

#[test]
fn table_markdown_prints_the_markdown_table_unchanged() {
    // Captured from `pqweight table` before aligned output became the default.
    let golden = include_str!("fixtures/table.md");

    let output = run(&["table", "--markdown"], None);

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), golden);
}

#[test]
fn table_command_prints_aligned_columns_with_every_row_and_the_footnotes() {
    let output = run(&["table"], None);

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(!text.contains('|'), "markdown table syntax in:\n{text}");
    assert!(!text.contains('#'), "markdown heading in:\n{text}");
    // Each regime's table starts at its "(a)"/"(b)"/"(c)" heading line.
    let sections: Vec<&str> = text.split("\n(").skip(1).collect();
    assert_eq!(sections.len(), 3, "{text}");
    let numbers = ["Weight (WU)", "vsize (vB)", "Ratio", "Max txs/block"];
    for (section, extra) in sections.iter().zip([
        &["Fee (sat)"][..],
        &["Fee (sat)"],
        &["pqdata (bytes)", "Fee"],
    ]) {
        let columns: Vec<&str> = numbers.iter().chain(extra).copied().collect();
        assert_header_lines_up(section, "Shape", "1-in/1-out", &columns);
        // Signer names are text, so they start under their header instead.
        let header = section.lines().find(|l| l.contains("Signer")).unwrap();
        let row = section.lines().find(|l| l.contains("ML-DSA-44")).unwrap();
        assert_eq!(header.find("Signer"), row.find("ML-DSA-44"), "{section}");
    }
    let table_rows = text.lines().filter(|line| {
        let line = line.trim_start();
        line.starts_with("1-in") || line.starts_with("2-in")
    });
    // 39 rows in each of the three regime tables.
    assert_eq!(table_rows.count(), 3 * 39, "{text}");
    // secp256k1 and P-521 alone are marked, in every shape and regime.
    for signer in ["secp256k1", "P-521"] {
        let marked = format!("-out  {signer} (not post-quantum)  ");
        assert_eq!(text.matches(&marked).count(), 9, "{signer}:\n{text}");
    }
    for footnote in [
        "ajtowns",
        "sipa",
        "520",
        "6,000",
        "100 kB",
        "19e3902",
        "621d3bb",
        "Waystone",
        "hash_type",
        "Both SLH-DSA signatures",
        "UXMSS",
        "Falcon public keys",
    ] {
        assert!(text.contains(footnote), "missing {footnote:?} in:\n{text}");
    }
}

#[test]
fn migrate_command_json_prices_the_migrated_transaction_under_each_regime() {
    let multisig = fixture("p2wsh-multisig");
    let annex = fixture("p2tr-keypath-annex");

    let mapped = run(
        &["migrate", "--scheme", "ml-dsa-44", "--json", &multisig.hex],
        None,
    );
    let unmapped = run(
        &["migrate", "--scheme", "ml-dsa-44", "--json", &annex.hex],
        None,
    );

    let mapped: serde_json::Value = serde_json::from_str(&stdout(&mapped)).expect("valid JSON");
    // Hand-derived in the library's migrate.rs
    // (multisig_spend_counts_every_pq_signature_under_each_regime).
    assert_eq!(
        mapped["regimes"],
        serde_json::json!({
            "today": {"weight": 9165, "vsize": 2292, "pqdata_bytes": 0},
            "one_to_six": {"weight": 7552, "vsize": 1888, "pqdata_bytes": 0},
            "pqdata_area": {"weight": 4319, "vsize": 1080, "pqdata_bytes": 4846},
        })
    );
    let unmapped: serde_json::Value = serde_json::from_str(&stdout(&unmapped)).expect("valid JSON");
    assert_eq!(unmapped["regimes"], serde_json::Value::Null);
}

#[test]
fn aggregate_command_prints_a_row_per_pricing_regime() {
    let p2wpkh = p2wpkh_fixture();
    let multisig = fixture("p2wsh-multisig");

    let output = run(
        &["aggregate", "--scheme", "ml-dsa-44", "--fee-rate", "1.5"],
        Some(&format!(
            "{}
{}
",
            p2wpkh.hex, multisig.hex
        )),
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    // Totals as in the library's
    // regimes_sum_fully_mapped_transactions_each_rounded_and_priced_on_its_own.
    // Columns: WU, vsize, fee sat, pqdata bytes, blocks (to 0.1, rounded half
    // up); (c) has no fee.
    assert_eq!(
        row_after(&text, "(a) today"),
        ["13,272", "3,319", "4,979", "0", "0.0"]
    );
    assert_eq!(
        row_after(&text, "(b) 1:6 signature bytes"),
        ["10,853", "2,714", "4,071", "0", "0.0"]
    );
    assert_eq!(
        row_after(&text, "(c) pqdata area"),
        ["6,003", "1,501", "-", "7,269", "0.0"]
    );
}

/// The first column of the comparison under its header, in order.
const COMPARISON: [&str; 14] = [
    "today",
    "secp256k1 (not post-quantum)",
    "p521 (not post-quantum)",
    "shrincs-k1",
    "shrincs-stateless",
    "p521-shrincs-k1",
    "p521-shrincs-stateless",
    "not in a current proposal",
    "ml-dsa-44",
    "ml-dsa-65",
    "ml-dsa-87",
    "falcon-512",
    "slh-dsa-128s",
    "slh-dsa-128f",
];

/// The first column of the comparison's rows, below the header and up to the
/// blank line that ends them.
fn comparison_labels(text: &str) -> Vec<&str> {
    text.lines()
        .skip_while(|line| !line.contains("weight (WU)"))
        .skip(1)
        .take_while(|line| !line.is_empty())
        .map(|line| line.split("  ").next().unwrap())
        .collect()
}

/// `scheme` as human output prints it.
fn label(scheme: &str) -> String {
    match scheme {
        "secp256k1" | "p521" => format!("{scheme} (not post-quantum)"),
        _ => scheme.to_string(),
    }
}

/// Every scheme the comparison has a row for.
const COMPARED: [&str; 12] = [
    "secp256k1",
    "p521",
    "shrincs-k1",
    "shrincs-stateless",
    "p521-shrincs-k1",
    "p521-shrincs-stateless",
    "ml-dsa-44",
    "ml-dsa-65",
    "ml-dsa-87",
    "falcon-512",
    "slh-dsa-128s",
    "slh-dsa-128f",
];

/// Every Parameter set `--scheme` accepts.
const PARAMETER_SETS: [&str; 6] = [
    "ml-dsa-44",
    "ml-dsa-65",
    "ml-dsa-87",
    "falcon-512",
    "slh-dsa-128s",
    "slh-dsa-128f",
];

/// A number as printed, with its thousands commas removed.
fn number(cell: &str) -> u64 {
    cell.replace(',', "")
        .parse()
        .unwrap_or_else(|_| panic!("not a number: {cell}"))
}

#[test]
fn bare_hex_compares_every_proposed_key_type_then_the_parameter_sets() {
    let fx = p2wpkh_fixture();

    let output = run(&["--fee-rate", "10", &fx.hex], None);

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    // Today's row: the Oracle's weight and vsize, fee 10 sat/vB x vsize.
    let today = row_after(&text, "today");
    assert_eq!(
        (
            number(today[0]),
            number(today[1]),
            today[2],
            number(today[3])
        ),
        (fx.weight, fx.vsize, "1.0x", fx.vsize * 10),
        "{text}"
    );
    assert_eq!(comparison_labels(&text), COMPARISON, "{text}");
    for scheme in COMPARED {
        let json = run(
            &[
                "migrate",
                "--scheme",
                scheme,
                "--fee-rate",
                "10",
                "--json",
                &fx.hex,
            ],
            None,
        );
        let json: serde_json::Value = serde_json::from_str(&stdout(&json)).unwrap();
        let human = stdout(&run(&["migrate", "--scheme", scheme, &fx.hex], None));
        // migrate's summary line: "<scheme>: 9.3x the weight".
        let summary_ratio = human
            .lines()
            .next()
            .and_then(|line| line.strip_prefix(&format!("{}: ", label(scheme))))
            .and_then(|rest| rest.strip_suffix(" the weight"))
            .unwrap_or_else(|| panic!("unexpected summary in:\n{human}"));

        let row = row_after(&text, &label(scheme));
        assert_eq!(
            (number(row[0]), number(row[1]), row[2], number(row[3])),
            (
                json["migrated"]["weight"].as_u64().unwrap(),
                json["migrated"]["vsize"].as_u64().unwrap(),
                summary_ratio,
                json["fee"]["pq"].as_u64().unwrap(),
            ),
            "{scheme} in:\n{text}"
        );
    }
    assert!(text.contains("pqweight table"), "{text}");
}

#[test]
fn bare_hex_on_a_partially_mapped_transaction_prints_added_weight_of_the_mapped_inputs_only() {
    let fx = fixture("bare-multisig");

    // A fee rate is given, but a fee for part of a transaction means nothing.
    let output = run(&["--fee-rate", "10", &fx.hex], None);

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert_eq!(
        text.lines().next(),
        Some("no migrated total: 1 of 2 inputs unmapped (bare multisig)"),
        "{text}"
    );
    assert!(
        text.contains("added weight of the 1 mapped input"),
        "{text}"
    );
    assert!(!text.contains("sat"), "no fee column:\n{text}");
    assert_eq!(comparison_labels(&text), COMPARISON[1..], "{text}");
    for scheme in COMPARED {
        let json = run(&["migrate", "--scheme", scheme, "--json", &fx.hex], None);
        let json: serde_json::Value = serde_json::from_str(&stdout(&json)).unwrap();
        let added: i64 = json["inputs"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|input| input["status"] == "mapped")
            .map(|input| {
                input["template_weight"].as_i64().unwrap()
                    - input["baseline_weight"].as_i64().unwrap()
            })
            .sum();

        let row = row_after(&text, &label(scheme));
        let shown: i64 = row[0].replace(',', "").parse().unwrap();
        // Negative for secp256k1 and P-521: the mapped input is a P2PKH one,
        // whose signature and key move from the scriptSig to the witness.
        assert_eq!(shown, added, "{scheme} in:\n{text}");
    }
}

#[test]
fn bare_hex_with_no_mapped_input_explains_why_and_prints_no_added_weight() {
    let fx = fixture("p2pk");

    let output = run(&[&fx.hex], None);

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert_eq!(
        text.lines().next(),
        Some("no migrated total: 1 of 1 inputs unmapped (P2PK)"),
        "{text}"
    );
    assert!(
        text.contains("P2PK is unmapped: no template covers it"),
        "{text}"
    );
    assert!(!text.contains("added weight"), "nothing is mapped:\n{text}");
}

#[test]
fn bare_hex_with_a_scheme_prints_exactly_what_migrate_prints() {
    let fx = p2wpkh_fixture();

    let front = run(
        &["--scheme", "ml-dsa-44", "--fee-rate", "2.5", &fx.hex],
        None,
    );
    let migrate = run(
        &[
            "migrate",
            "--scheme",
            "ml-dsa-44",
            "--fee-rate",
            "2.5",
            &fx.hex,
        ],
        None,
    );

    assert!(front.status.success(), "{}", stderr(&front));
    assert_eq!(stdout(&front), stdout(&migrate));
}

#[test]
fn bare_hex_with_json_fails_and_points_to_migrate_json() {
    let fx = p2wpkh_fixture();

    let output = run(&["--json", &fx.hex], None);

    assert!(!output.status.success());
    assert!(stdout(&output).is_empty());
    assert!(
        stderr(&output).contains("migrate --json"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn bare_flags_with_no_hex_read_the_transaction_from_stdin() {
    let fx = p2wpkh_fixture();

    let from_stdin = run(&["--fee-rate", "10"], Some(&format!("{}\n", fx.hex)));
    let from_argument = run(&["--fee-rate", "10", &fx.hex], None);

    assert!(from_stdin.status.success(), "{}", stderr(&from_stdin));
    assert_eq!(stdout(&from_stdin), stdout(&from_argument));
}

#[test]
fn no_arguments_prints_the_help_on_stdout_and_fails() {
    let output = run(&[], None);

    assert!(!output.status.success());
    let text = stdout(&output);
    assert!(text.contains("pqweight <txid>"), "{text}");
    assert!(text.contains("pqweight table"), "{text}");
    assert!(stderr(&output).is_empty(), "{}", stderr(&output));
}

#[test]
fn help_flags_print_the_same_help_as_no_arguments_and_succeed() {
    let no_arguments = stdout(&run(&[], None));

    for flag in ["--help", "-h"] {
        let output = run(&[flag], None);

        assert!(output.status.success(), "{flag}: {}", stderr(&output));
        assert_eq!(stdout(&output), no_arguments, "{flag}");
    }
}

#[test]
fn a_dash_reads_the_transaction_from_stdin() {
    let fx = p2wpkh_fixture();

    let from_stdin = run(&["-"], Some(&format!("{}\n", fx.hex)));
    let from_argument = run(&[&fx.hex], None);

    assert!(from_stdin.status.success(), "{}", stderr(&from_stdin));
    assert_eq!(stdout(&from_stdin), stdout(&from_argument));
}

#[test]
fn an_unknown_flag_fails_with_its_name_and_the_usage() {
    let fx = p2wpkh_fixture();
    let cases: [(&[&str], &str); 6] = [
        (&["--json-lines"], "--json-lines"),
        (&["weight", "--jsn", &fx.hex], "--jsn"),
        (&["migrate", "--scheme", "ml-dsa-44", "--jsn"], "--jsn"),
        (
            &["aggregate", "--scheme", "ml-dsa-44", "--blcoks"],
            "--blcoks",
        ),
        (&["move-cost", "--jsn"], "--jsn"),
        (&["table", "--jsn"], "--jsn"),
    ];

    for (args, flag) in cases {
        let output = run(args, Some(&fx.hex));

        assert!(!output.status.success(), "{args:?}");
        let text = stderr(&output);
        assert!(
            text.contains(&format!("unknown flag {flag}")),
            "{args:?}: {text}"
        );
        assert!(text.contains("usage:"), "{args:?}: {text}");
    }
}

#[test]
fn an_unknown_command_fails_with_its_name_and_the_usage() {
    let fx = p2wpkh_fixture();
    let cases: [(&[&str], &str); 7] = [
        (&["wieght"], "wieght"),
        (&["wieght", &fx.hex], "wieght"),
        (&["wieght", "--json"], "wieght"),
        (&["--fee-rate", "10", "tabel"], "tabel"),
        (&["move_cost"], "move_cost"),
        (&["migrate2"], "migrate2"),
        // A Parameter set without `--scheme` in front of it.
        (&["ml-dsa-44", &fx.hex], "ml-dsa-44"),
    ];

    for (args, command) in cases {
        let output = run(args, None);

        assert!(!output.status.success(), "{args:?}");
        let text = stderr(&output);
        assert!(
            text.contains(&format!("unknown command {command}")),
            "{args:?}: {text}"
        );
        assert!(text.contains("usage:"), "{args:?}: {text}");
    }
}

#[test]
fn a_bad_hex_argument_still_says_where_the_hex_is_invalid() {
    // Digits make it hex that went wrong, not a command name.
    let output = run(&["0200zz00"], None);

    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("invalid hex at position 4"),
        "{}",
        stderr(&output)
    );

    // A word made only of hex digits is read as hex too, not as a command.
    let output = run(&["face"], None);

    assert!(!output.status.success());
    let text = stderr(&output);
    assert!(!text.contains("unknown command"), "{text}");
}

#[test]
fn a_dash_reads_stdin_for_commands_that_take_a_path() {
    let lines = format!("{}\n", p2wpkh_fixture().hex);

    let from_dash = run(&["aggregate", "--scheme", "ml-dsa-44", "-"], Some(&lines));
    let from_nothing = run(&["aggregate", "--scheme", "ml-dsa-44"], Some(&lines));

    assert!(from_dash.status.success(), "{}", stderr(&from_dash));
    assert_eq!(stdout(&from_dash), stdout(&from_nothing));
}

#[test]
fn a_flag_before_a_command_says_to_put_flags_after_it() {
    let fx = p2wpkh_fixture();

    for args in [
        &["--fee-rate", "10", "weight", &fx.hex][..],
        &[
            "--api",
            "http://localhost:1",
            "migrate",
            "--scheme",
            "ml-dsa-44",
        ][..],
    ] {
        let output = run(args, None);

        assert!(!output.status.success(), "{args:?}");
        let text = stderr(&output);
        assert!(
            text.contains("put flags after the command name"),
            "{args:?}: {text}"
        );
        assert!(!text.contains("unknown command"), "{args:?}: {text}");
    }
}

/// The custom label and Assumptions line for ML-DSA-44's sizes, given as
/// `--sig-bytes 2420 --pk-bytes 1312` (FIPS 204 Table 2).
const CUSTOM_ML_DSA_44: [&str; 4] = ["--sig-bytes", "2420", "--pk-bytes", "1312"];
const CUSTOM_ML_DSA_44_LABEL: &str = "custom (2420 B sig, 1312 B pk)";
const CUSTOM_ML_DSA_44_ASSUMPTION: &str = "signature size 2420 bytes and public key size 1312 bytes are user-supplied, not taken from any spec";

#[test]
fn migrate_with_ml_dsa_44_sizes_given_by_hand_matches_migrate_with_ml_dsa_44() {
    // A single-key input and a multisig one, which pushes every key.
    for name in ["p2wpkh", "p2wsh-multisig"] {
        let fx = fixture(name);
        let mut args = vec!["migrate"];
        args.extend(CUSTOM_ML_DSA_44);
        args.extend(["--fee-rate", "2", &fx.hex]);

        let custom = run(&args, None);
        let builtin = run(
            &[
                "migrate",
                "--scheme",
                "ml-dsa-44",
                "--fee-rate",
                "2",
                &fx.hex,
            ],
            None,
        );

        assert!(custom.status.success(), "{name}: {}", stderr(&custom));
        let custom = stdout(&custom);
        assert!(
            custom.starts_with(&format!("{CUSTOM_ML_DSA_44_LABEL}: ")),
            "{name}: {custom}"
        );
        let assumption = format!("  - {CUSTOM_ML_DSA_44_ASSUMPTION}\n");
        assert!(custom.contains(&assumption), "{name}: {custom}");
        // Only the label and the line about where the sizes come from differ.
        assert_eq!(
            custom
                .replacen(CUSTOM_ML_DSA_44_LABEL, "ml-dsa-44", 1)
                .replacen(CUSTOM_ML_DSA_44_ASSUMPTION, ML_DSA_SOURCE, 1),
            stdout(&builtin),
            "{name}"
        );
    }
}

#[test]
fn migrate_json_with_ml_dsa_44_sizes_given_by_hand_differs_only_in_scheme_and_assumptions() {
    let fx = fixture("p2wsh-multisig");
    let mut args = vec!["migrate", "--json"];
    args.extend(CUSTOM_ML_DSA_44);
    args.extend(["--fee-rate", "2", &fx.hex]);

    let custom = run(&args, None);
    let builtin = run(
        &[
            "migrate",
            "--scheme",
            "ml-dsa-44",
            "--json",
            "--fee-rate",
            "2",
            &fx.hex,
        ],
        None,
    );

    assert!(custom.status.success(), "{}", stderr(&custom));
    let mut custom: serde_json::Value = serde_json::from_str(&stdout(&custom)).unwrap();
    let mut builtin: serde_json::Value = serde_json::from_str(&stdout(&builtin)).unwrap();
    assert_eq!(custom["scheme"], "custom");
    assert_eq!(builtin["scheme"], "ml-dsa-44");
    let sizes = serde_json::json!({"signature": 2420, "public_key": 1312});
    assert_eq!(custom["signature_sizes"], sizes);
    assert_eq!(builtin["signature_sizes"], sizes);
    // Each states where its sizes come from, in the same place.
    for (json, source) in [
        (&mut custom, CUSTOM_ML_DSA_44_ASSUMPTION),
        (&mut builtin, ML_DSA_SOURCE),
    ] {
        let assumptions = json["assumptions"].as_array_mut().unwrap();
        let position = assumptions
            .iter()
            .position(|a| a == source)
            .expect("the line about the sizes");
        assumptions[position] = "sizes".into();
    }
    custom["scheme"] = builtin["scheme"].clone();
    assert_eq!(custom["post_quantum"], serde_json::Value::Null);
    custom["post_quantum"] = builtin["post_quantum"].clone();
    assert_eq!(custom, builtin);
}

#[test]
fn migrate_json_lines_names_the_scheme_and_its_sizes_on_every_line() {
    let fx = p2wpkh_fixture();
    let lines = format!("{}\n{}\n", fx.hex, fx.hex);

    let mut args = vec!["migrate", "--json-lines"];
    args.extend(CUSTOM_ML_DSA_44);
    let custom = run(&args, Some(&lines));
    let falcon = run(
        &["migrate", "--scheme", "falcon-512", "--json-lines"],
        Some(&lines),
    );

    assert!(custom.status.success(), "{}", stderr(&custom));
    for line in stdout(&custom).lines() {
        let json: serde_json::Value = serde_json::from_str(line).unwrap();
        assert_eq!(json["scheme"], "custom", "{line}");
        assert_eq!(json["signature_sizes"]["signature"], 2420, "{line}");
        assert_eq!(json["signature_sizes"]["public_key"], 1312, "{line}");
    }
    // Falcon-512: 666-byte padded signature (round-3 spec Table 3.3), 897-byte key.
    for line in stdout(&falcon).lines() {
        let json: serde_json::Value = serde_json::from_str(line).unwrap();
        assert_eq!(json["scheme"], "falcon-512", "{line}");
        assert_eq!(
            json["signature_sizes"],
            serde_json::json!({"signature": 666, "public_key": 897}),
            "{line}"
        );
    }
}

#[test]
fn aggregate_with_ml_dsa_44_sizes_given_by_hand_matches_aggregate_with_ml_dsa_44() {
    // The input of aggregate_command_json_reports_totals_breakdown_key_exposure_and_errors:
    // fully mapped, partially mapped and a bad line.
    let lines = format!(
        "{}
{}

zz
{}
",
        p2wpkh_fixture().hex,
        fixture("p2tr-keypath").hex,
        fixture("p2tr-keypath-annex").hex
    );
    let custom_args = |json: bool| {
        let mut args = vec!["aggregate", "--fee-rate", "1.5"];
        args.extend(CUSTOM_ML_DSA_44);
        if json {
            args.push("--json");
        }
        args
    };

    let custom = run(&custom_args(false), Some(&lines));
    let builtin = run(
        &["aggregate", "--scheme", "ml-dsa-44", "--fee-rate", "1.5"],
        Some(&lines),
    );
    let custom_json = run(&custom_args(true), Some(&lines));
    let builtin_json = run(
        &[
            "aggregate",
            "--scheme",
            "ml-dsa-44",
            "--fee-rate",
            "1.5",
            "--json",
        ],
        Some(&lines),
    );

    // Human: the built-in output with its own name and the user-supplied line.
    assert!(custom.status.success(), "{}", stderr(&custom));
    let custom = stdout(&custom);
    let builtin = stdout(&builtin);
    let (custom_name, custom_rest) = custom.split_once('\n').unwrap();
    let (builtin_name, builtin_rest) = builtin.split_once('\n').unwrap();
    assert_eq!(custom_name, "scheme: custom (2420 B sig, 1312 B pk)");
    assert_eq!(builtin_name, "scheme: ml-dsa-44");
    assert_eq!(
        custom_rest,
        builtin_rest.replace(ML_DSA_SOURCE, CUSTOM_ML_DSA_44_ASSUMPTION)
    );
    // JSON: only the scheme, whether it is post-quantum and the assumptions differ.
    assert!(custom_json.status.success(), "{}", stderr(&custom_json));
    let mut custom_json: serde_json::Value = serde_json::from_str(&stdout(&custom_json)).unwrap();
    let builtin_json: serde_json::Value = serde_json::from_str(&stdout(&builtin_json)).unwrap();
    assert_eq!(custom_json["scheme"], "custom");
    custom_json["scheme"] = "ml-dsa-44".into();
    assert_eq!(custom_json["post_quantum"], serde_json::Value::Null);
    custom_json["post_quantum"] = true.into();
    assert_eq!(
        custom_json["assumptions"],
        serde_json::json!([CUSTOM_ML_DSA_44_ASSUMPTION, TEMPLATE_POINTER])
    );
    custom_json["assumptions"] = serde_json::json!([ML_DSA_SOURCE, TEMPLATE_POINTER]);
    assert_eq!(custom_json, builtin_json);
}

#[test]
fn custom_sizes_that_are_incomplete_mixed_with_a_scheme_or_out_of_range_are_rejected() {
    let fx = p2wpkh_fixture();
    // (flags, what the error must name).
    let cases: [(&[&str], &[&str]); 14] = [
        // Neither: the error offers both ways.
        (&[], &["--scheme", "--sig-bytes", "--pk-bytes"]),
        (&["--sig-bytes", "2420"], &["--pk-bytes"]),
        (&["--pk-bytes", "1312"], &["--sig-bytes"]),
        (
            &[
                "--scheme",
                "ml-dsa-44",
                "--sig-bytes",
                "2420",
                "--pk-bytes",
                "1312",
            ],
            &["--scheme", "--sig-bytes"],
        ),
        (
            &["--scheme", "ml-dsa-44", "--pk-bytes", "1312"],
            &["--scheme", "--pk-bytes"],
        ),
        (
            &["--sig-bytes", "0", "--pk-bytes", "1312"],
            &["--sig-bytes", "\"0\""],
        ),
        (
            &["--sig-bytes", "-1", "--pk-bytes", "1312"],
            &["--sig-bytes", "\"-1\""],
        ),
        (
            &["--sig-bytes", "1.5", "--pk-bytes", "1312"],
            &["--sig-bytes", "\"1.5\""],
        ),
        (
            &["--sig-bytes", "abc", "--pk-bytes", "1312"],
            &["--sig-bytes", "\"abc\""],
        ),
        // A whole number, written as digits only.
        (
            &["--sig-bytes", "+5", "--pk-bytes", "1312"],
            &["--sig-bytes", "\"+5\""],
        ),
        // 4,000,000 is the most that fits in a block; one more is too big.
        (
            &["--sig-bytes", "4000001", "--pk-bytes", "1312"],
            &["--sig-bytes", "\"4000001\""],
        ),
        (
            &["--sig-bytes", "2420", "--pk-bytes", "0"],
            &["--pk-bytes", "\"0\""],
        ),
        (
            &["--pk-bytes", "1312", "--sig-bytes"],
            &["--sig-bytes needs a value"],
        ),
        (
            &["--sig-bytes", "2420", "--pk-bytes"],
            &["--pk-bytes needs a value"],
        ),
    ];
    for (flags, named) in cases {
        let mut args = vec!["migrate", &fx.hex];
        args.extend(flags);

        let output = run(&args, None);

        assert!(!output.status.success(), "{flags:?}");
        let err = stderr(&output);
        for name in named {
            assert!(err.contains(name), "{flags:?}: {err}");
        }
    }
    // The bounds themselves are accepted.
    let output = run(
        &[
            "migrate",
            "--sig-bytes",
            "1",
            "--pk-bytes",
            "4000000",
            &fx.hex,
        ],
        None,
    );
    assert!(output.status.success(), "{}", stderr(&output));
    // `aggregate` parses the same flags.
    let output = run(&["aggregate", "--sig-bytes", "2420"], Some(&fx.hex));
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("--pk-bytes"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn help_shows_custom_sizes_on_migrate_and_aggregate_and_what_pk_bytes_means() {
    let text = stdout(&run(&["--help"], None));

    for command in ["pqweight migrate ", "pqweight aggregate "] {
        let usage: Vec<&str> = text
            .lines()
            .filter(|line| line.trim_start().starts_with(command))
            .collect();
        assert!(!usage.is_empty(), "{command}: {text}");
        for line in usage {
            assert!(line.contains("--sig-bytes <N> --pk-bytes <M>"), "{line}");
        }
    }
    assert!(
        text.contains("public key bytes as pushed on-chain"),
        "{text}"
    );
}

#[test]
fn custom_sizes_at_falcon_512_sizes_never_get_the_falcon_padding_line() {
    let fx = p2wpkh_fixture();

    let output = run(
        &[
            "migrate",
            "--sig-bytes",
            "666",
            "--pk-bytes",
            "897",
            &fx.hex,
        ],
        None,
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(
        text.contains("signature size 666 bytes and public key size 897 bytes are user-supplied"),
        "{text}"
    );
    assert!(!text.contains("Falcon-512 signatures are padded"), "{text}");
}

/// SHRINCS stateful at k=1, the README's example of user-supplied sizes.
const SHRINCS_K1: [&str; 4] = ["--sig-bytes", "548", "--pk-bytes", "48"];
const SHRINCS_K1_LABEL: &str = "custom (548 B sig, 48 B pk)";
const SHRINCS_K1_ASSUMPTION: &str = "signature size 548 bytes and public key size 48 bytes are user-supplied, not taken from any spec";

#[test]
fn bare_hex_with_custom_sizes_adds_a_last_row_with_the_numbers_migrate_reports() {
    let fx = p2wpkh_fixture();
    let sizes = SHRINCS_K1;

    let output = run(&[&sizes[..], &["--fee-rate", "10", &fx.hex]].concat(), None);

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    let json = run(
        &[
            &["migrate"],
            &sizes[..],
            &["--fee-rate", "10", "--json", &fx.hex],
        ]
        .concat(),
        None,
    );
    let json: serde_json::Value = serde_json::from_str(&stdout(&json)).unwrap();
    let row = row_after(&text, SHRINCS_K1_LABEL);
    assert_eq!(
        (number(row[0]), number(row[1]), number(row[3])),
        (
            json["migrated"]["weight"].as_u64().unwrap(),
            json["migrated"]["vsize"].as_u64().unwrap(),
            json["fee"]["pq"].as_u64().unwrap(),
        ),
        "{text}"
    );
    // After every other row, under its own heading: the tool can't say
    // whether a proposal has these sizes.
    let mut expected = COMPARISON.to_vec();
    expected.extend(["user-supplied", SHRINCS_K1_LABEL]);
    assert_eq!(comparison_labels(&text), expected, "{text}");
    // The user-supplied line once, below the table.
    assert_eq!(text.matches(SHRINCS_K1_ASSUMPTION).count(), 1, "{text}");
    assert!(
        text.find(SHRINCS_K1_ASSUMPTION) > text.find(SHRINCS_K1_LABEL),
        "{text}"
    );
}

#[test]
fn bare_hex_with_custom_sizes_on_a_partially_mapped_transaction_lists_the_custom_added_weight() {
    let fx = fixture("bare-multisig");
    let sizes = SHRINCS_K1;

    let output = run(&[&sizes[..], &[fx.hex.as_str()]].concat(), None);

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    let json = run(
        &[&["migrate"], &sizes[..], &["--json", &fx.hex]].concat(),
        None,
    );
    let json: serde_json::Value = serde_json::from_str(&stdout(&json)).unwrap();
    let added: u64 = json["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|input| input["status"] == "mapped")
        .map(|input| {
            input["template_weight"].as_u64().unwrap() - input["baseline_weight"].as_u64().unwrap()
        })
        .sum();
    assert_eq!(
        number(row_after(&text, SHRINCS_K1_LABEL)[0]),
        added,
        "{text}"
    );
    assert_eq!(text.matches(SHRINCS_K1_ASSUMPTION).count(), 1, "{text}");
}

#[test]
fn bare_hex_with_custom_sizes_and_no_mapped_input_states_no_user_supplied_sizes() {
    let fx = fixture("p2pk");

    let output = run(&[&SHRINCS_K1[..], &[fx.hex.as_str()]].concat(), None);

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(!text.contains("custom"), "{text}");
    assert!(!text.contains("user-supplied"), "{text}");
}

#[test]
fn help_shows_custom_sizes_on_the_front_door_and_that_they_add_a_row() {
    let text = stdout(&run(&["--help"], None));

    let front_door = text
        .lines()
        .find(|line| line.starts_with("usage: pqweight "))
        .unwrap_or_else(|| panic!("no usage line in:\n{text}"));
    assert!(
        front_door.contains("--sig-bytes <N> --pk-bytes <M>"),
        "{front_door}"
    );
    assert!(text.contains("adds a row"), "{text}");
}

/// Each proposal `--scheme` name, its signature and key bytes as pushed, and
/// whether it is post-quantum. From the new-key-types spec, decisions 4 and 5.
const PROPOSAL_SCHEMES: [(&str, &str, &str, bool); 7] = [
    ("secp256k1", "64", "32", false),
    ("p521", "132", "66", false),
    ("shrincs-k1", "548", "48", true),
    ("shrincs-k5", "612", "48", true),
    ("shrincs-stateless", "5777", "48", true),
    ("p521-shrincs-k1", "679", "115", true),
    ("p521-shrincs-stateless", "5908", "115", true),
];

#[test]
fn migrate_with_a_proposal_scheme_gives_the_weights_of_its_sizes() {
    let fx = fixture("bare-multisig");
    let p2wpkh = p2wpkh_fixture();

    for (scheme, signature, public_key, post_quantum) in PROPOSAL_SCHEMES {
        for hex in [&p2wpkh.hex, &fx.hex] {
            let named = run(
                &[
                    "migrate",
                    "--scheme",
                    scheme,
                    "--fee-rate",
                    "10",
                    "--json",
                    hex,
                ],
                None,
            );
            let custom = run(
                &[
                    "migrate",
                    "--sig-bytes",
                    signature,
                    "--pk-bytes",
                    public_key,
                    "--fee-rate",
                    "10",
                    "--json",
                    hex,
                ],
                None,
            );
            assert!(named.status.success(), "{}", stderr(&named));
            let named: serde_json::Value = serde_json::from_str(&stdout(&named)).unwrap();
            let custom: serde_json::Value = serde_json::from_str(&stdout(&custom)).unwrap();
            assert_eq!(named["scheme"], scheme);
            for field in ["signature_sizes", "inputs", "baseline", "migrated", "fee"] {
                assert_eq!(named[field], custom[field], "{scheme} {field}");
            }
            assert_eq!(named["post_quantum"], post_quantum, "{scheme}");
            assert_eq!(custom["post_quantum"], serde_json::Value::Null);
            // User-supplied sizes are priced as post-quantum ones.
            if post_quantum {
                assert_eq!(named["regimes"], custom["regimes"], "{scheme}");
            }
        }

        let text = stdout(&run(&["migrate", "--scheme", scheme, &p2wpkh.hex], None));
        assert!(text.starts_with(&format!("{}: ", label(scheme))), "{text}");
        // The front door with --scheme is migrate.
        let front_door = stdout(&run(&["--scheme", scheme, &p2wpkh.hex], None));
        assert_eq!(front_door, text);
    }
}

const SHRINCS_SOURCE: &str =
    "SHRINCS sizes are from draft BIP 363 (bitcoin/bips PR #2407 at commit 19e3902, 2026-12-18)";
const HASHSTONE_COMMIT: &str = "bitcoin-hashstone/bips PR #4 at commit 621d3bb, 2026-12-22";
const NO_HASH_TYPE: &str =
    "no signature carries a hash_type byte, which both current proposals make optional";
const SHRINCS_STATEFUL_ASSUMPTION: &str = "every key makes its k-th signature (k = {k}), and a stateful SHRINCS signature grows 16 bytes per earlier signature; this assumes an unbalanced tree that can make at least {min_signatures} signatures, because a key's last signature is the same size as the one before it";

#[test]
fn migrate_with_a_proposal_scheme_states_where_its_sizes_come_from() {
    let fx = p2wpkh_fixture();
    let k = |k: u64| {
        SHRINCS_STATEFUL_ASSUMPTION
            .replace("{k}", &k.to_string())
            .replace("{min_signatures}", &(k + 1).to_string())
    };
    let (k1, k5) = (k(1), k(5));
    let waystone = "from Waystone's proposal text (2026-12-17) only";
    // What each scheme's assumption lines must say, then must not.
    let cases: [(&str, &[&str], &[&str]); 7] = [
        (
            "secp256k1",
            &[HASHSTONE_COMMIT, "BIP 340", "secp256k1 is not post-quantum"],
            &["SHRINCS", "Waystone"],
        ),
        (
            "p521",
            &[
                HASHSTONE_COMMIT,
                "P-521 is not post-quantum",
                // The other proposal's encoding, and why it doesn't matter.
                "Waystone's own P-521 key is 131 and 67 bytes, the same weight in a wallet spend",
            ],
            &["SHRINCS"],
        ),
        (
            "shrincs-k1",
            &[SHRINCS_SOURCE, HASHSTONE_COMMIT, &k1],
            &["P-521", "Waystone"],
        ),
        ("shrincs-k5", &[SHRINCS_SOURCE, HASHSTONE_COMMIT, &k5], &[]),
        (
            "shrincs-stateless",
            &[SHRINCS_SOURCE, HASHSTONE_COMMIT],
            &["k-th signature"],
        ),
        (
            "p521-shrincs-k1",
            &[SHRINCS_SOURCE, waystone, "131 + 548", "1 + 66 + 48", &k1],
            &["not post-quantum", "Hashstone"],
        ),
        (
            "p521-shrincs-stateless",
            &[SHRINCS_SOURCE, waystone, "131 + 5777", "1 + 66 + 48"],
            &["k-th signature", "not post-quantum"],
        ),
    ];
    for (scheme, stated, absent) in cases {
        let text = stdout(&run(&["migrate", "--scheme", scheme, &fx.hex], None));
        let json = stdout(&run(
            &["migrate", "--scheme", scheme, "--json", &fx.hex],
            None,
        ));
        let json: serde_json::Value = serde_json::from_str(&json).unwrap();
        let lines = json["assumptions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|line| line.as_str().unwrap())
            .collect::<Vec<_>>()
            .join("\n");

        for part in stated.iter().chain([&NO_HASH_TYPE]) {
            assert_eq!(text.matches(part).count(), 1, "{scheme} {part:?}: {text}");
            assert_eq!(lines.matches(part).count(), 1, "{scheme} {part:?}: {lines}");
        }
        for part in absent
            .iter()
            .chain(&["Falcon-512 signatures are padded", "user-supplied"])
        {
            assert!(!lines.contains(part), "{scheme} {part:?}: {lines}");
        }
    }
}

#[test]
fn an_unknown_scheme_lists_every_name_but_the_comparison_leaves_shrincs_k5_out() {
    let fx = p2wpkh_fixture();

    let unknown = stderr(&run(&["migrate", "--scheme", "shrincs", &fx.hex], None));
    let comparison = stdout(&run(&[&fx.hex], None));

    assert!(
        unknown.ends_with(
            "expected one of secp256k1, p521, shrincs-k1, shrincs-k5, shrincs-stateless, p521-shrincs-k1, p521-shrincs-stateless, ml-dsa-44, ml-dsa-65, ml-dsa-87, falcon-512, slh-dsa-128s, slh-dsa-128f\n"
        ),
        "{unknown}"
    );
    assert!(!comparison.contains("shrincs-k5"), "{comparison}");
}

#[test]
fn aggregate_names_its_scheme_and_marks_it_when_it_is_not_post_quantum() {
    let stdin = format!("{}\n", p2wpkh_fixture().hex);

    for (scheme, .., post_quantum) in PROPOSAL_SCHEMES {
        let text = stdout(&run(&["aggregate", "--scheme", scheme], Some(&stdin)));
        let json = run(&["aggregate", "--scheme", scheme, "--json"], Some(&stdin));
        let json: serde_json::Value = serde_json::from_str(&stdout(&json)).unwrap();

        let first = text.lines().next().unwrap();
        assert_eq!(first, format!("scheme: {}", label(scheme)));
        assert_eq!(first.contains("not post-quantum"), !post_quantum);
        assert_eq!(json["post_quantum"], post_quantum, "{scheme}");
    }
}

#[test]
fn aggregate_states_where_a_schemes_sizes_come_from_and_where_the_template_assumptions_are() {
    let stdin = format!("{}\n", p2wpkh_fixture().hex);

    for (scheme, source) in [
        ("p521", HASHSTONE_COMMIT),
        ("shrincs-k1", SHRINCS_SOURCE),
        (
            "p521-shrincs-k1",
            "from Waystone's proposal text (2026-12-17) only",
        ),
        ("falcon-512", "Falcon-512 signatures are padded"),
        ("falcon-512", "from the Falcon round-3 spec, Table 3.3"),
        ("ml-dsa-87", ML_DSA_SOURCE),
        ("slh-dsa-128s", "SLH-DSA sizes are from FIPS 205 Table 2"),
    ] {
        let text = stdout(&run(&["aggregate", "--scheme", scheme], Some(&stdin)));
        let json = run(&["aggregate", "--scheme", scheme, "--json"], Some(&stdin));
        let json: serde_json::Value = serde_json::from_str(&stdout(&json)).unwrap();

        assert_eq!(text.matches(source).count(), 1, "{scheme}: {text}");
        let listed = json["assumptions"].to_string();
        assert_eq!(listed.matches(source).count(), 1, "{scheme}: {listed}");

        let last = text.lines().last().unwrap();
        assert_eq!(last, format!("  - {TEMPLATE_POINTER}"), "{scheme}");
        let last = json["assumptions"].as_array().unwrap().last().unwrap();
        assert_eq!(last, TEMPLATE_POINTER, "{scheme}");
    }
}

#[test]
fn a_partially_mapped_migrate_still_marks_a_scheme_that_is_not_post_quantum() {
    let fx = fixture("bare-multisig");

    let text = stdout(&run(&["migrate", "--scheme", "p521", &fx.hex], None));

    assert_eq!(
        text.lines().next(),
        Some("p521 (not post-quantum): no migrated total, 1 of 2 inputs unmapped"),
        "{text}"
    );
}

#[test]
fn help_lists_every_scheme_name() {
    let text = stdout(&run(&["--help"], None));

    let proposals = PROPOSAL_SCHEMES.map(|(scheme, ..)| scheme);
    for scheme in PARAMETER_SETS.into_iter().chain(proposals) {
        assert!(text.contains(&label(scheme)), "{scheme}: {text}");
    }
}
