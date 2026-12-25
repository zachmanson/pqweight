//! Fetching by txid, against a stub explorer on localhost. No test here touches
//! the network: every run passes `--api` (or `PQWEIGHT_API`) pointing at a
//! [`Stub`], and txids come from `rust-bitcoin`, not from pqweight.

use std::fmt::Write as _;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

/// A raw transaction from a Fixture.
fn fixture_hex(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../pqweight/tests/fixtures")
        .join(format!("{name}.hex"));
    std::fs::read_to_string(path).unwrap().trim().to_string()
}

fn decode_hex(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}

fn encode_hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    })
}

fn transaction(hex: &str) -> bitcoin::Transaction {
    bitcoin::consensus::deserialize(&decode_hex(hex)).unwrap()
}

fn txid_of(hex: &str) -> String {
    transaction(hex).compute_txid().to_string()
}

fn weight_of(hex: &str) -> u64 {
    transaction(hex).weight().to_wu()
}

/// A canned HTTP response.
#[derive(Clone)]
struct Response {
    status: u16,
    body: String,
}

/// A stub explorer: answers each path it knows with its canned response and
/// everything else with 404, for as long as the test process runs.
struct Stub {
    url: String,
}

impl Stub {
    fn serve(routes: Vec<(String, Response)>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut request_line = String::new();
                if reader.read_line(&mut request_line).is_err() {
                    continue;
                }
                // Skip the headers; a GET has no body.
                let mut header = String::new();
                while reader.read_line(&mut header).is_ok_and(|n| n > 2) {
                    header.clear();
                }
                let path = request_line.split_whitespace().nth(1).unwrap_or("");
                let response = routes.iter().find(|(route, _)| route == path).map_or_else(
                    || Response {
                        status: 404,
                        body: "Transaction not found".to_string(),
                    },
                    |(_, response)| response.clone(),
                );
                let _ = write!(
                    stream,
                    "HTTP/1.1 {} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    response.status,
                    response.body.len(),
                    response.body
                );
            }
        });
        Self { url }
    }

    /// An explorer that has `served_hex` under `txid`, reporting `fee` and
    /// `weight` for it.
    fn explorer(txid: &str, served_hex: &str, fee: u64, weight: u64) -> Self {
        let ok = |body: String| Response { status: 200, body };
        Self::serve(vec![
            (format!("/tx/{txid}/hex"), ok(served_hex.to_string())),
            (
                format!("/tx/{txid}"),
                ok(format!(
                    r#"{{"txid":"{txid}","fee":{fee},"weight":{weight},"status":{{"confirmed":true}}}}"#
                )),
            ),
        ])
    }

    /// An explorer that serves the Fixture `name` honestly, with `fee`.
    fn honest(name: &str, fee: u64) -> (Self, String) {
        let hex = fixture_hex(name);
        let txid = txid_of(&hex);
        (Self::explorer(&txid, &hex, fee, weight_of(&hex)), txid)
    }
}

/// Runs the binary with `PQWEIGHT_API` set to `env_api`, or unset.
fn run(args: &[&str], env_api: Option<&str>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_pqweight"));
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    match env_api {
        Some(api) => command.env("PQWEIGHT_API", api),
        None => command.env_remove("PQWEIGHT_API"),
    };
    command.output().unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

fn source_line(api: &str) -> String {
    format!("fetched from {api}; txid checked, witness not verified")
}

/// Asserts `fetched` succeeded and printed exactly what `from_hex` printed,
/// then the line saying it came from `api`.
fn assert_is_hex_output_plus_source(fetched: &Output, from_hex: &Output, api: &str) {
    assert!(fetched.status.success(), "{}", stderr(fetched));
    assert_eq!(
        stdout(fetched),
        format!("{}\n{}\n", stdout(from_hex).trim_end(), source_line(api))
    );
}

#[test]
fn weight_of_a_txid_is_the_hex_output_plus_where_it_came_from() {
    let (stub, txid) = Stub::honest("p2wpkh", 1_000);

    let fetched = run(&["weight", "--api", &stub.url, &txid], None);
    let from_hex = run(&["weight", &fixture_hex("p2wpkh")], None);

    assert_is_hex_output_plus_source(&fetched, &from_hex, &stub.url);
}

#[test]
fn migrate_of_a_txid_is_the_hex_output_plus_where_it_came_from() {
    let (stub, txid) = Stub::honest("p2wpkh", 1_000);
    let args = ["migrate", "--scheme", "ml-dsa-44", "--fee-rate", "2"];

    let fetched = run(&[&args[..], &["--api", &stub.url, &txid]].concat(), None);
    let from_hex = run(
        &[&args[..], &[fixture_hex("p2wpkh").as_str()]].concat(),
        None,
    );

    assert_is_hex_output_plus_source(&fetched, &from_hex, &stub.url);
}

/// The cells of the row starting with `label`.
fn row<'a>(text: &'a str, label: &str) -> Vec<&'a str> {
    text.lines()
        .find(|line| line.split_whitespace().next() == Some(label))
        .unwrap_or_else(|| panic!("no {label} row in:\n{text}"))
        .split_whitespace()
        .collect()
}

#[test]
fn bare_txid_prices_every_parameter_set_at_the_paid_fee_rate() {
    // 1,000 sat paid for 110 vB: 9.0909... sat/vB.
    let (stub, txid) = Stub::honest("p2wpkh", 1_000);

    let output = run(&["--api", &stub.url, &txid], None);

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(
        text.contains("fee (sat, explorer says paid 9.09 sat/vB)"),
        "{text}"
    );
    // Today's fee is exactly what was paid, not 110 x 9.09 = 999.9 rounded.
    assert_eq!(row(&text, "today").last(), Some(&"1,000"));
    // 1,000 x 1,027 / 110 = 9,336.4 and 1,000 x 485 / 110 = 4,409.1, rounded up.
    assert_eq!(row(&text, "ml-dsa-44").last(), Some(&"9,337"));
    assert_eq!(row(&text, "falcon-512").last(), Some(&"4,410"));
    assert!(
        text.trim_end().ends_with(&format!(
            "fetched from {}; txid checked, witness and fee not verified",
            stub.url
        )),
        "{text}"
    );
}

#[test]
fn bare_txid_with_custom_sizes_prices_the_custom_row_at_the_paid_fee_rate() {
    // 1,000 sat paid for 110 vB, as above.
    let (stub, txid) = Stub::honest("p2wpkh", 1_000);

    let output = run(
        &[
            "--sig-bytes",
            "548",
            "--pk-bytes",
            "49",
            "--api",
            &stub.url,
            &txid,
        ],
        None,
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    let custom = text
        .lines()
        .find(|line| line.starts_with("custom (548 B sig, 49 B pk)"))
        .unwrap_or_else(|| panic!("no custom row in:\n{text}"));
    // The custom witness is 1 + (3 + 548) + (1 + 51) + (1 + 33) = 638, so the
    // transaction weighs 166 + 164 + 638 = 968 WU, 242 vB: 1,000 x 242 / 110 =
    // 2,200 exactly.
    assert_eq!(custom.split_whitespace().last(), Some("2,200"), "{text}");
    assert!(
        text.trim_end().ends_with(&format!(
            "fetched from {}; txid checked, witness and fee not verified",
            stub.url
        )),
        "{text}"
    );
}

#[test]
fn bare_txid_with_a_fee_rate_is_the_hex_output_plus_where_it_came_from() {
    let (stub, txid) = Stub::honest("p2wpkh", 1_000);

    let fetched = run(&["--fee-rate", "3", "--api", &stub.url, &txid], None);
    let from_hex = run(&["--fee-rate", "3", &fixture_hex("p2wpkh")], None);

    assert_is_hex_output_plus_source(&fetched, &from_hex, &stub.url);
}

/// Asserts the run failed cleanly (exit 1, not a panic) with one line on
/// stderr containing `expected`, and returns that line.
fn one_line_error(output: &Output, expected: &str) -> String {
    let err = stderr(output);
    assert_eq!(output.status.code(), Some(1), "{err}");
    assert!(stdout(output).is_empty(), "{}", stdout(output));
    assert_eq!(err.lines().count(), 1, "{err}");
    assert!(err.contains(expected), "{err}");
    err
}

#[test]
fn a_txid_whose_served_bytes_hash_to_another_txid_is_rejected() {
    let txid = txid_of(&fixture_hex("p2wpkh"));
    let other = fixture_hex("p2pkh");
    let stub = Stub::explorer(&txid, &other, 1_000, weight_of(&other));

    let output = run(&["weight", "--api", &stub.url, &txid], None);

    let err = one_line_error(&output, "returned the wrong transaction");
    assert!(err.contains(&stub.url), "{err}");
    assert!(err.contains(&txid_of(&other)), "{err}");
}

#[test]
fn a_changed_witness_is_accepted_because_the_txid_does_not_cover_it() {
    let hex = fixture_hex("p2wpkh");
    let txid = txid_of(&hex);
    // Flip one bit of the witness's public key, a few bytes before the
    // 4-byte locktime. Same length, same txid, different witness.
    let mut bytes = decode_hex(&hex);
    let at = bytes.len() - 4 - 5;
    bytes[at] ^= 1;
    let changed = encode_hex(&bytes);
    assert_eq!(txid_of(&changed), txid);
    assert_ne!(
        transaction(&changed).compute_wtxid(),
        transaction(&hex).compute_wtxid()
    );
    let stub = Stub::explorer(&txid, &changed, 1_000, weight_of(&changed));

    let output = run(&["weight", "--api", &stub.url, &txid], None);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("witness not verified"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn a_txid_the_explorer_does_not_have_is_reported_as_not_found() {
    let stub = Stub::serve(vec![]);
    let txid = txid_of(&fixture_hex("p2wpkh"));

    let output = run(&["--api", &stub.url, &txid], None);

    let err = one_line_error(&output, "not found");
    assert!(err.contains(&txid) && err.contains(&stub.url), "{err}");
    // A base URL missing its `/api` 404s too, so the error says to check it.
    assert!(
        err.contains(&format!("is {} a mempool/esplora API base?", stub.url)),
        "{err}"
    );
}

#[test]
fn an_explorer_that_cannot_be_reached_is_one_line_naming_it() {
    // A port that was free a moment ago and has nothing listening now.
    let url = {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        format!("http://{}", listener.local_addr().unwrap())
    };
    let txid = txid_of(&fixture_hex("p2wpkh"));

    let output = run(&["weight", "--api", &url, &txid], None);

    one_line_error(&output, &format!("could not reach {url}"));
}

#[test]
fn an_explorer_that_serves_something_other_than_hex_is_one_line_naming_it() {
    let txid = txid_of(&fixture_hex("p2wpkh"));
    let stub = Stub::explorer(&txid, "<html>rate limited</html>", 1_000, 436);

    let output = run(&["weight", "--api", &stub.url, &txid], None);

    one_line_error(&output, "isn't transaction hex");
}

#[test]
fn an_explorer_whose_reported_weight_disagrees_with_its_bytes_is_rejected() {
    let hex = fixture_hex("p2wpkh");
    let txid = txid_of(&hex);
    let stub = Stub::explorer(&txid, &hex, 1_000, weight_of(&hex) + 1);

    let output = run(&["weight", "--api", &stub.url, &txid], None);

    one_line_error(&output, "inconsistent");
}

#[test]
fn the_api_flag_beats_the_environment_variable() {
    let (stub, txid) = Stub::honest("p2wpkh", 1_000);
    let nowhere = Stub::serve(vec![]);

    let flag_wins = run(&["weight", "--api", &stub.url, &txid], Some(&nowhere.url));
    let env_only = run(&["weight", &txid], Some(&stub.url));

    assert!(flag_wins.status.success(), "{}", stderr(&flag_wins));
    assert!(stdout(&flag_wins).contains(&source_line(&stub.url)));
    assert!(env_only.status.success(), "{}", stderr(&env_only));
    assert!(stdout(&env_only).contains(&source_line(&stub.url)));
}

#[test]
fn json_output_of_a_txid_is_the_hex_json_with_the_source_on_stderr() {
    let (stub, txid) = Stub::honest("p2wpkh", 1_000);

    let fetched = run(&["weight", "--json", "--api", &stub.url, &txid], None);
    let from_hex = run(&["weight", "--json", &fixture_hex("p2wpkh")], None);

    assert!(fetched.status.success(), "{}", stderr(&fetched));
    assert_eq!(stdout(&fetched), stdout(&from_hex));
    assert!(stderr(&fetched).contains(&source_line(&stub.url)));
}

#[test]
fn json_lines_is_hex_only_so_api_is_an_error() {
    let output = run(
        &[
            "migrate",
            "--scheme",
            "ml-dsa-44",
            "--json-lines",
            "--api",
            "http://x",
        ],
        None,
    );

    one_line_error(&output, "--json-lines reads hex only");
}

#[test]
fn a_txid_on_stdin_is_fetched_like_a_txid_argument() {
    let (stub, txid) = Stub::honest("p2wpkh", 1_000);
    let mut child = Command::new(env!("CARGO_BIN_EXE_pqweight"))
        .args(["weight", "--api", &stub.url])
        .env_remove("PQWEIGHT_API")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // What `echo <txid> | pqweight weight` sends.
    writeln!(child.stdin.take().unwrap(), "{txid}").unwrap();
    let from_stdin = child.wait_with_output().unwrap();

    let from_argument = run(&["weight", "--api", &stub.url, &txid], None);

    assert!(from_stdin.status.success(), "{}", stderr(&from_stdin));
    assert_eq!(stdout(&from_stdin), stdout(&from_argument));
}

#[test]
fn a_trailing_slash_on_the_api_url_is_dropped() {
    let (stub, txid) = Stub::honest("p2wpkh", 1_000);

    let output = run(&["weight", "--api", &format!("{}/", stub.url), &txid], None);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).ends_with(&format!("{}\n", source_line(&stub.url))));
}

#[test]
fn an_explorer_that_reports_more_than_all_bitcoin_as_the_fee_is_rejected() {
    // 21 million BTC is 2,100,000,000,000,000 sat; one more can't be a fee.
    // u64::MAX once overflowed the fee rate and panicked.
    let hex = fixture_hex("p2wpkh");
    let txid = txid_of(&hex);
    for fee in [2_100_000_000_000_001, u64::MAX] {
        let stub = Stub::explorer(&txid, &hex, fee, weight_of(&hex));

        let output = run(&["--api", &stub.url, &txid], None);

        let err = one_line_error(&output, "reports an impossible fee");
        assert!(err.contains(&stub.url), "{err}");
    }
}

#[test]
fn an_explorer_that_reports_all_bitcoin_as_the_fee_is_accepted() {
    let hex = fixture_hex("p2wpkh");
    let txid = txid_of(&hex);
    let stub = Stub::explorer(&txid, &hex, 2_100_000_000_000_000, weight_of(&hex));

    let output = run(&["--api", &stub.url, &txid], None);

    assert!(output.status.success(), "{}", stderr(&output));
}

#[test]
fn an_empty_api_flag_is_an_error() {
    let txid = txid_of(&fixture_hex("p2wpkh"));

    let output = run(&["weight", "--api", "", &txid], None);

    one_line_error(&output, "--api needs a value");
}
