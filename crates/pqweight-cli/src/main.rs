use std::fmt::Write as _;
use std::io::Read;
use std::process::ExitCode;

mod fetch;

use pqweight::{
    AggregateResult, BaselineSpendType, BlockRow, BreakdownKind, BreakdownRow, ExposedType,
    ExposureRow, FeeRate, Hash256, InputResult, KeyExposure, MAX_BLOCK_WEIGHT,
    MOVE_COST_ASSUMPTIONS, Migration, MoveCost, MoveCostRow, MoveCostTotals, MultisigThreshold,
    PQDATA_AREA_BYTES, ParameterSet, PricingRegime, ProposalSigner, RELAY_WEIGHT_LIMIT,
    RegimeTotals, SignatureSizes, SnapshotHeader, TABLE_FEE_RATE, TableRow, TransactionWeight,
    UnmappedReason, aggregate, aggregate_blocks, fee, read_snapshot, table,
};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => {
            println!("{}", help());
            return ExitCode::FAILURE;
        }
        Some("--help" | "-h") => {
            println!("{}", help());
            return ExitCode::SUCCESS;
        }
        Some(_) => {}
    }
    match run(&args) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("pqweight: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The commands [`run`] dispatches on, besides the comparison.
const COMMANDS: [&str; 6] = [
    "weight",
    "migrate",
    "aggregate",
    "move-cost",
    "split-blocks",
    "table",
];

fn run(args: &[String]) -> Result<String, String> {
    match args.first().map(String::as_str) {
        Some("weight") => run_weight(&args[1..]),
        Some("migrate") => run_migrate(&args[1..]),
        Some("aggregate") => run_aggregate(&args[1..]),
        Some("move-cost") => run_move_cost(&args[1..]),
        Some("split-blocks") => run_split_blocks(&args[1..]),
        Some("table") => run_table(&args[1..]),
        Some(_) => run_compare(args),
        // `main` prints the help for no arguments.
        None => Err(USAGE.to_string()),
    }
}

/// What `pqweight` with no arguments, `--help` or `-h` prints: what it does,
/// the front door first, every command, and what fetching reveals.
fn help() -> String {
    format!(
        "pqweight shows how much heavier and pricier a Bitcoin transaction would be with new signature types: the ones current proposals would add, and other post-quantum ones.

  pqweight <txid>        fetch a transaction and compare the signature types
  pqweight <hex>         the same for a raw transaction in hex
  pqweight - < tx.hex    the same, reading the hex from stdin
                         (PowerShell: Get-Content tx.hex | pqweight -)

{USAGE}

<scheme> is one of:
{}

--sig-bytes <N> --pk-bytes <M> stand in for --scheme: your own signature bytes
and public key bytes as pushed on-chain, stated as user-supplied in the output.
On pqweight <txid-or-hex> the pair adds a row to the comparison.

Fetching by txid reveals the txid to the API server ({}). Use --api <url> or PQWEIGHT_API to use your own.",
        schemes()
            .map(|sizes| format!("  {}", sizes.label()))
            .collect::<Vec<_>>()
            .join("\n"),
        fetch::DEFAULT_API
    )
}

const USAGE: &str = "usage: pqweight [--scheme <scheme> | --sig-bytes <N> --pk-bytes <M>] [--fee-rate <rate>] [--api <url>] [<txid-or-hex>]\n       pqweight weight [--json] [--api <url>] [<txid-or-hex>]\n       pqweight migrate (--scheme <scheme> | --sig-bytes <N> --pk-bytes <M>) [--fee-rate <rate>] [--json] [--api <url>] [<txid-or-hex>]\n       pqweight migrate (--scheme <scheme> | --sig-bytes <N> --pk-bytes <M>) [--fee-rate <rate>] --json-lines [<path>]\n       pqweight aggregate (--scheme <scheme> | --sig-bytes <N> --pk-bytes <M>) [--fee-rate <rate>] [--json] [--blocks] [<path>]\n       pqweight move-cost [--json] <snapshot>\n       pqweight split-blocks [<path>]\n       pqweight table [--markdown | --json]";

fn run_weight(args: &[String]) -> Result<String, String> {
    let (api, args) = take_api_arg(args)?;
    let json = args.iter().any(|arg| arg == "--json");
    let positional: Vec<&str> = args
        .iter()
        .map(String::as_str)
        .filter(|arg| *arg != "--json")
        .collect();
    let input = read_transaction(&positional, api.as_deref())?;
    let result = pqweight::transaction_weight(&input.bytes).map_err(|err| err.to_string())?;
    let output = if json {
        weight_json(&result)
    } else {
        format!(
            "weight: {}\nvsize: {}\nstripped size: {}\ntotal size: {}",
            result.weight, result.vsize, result.stripped_size, result.total_size
        )
    };
    Ok(with_source(output, input.fetched.as_ref(), json, false))
}

/// A transaction's bytes, and where they came from when they were fetched.
struct TransactionInput {
    bytes: Vec<u8>,
    fetched: Option<fetch::Fetched>,
}

/// The one positional argument (or stdin) as a transaction: fetched from the
/// API if it is a txid, decoded if it is hex. The one place every command
/// that takes a single transaction resolves a txid.
fn read_transaction(
    positional: &[&str],
    api_flag: Option<&str>,
) -> Result<TransactionInput, String> {
    let text = hex_arg_or_stdin(positional)?;
    let text = text.trim();
    if fetch::is_txid(text) {
        let fetched = fetch::fetch(text, &fetch::api_base(api_flag))?;
        Ok(TransactionInput {
            bytes: fetched.bytes.clone(),
            fetched: Some(fetched),
        })
    } else {
        Ok(TransactionInput {
            bytes: decode_hex(text)?,
            fetched: None,
        })
    }
}

/// `output` with, for a Fetched transaction, a line saying where it came from
/// and what was checked: the last line of human output, or on stderr for
/// `--json` so JSON shapes don't depend on the input. `paid_fee_shown` says
/// whether the output uses the explorer's fee.
fn with_source(
    output: String,
    fetched: Option<&fetch::Fetched>,
    json: bool,
    paid_fee_shown: bool,
) -> String {
    let Some(fetched) = fetched else {
        return output;
    };
    let unverified = if paid_fee_shown {
        "witness and fee"
    } else {
        "witness"
    };
    let line = format!(
        "fetched from {}; txid checked, {unverified} not verified",
        fetched.api
    );
    if json {
        eprintln!("pqweight: {line}");
        output
    } else {
        format!("{output}\n{line}")
    }
}

/// Splits `--api <base-url>` out of `args`.
fn take_api_arg(args: &[String]) -> Result<(Option<String>, Vec<String>), String> {
    let mut api = None;
    let mut rest = Vec::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == "--api" {
            let value = iter.next().filter(|value| !value.is_empty());
            api = Some(value.ok_or("--api needs a value")?.clone());
        } else {
            rest.push(arg.clone());
        }
    }
    Ok((api, rest))
}

/// Where a run's Signature sizes come from: a Parameter set's or a proposal
/// signer's cited ones (`--scheme`), or the user's (`--sig-bytes` and
/// `--pk-bytes`).
#[derive(Debug, Clone, Copy)]
enum Sizes {
    ParameterSet(ParameterSet),
    Proposal(ProposalSigner),
    UserSupplied(SignatureSizes),
}

impl Sizes {
    /// The two numbers a Migration template uses.
    fn signature_sizes(self) -> SignatureSizes {
        match self {
            Self::ParameterSet(parameter_set) => parameter_set.sizes(),
            Self::Proposal(signer) => signer.sizes(),
            Self::UserSupplied(sizes) => sizes,
        }
    }

    /// The Assumptions lines that come with these sizes: the Parameter set's
    /// or proposal signer's own, or that the user supplied them.
    fn assumptions(self) -> Vec<String> {
        match self {
            Self::ParameterSet(parameter_set) => parameter_set.assumptions(),
            Self::Proposal(signer) => signer.assumptions(),
            Self::UserSupplied(sizes) => vec![format!(
                "signature size {} bytes and public key size {} bytes are user-supplied, not taken from any spec",
                sizes.signature, sizes.public_key
            )],
        }
    }

    /// The name human output gives these sizes, such as `ml-dsa-44` or
    /// `custom (2420 B sig, 1312 B pk)`. A named scheme is labelled with its
    /// `--scheme` value, the same as its JSON name, and marked if it is not
    /// post-quantum.
    fn label(self) -> String {
        match self {
            Self::ParameterSet(_) | Self::Proposal(_) => {
                marked(self.json_name(), self.signature_sizes())
            }
            Self::UserSupplied(sizes) => {
                format!(
                    "custom ({} B sig, {} B pk)",
                    sizes.signature, sizes.public_key
                )
            }
        }
    }

    /// The `"scheme"` value in JSON output: the numbers are in
    /// `"signature_sizes"`, so user-supplied sizes are just `custom`.
    fn json_name(self) -> &'static str {
        match self {
            Self::ParameterSet(parameter_set) => scheme_name(parameter_set),
            Self::Proposal(signer) => proposal_signer_name(signer),
            Self::UserSupplied(_) => "custom",
        }
    }

    /// The comparison's heading above these sizes' rows, for the ones no
    /// current proposal has.
    fn comparison_heading(self) -> Option<&'static str> {
        match self {
            Self::Proposal(_) => None,
            Self::ParameterSet(_) => Some("not in a current proposal"),
            Self::UserSupplied(_) => Some("user-supplied"),
        }
    }
}

/// `name`, saying so if signatures of these `sizes` are not post-quantum, so
/// the cheapest row is never taken for a quantum-safe one.
fn marked(name: &str, sizes: SignatureSizes) -> String {
    if sizes.post_quantum == Some(false) {
        format!("{name} (not post-quantum)")
    } else {
        name.to_string()
    }
}

/// Parses the `--scheme <scheme>` (or `--sig-bytes <N> --pk-bytes <M>`) and
/// `--fee-rate <rate>` flags `migrate` and `aggregate` share, returning the
/// parsed values and the remaining (non-flag) arguments. `--scheme` or the
/// size pair is required.
fn parse_sizes_and_fee_rate_args(
    args: &[String],
) -> Result<(Sizes, Option<FeeRate>, Vec<&str>), String> {
    let (sizes, fee_rate, positional) = parse_optional_sizes_and_fee_rate_args(args)?;
    let sizes = sizes.ok_or("--scheme (or --sig-bytes and --pk-bytes) is required")?;
    Ok((sizes, fee_rate, positional))
}

/// The sizes if `--scheme` or the size pair was given, `--fee-rate` if
/// given, and the remaining arguments.
type OptionalSizesArgs<'a> = (Option<Sizes>, Option<FeeRate>, Vec<&'a str>);

/// [`parse_sizes_and_fee_rate_args`] with the sizes optional.
fn parse_optional_sizes_and_fee_rate_args(
    args: &[String],
) -> Result<OptionalSizesArgs<'_>, String> {
    let mut scheme = None;
    let mut sig_bytes = None;
    let mut pk_bytes = None;
    let mut fee_rate_arg = None;
    let mut positional = Vec::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--scheme" => {
                scheme = Some(iter.next().ok_or("--scheme needs a value")?.as_str());
            }
            "--sig-bytes" => {
                sig_bytes = Some(iter.next().ok_or("--sig-bytes needs a value")?.as_str());
            }
            "--pk-bytes" => {
                pk_bytes = Some(iter.next().ok_or("--pk-bytes needs a value")?.as_str());
            }
            "--fee-rate" => {
                fee_rate_arg = Some(iter.next().ok_or("--fee-rate needs a value")?.as_str());
            }
            other => positional.push(other),
        }
    }
    let sizes = match (scheme, sig_bytes, pk_bytes) {
        (Some(scheme), None, None) => Some(parse_scheme(scheme)?),
        (None, Some(signature), Some(public_key)) => Some(Sizes::UserSupplied(SignatureSizes {
            signature: parse_size("--sig-bytes", signature)?,
            public_key: parse_size("--pk-bytes", public_key)?,
            post_quantum: None,
        })),
        (None, None, None) => None,
        (Some(_), _, _) => {
            return Err("--scheme can't be given with --sig-bytes or --pk-bytes".to_string());
        }
        (None, Some(_), None) => return Err("--sig-bytes needs --pk-bytes too".to_string()),
        (None, None, Some(_)) => return Err("--pk-bytes needs --sig-bytes too".to_string()),
    };
    let fee_rate = fee_rate_arg
        .map(|rate| {
            FeeRate::parse(rate).map_err(|err| format!("invalid fee rate {rate:?}: {err:?}"))
        })
        .transpose()?;
    Ok((sizes, fee_rate, positional))
}

/// The most `--sig-bytes` or `--pk-bytes` takes. A witness byte weighs 1 WU,
/// so a signature or key any bigger couldn't fit in a block's 4,000,000 WU
/// under today's rules. The cap also keeps `inputs x size` far from
/// overflowing a `u64`.
const MAX_SIZE_BYTES: u64 = MAX_BLOCK_WEIGHT;

/// A `--sig-bytes` or `--pk-bytes` value: a whole number of bytes from 1 to
/// [`MAX_SIZE_BYTES`].
fn parse_size(flag: &str, value: &str) -> Result<u64, String> {
    // Digits only: `u64::from_str` would also take a leading `+`.
    Some(value)
        .filter(|value| value.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|value| value.parse().ok())
        .filter(|size| (1..=MAX_SIZE_BYTES).contains(size))
        .ok_or_else(|| {
            format!(
                "invalid {flag} {value:?}: expected a whole number of bytes from 1 to {}",
                grouped(MAX_SIZE_BYTES)
            )
        })
}

fn run_migrate(args: &[String]) -> Result<String, String> {
    let (api, args) = take_api_arg(args)?;
    let json = args.iter().any(|arg| arg == "--json");
    let json_lines = args.iter().any(|arg| arg == "--json-lines");
    let args: Vec<String> = args
        .iter()
        .filter(|arg| *arg != "--json" && *arg != "--json-lines")
        .cloned()
        .collect();
    let (sizes, fee_rate, positional) = parse_sizes_and_fee_rate_args(&args)?;

    if json_lines {
        if api.is_some() {
            return Err("--json-lines reads hex only, so --api doesn't apply".to_string());
        }
        let text = read_path_or_stdin(&positional)?;
        return Ok(migrate_json_lines(&text, sizes, fee_rate));
    }

    let input = read_transaction(&positional, api.as_deref())?;
    let (baseline, migration) = migrate_bytes(&input.bytes, sizes)?;
    let output = if json {
        migrate_json(None, sizes, &baseline, &migration, fee_rate)
    } else {
        migrate_human(&baseline, &migration, sizes, fee_rate)
    };
    Ok(with_source(output, input.fetched.as_ref(), json, false))
}

/// `migrate --json` over every non-blank line of `text`, one output line each,
/// with `"line":N` (N 1-indexed, counting blank lines) as its first field. A
/// line that fails prints `{"line":N,"error":"..."}` and the batch continues,
/// as in `aggregate`.
fn migrate_json_lines(text: &str, sizes: Sizes, fee_rate: Option<FeeRate>) -> String {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(index, line)| {
            match decode_hex(line.trim()).and_then(|bytes| migrate_bytes(&bytes, sizes)) {
                Ok((baseline, migration)) => {
                    migrate_json(Some(index + 1), sizes, &baseline, &migration, fee_rate)
                }
                Err(message) => format!(
                    r#"{{"line":{},"error":{}}}"#,
                    index + 1,
                    json_string(&message)
                ),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// `pqweight <txid-or-hex>`: the transaction under each proposed key type and
/// then every Parameter set, today's rules only. The fee column uses `--fee-rate`, else a Fetched
/// transaction's Paid fee rate, else is left out. `--sig-bytes` and
/// `--pk-bytes` add a last row for those sizes. With `--scheme` it is exactly
/// `migrate` with the same flags (so no Paid fee rate default). `--json` is
/// an error, with or without `--scheme`: the comparison has no JSON shape.
fn run_compare(args: &[String]) -> Result<String, String> {
    let (api, own_args) = take_api_arg(args)?;
    let (sizes, fee_rate, positional) = parse_optional_sizes_and_fee_rate_args(&own_args)?;
    // A mistyped command first, so `wieght --json` says what went wrong.
    if let Some(word) = positional.first().filter(|arg| is_command_like(arg)) {
        if COMMANDS.contains(word) {
            return Err(format!(
                "put flags after the command name, not before it\n{USAGE}"
            ));
        }
        return Err(format!("unknown command {word}\n{USAGE}"));
    }
    if positional.contains(&"--json") {
        return Err(
            "the comparison has no JSON form; use `pqweight migrate --json --scheme <scheme>`"
                .to_string(),
        );
    }
    let user_supplied = match sizes {
        Some(Sizes::ParameterSet(_) | Sizes::Proposal(_)) => return run_migrate(args),
        Some(Sizes::UserSupplied(_)) => sizes,
        None => None,
    };
    let input = read_transaction(&positional, api.as_deref())?;
    let bytes = &input.bytes;
    let baseline = pqweight::transaction_weight(bytes).map_err(|err| err.to_string())?;
    // A key's fifth signature stays out: k = 1 already stands for stateful.
    let migrations = schemes()
        .filter(|sizes| !matches!(sizes, Sizes::Proposal(ProposalSigner::ShrincsK5)))
        .chain(user_supplied)
        .map(|sizes| {
            pqweight::migrate(bytes, sizes.signature_sizes(), &sizes.assumptions())
                .map(|migration| (sizes, migration))
                .map_err(|err| err.to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    // Which inputs are mapped doesn't depend on the sizes.
    if migrations
        .iter()
        .all(|(_, migration)| migration.migrated.is_some())
    {
        // `--fee-rate` beats the Paid fee rate.
        let fee_column = fee_rate.map(FeeColumn::Rate).or_else(|| {
            input.fetched.as_ref().map(|fetched| FeeColumn::Paid {
                paid: fetched.fee,
                vsize: baseline.vsize,
            })
        });
        let paid_fee_shown = matches!(fee_column, Some(FeeColumn::Paid { .. }));
        let output = compare_human(&baseline, &migrations, fee_column.as_ref());
        Ok(with_source(
            output,
            input.fetched.as_ref(),
            false,
            paid_fee_shown,
        ))
    } else {
        let output = compare_partial_human(&migrations);
        Ok(with_source(output, input.fetched.as_ref(), false, false))
    }
}

/// Whether `arg`, where `pqweight <txid-or-hex>` expects one, is a word: a
/// letter, then letters, digits, `_` or `-`, and not all hex digits. Hex has
/// no `_` or `-` and no letter past `f`, so such a word is a mistyped command
/// (or a Parameter set missing its `--scheme`), not transaction hex.
fn is_command_like(arg: &str) -> bool {
    arg.starts_with(|c: char| c.is_ascii_alphabetic())
        && arg
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        && !arg.chars().all(|c| c.is_ascii_hexdigit())
}

/// What the comparison's fee column prices each row at.
enum FeeColumn {
    /// A `--fee-rate`.
    Rate(FeeRate),
    /// A Fetched transaction's Paid fee rate: `paid` sat for its `vsize` vB,
    /// kept as that fraction so today's row is exactly what was paid.
    Paid { paid: u64, vsize: u64 },
}

impl FeeColumn {
    /// The column heading, naming the rate and, for the Paid fee rate, that
    /// it is the explorer's word.
    fn header(&self) -> String {
        match self {
            Self::Rate(rate) => format!("fee (sat, {rate} sat/vB)"),
            Self::Paid { paid, vsize } => {
                format!(
                    "fee (sat, explorer says paid {} sat/vB)",
                    ratio(*paid, *vsize)
                )
            }
        }
    }

    /// The fee for `vsize` vB at this column's rate, rounded up as [`fee`] is.
    fn fee(&self, vsize: u64) -> u64 {
        match self {
            Self::Rate(rate) => fee(vsize, *rate),
            Self::Paid {
                paid,
                vsize: paid_vsize,
            } => {
                let sats =
                    (u128::from(*paid) * u128::from(vsize)).div_ceil(u128::from(*paid_vsize));
                u64::try_from(sats).expect("a fee scaled by a vsize ratio fits in a u64")
            }
        }
    }
}

/// A Partially mapped transaction: which inputs are unmapped and why, then the
/// Added weight of the mapped inputs for each entry of `migrations`, as in
/// [`compare_human`]. No fee: a fee for part of a
/// transaction means nothing.
fn compare_partial_human(migrations: &[(Sizes, Migration)]) -> String {
    let inputs = &migrations[0].1.inputs;
    let unmapped = unmapped_reasons(&migrations[0].1);
    let reasons: Vec<&str> = distinct(&unmapped)
        .into_iter()
        .map(unmapped_reason_name)
        .collect();
    let mut lines = vec![format!(
        "no migrated total: {} of {} inputs unmapped ({})",
        unmapped.len(),
        inputs.len(),
        reasons.join(", ")
    )];
    lines.extend(unmapped_notes(&unmapped));

    let mapped = inputs.len() - unmapped.len();
    // No number below uses the sizes, so no user-supplied line either.
    if mapped == 0 {
        return lines.join("\n");
    }
    lines.push(String::new());
    lines.push(format!(
        "added weight of the {mapped} mapped input{}",
        if mapped == 1 { "" } else { "s" }
    ));
    let mut rows = vec![cells(&["", "added weight (WU)"])];
    rows.extend(grouped_rows(migrations, |sizes, migration| {
        Some(vec![
            sizes.label(),
            grouped_signed(mapped_added_weight(migration)),
        ])
    }));
    lines.extend(aligned(&rows, ""));
    lines.extend(user_supplied_assumptions(migrations));
    lines.join("\n")
}

/// `row` for each entry of `migrations` that has one, with each group's
/// [`Sizes::comparison_heading`] on a line of its own above its first row.
fn grouped_rows(
    migrations: &[(Sizes, Migration)],
    row: impl Fn(Sizes, &Migration) -> Option<Vec<String>>,
) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut current = None;
    for (sizes, migration) in migrations {
        let heading = sizes.comparison_heading();
        if heading != current {
            current = heading;
            rows.extend(heading.map(|heading| cells(&[heading])));
        }
        rows.extend(row(*sizes, migration));
    }
    rows
}

/// The Added weight summed over a migration's Mapped inputs.
fn mapped_added_weight(migration: &Migration) -> i64 {
    migration
        .inputs
        .iter()
        .filter_map(InputResult::added_weight)
        .sum()
}

/// The Unmapped reason of every Unmapped input, in input order.
fn unmapped_reasons(migration: &Migration) -> Vec<UnmappedReason> {
    migration
        .inputs
        .iter()
        .filter_map(|input| match input {
            InputResult::Unmapped { reason, .. } => Some(*reason),
            InputResult::Mapped { .. } => None,
        })
        .collect()
}

/// `items` without repeats, each kept where it first appears.
fn distinct<T: Copy + PartialEq>(items: &[T]) -> Vec<T> {
    let mut seen = Vec::new();
    for item in items {
        if !seen.contains(item) {
            seen.push(*item);
        }
    }
    seen
}

/// The comparison table: a today row, then one row per entry of `migrations`
/// (the proposals' key types, the Parameter sets, then any user-supplied
/// sizes).
fn compare_human(
    baseline: &TransactionWeight,
    migrations: &[(Sizes, Migration)],
    fee_column: Option<&FeeColumn>,
) -> String {
    let mut header = cells(&["", "weight (WU)", "vsize (vB)", "x today"]);
    if let Some(column) = fee_column {
        header.push(column.header());
    }
    let row = |label: &str, weight: &TransactionWeight| {
        let mut row = vec![
            label.to_string(),
            grouped(weight.weight),
            grouped(weight.vsize),
            times(weight.weight, baseline.weight),
        ];
        if let Some(column) = fee_column {
            row.push(grouped(column.fee(weight.vsize)));
        }
        row
    };
    let mut rows = vec![header, row("today", baseline)];
    rows.extend(grouped_rows(migrations, |sizes, migration| {
        let total = migration.migrated.as_ref()?;
        Some(row(&sizes.label(), total))
    }));
    let mut lines = vec![
        "weight by new signature type, under today's rules".to_string(),
        String::new(),
    ];
    lines.extend(aligned(&rows, ""));
    lines.extend(user_supplied_assumptions(migrations));
    lines.push(String::new());
    lines.push(COMPARE_POINTER.to_string());
    lines.join("\n")
}

/// The Assumptions section under the comparison if `migrations` has
/// user-supplied sizes, else nothing. The named schemes' own lines (their
/// sources, Falcon-512's padding) are for `migrate` and `aggregate` to state.
fn user_supplied_assumptions(migrations: &[(Sizes, Migration)]) -> Vec<String> {
    let Some(sizes) = migrations
        .iter()
        .map(|(sizes, _)| *sizes)
        .find(|sizes| matches!(sizes, Sizes::UserSupplied(_)))
    else {
        return Vec::new();
    };
    let mut lines = vec![String::new(), "assumptions".to_string()];
    lines.extend(
        sizes
            .assumptions()
            .into_iter()
            .map(|assumption| format!("  - {assumption}")),
    );
    lines
}

const COMPARE_POINTER: &str = "hypothetical pricing (1:6 discount, pqdata area): pqweight table";

/// One transaction's weight today and its migration.
fn migrate_bytes(bytes: &[u8], sizes: Sizes) -> Result<(TransactionWeight, Migration), String> {
    let baseline = pqweight::transaction_weight(bytes).map_err(|err| err.to_string())?;
    let migration = pqweight::migrate(bytes, sizes.signature_sizes(), &sizes.assumptions())
        .map_err(|err| err.to_string())?;
    Ok((baseline, migration))
}

fn run_aggregate(args: &[String]) -> Result<String, String> {
    let json = args.iter().any(|arg| arg == "--json");
    let blocks = args.iter().any(|arg| arg == "--blocks");
    let args: Vec<String> = args
        .iter()
        .filter(|arg| *arg != "--json" && *arg != "--blocks")
        .cloned()
        .collect();
    let (sizes, fee_rate, positional) = parse_sizes_and_fee_rate_args(&args)?;

    let text = read_path_or_stdin(&positional)?;

    let lines = text.lines().map(str::to_string);
    let result = if blocks {
        aggregate_blocks(lines, sizes.signature_sizes(), fee_rate)
    } else {
        aggregate(lines, sizes.signature_sizes(), fee_rate)
    };
    if json {
        Ok(aggregate_json(&result, sizes, fee_rate, blocks))
    } else {
        Ok(aggregate_human(&result, sizes, blocks))
    }
}

/// One raw block per line in, verified by `parse_block`; one transaction hex
/// per line out, the input `aggregate` and the Python scripts take. Each
/// block's hash and transaction count go to stderr. A block that fails stops
/// the command before anything is printed, so nothing downstream reads a
/// sample with a block quietly missing.
fn run_split_blocks(args: &[String]) -> Result<String, String> {
    let positional: Vec<&str> = args.iter().map(String::as_str).collect();
    let text = read_path_or_stdin(&positional)?;
    let mut transactions = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let hex = line.trim();
        if hex.is_empty() {
            continue;
        }
        let block = decode_hex(hex)
            .and_then(|bytes| pqweight::parse_block(&bytes).map_err(|err| err.to_string()))
            .map_err(|message| format!("line {}: {message}", index + 1))?;
        eprintln!("{}: {} transactions", block.hash, block.transactions.len());
        transactions.extend(block.transactions.iter().map(|tx| to_hex(tx)));
    }
    Ok(transactions.join("\n"))
}

fn run_move_cost(args: &[String]) -> Result<String, String> {
    let json = args.iter().any(|arg| arg == "--json");
    let positional: Vec<&str> = args
        .iter()
        .map(String::as_str)
        .filter(|arg| *arg != "--json")
        .collect();
    reject_unknown_flags(&positional)?;
    let [path] = positional.as_slice() else {
        return Err(USAGE.to_string());
    };
    let file = std::fs::File::open(path).map_err(|err| format!("could not read {path}: {err}"))?;
    let snapshot = read_snapshot(file).map_err(|err| format!("{path}: {err}"))?;
    let header = snapshot.header;
    let mut cost = MoveCost::new();
    for coin in snapshot {
        cost.add(&coin.map_err(|err| format!("{path}: {err}"))?);
    }
    if json {
        Ok(move_cost_json(&header, &cost))
    } else {
        Ok(move_cost_human(&header, &cost))
    }
}

fn run_table(args: &[String]) -> Result<String, String> {
    match args {
        [] => Ok(table_aligned(&table())),
        [flag] if flag == "--markdown" => Ok(table_markdown(&table())),
        [flag] if flag == "--json" => Ok(table_json(&table())),
        _ => {
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            reject_unknown_flags(&args)?;
            Err(USAGE.to_string())
        }
    }
}

/// The three Pricing regimes in table order, with their JSON key and heading.
const REGIMES: [(PricingRegime, &str, &str); 3] = [
    (PricingRegime::Today, "today", "(a) Today: segwit weight"),
    (
        PricingRegime::OneToSix,
        "one_to_six",
        "(b) 1:6: PQ signature bytes at 4/6 WU [4]",
    ),
    (
        PricingRegime::PqdataArea,
        "pqdata_area",
        "(c) pqdata area: PQ signatures outside the 4 M WU limit [5]",
    ),
];

/// A Pricing regime's JSON key, as `table --json` names it.
fn regime_key(regime: PricingRegime) -> &'static str {
    REGIMES
        .iter()
        .find(|(r, _, _)| *r == regime)
        .map(|(_, key, _)| *key)
        .expect("every regime is in REGIMES")
}

/// `part / whole` to two decimal places, rounded half up, such as `9.36`.
/// `whole` must not be zero.
fn ratio(part: u64, whole: u64) -> String {
    let hundredths = (part * 100 + whole / 2) / whole;
    format!("{}.{:02}", hundredths / 100, hundredths % 100)
}

fn shape_label(row: &TableRow) -> String {
    format!("{}-in/{}-out", row.shape.inputs, row.shape.outputs)
}

fn table_json(rows: &[TableRow]) -> String {
    let rows: Vec<String> = rows
        .iter()
        .map(|row| {
            let regimes: Vec<String> = REGIMES
                .iter()
                .map(|(regime, key, _)| {
                    let cost = row.cost(*regime);
                    let fee = cost.fee.map_or_else(|| "null".to_string(), |fee| fee.to_string());
                    format!(
                        r#""{key}":{{"weight":{},"vsize":{},"fee":{fee},"pqdata_bytes":{},"ratio":{},"max_txs_per_block":{}}}"#,
                        cost.weight,
                        cost.vsize,
                        cost.pqdata_bytes,
                        ratio(cost.weight, row.baseline_weight),
                        cost.max_txs_per_block,
                    )
                })
                .collect();
            format!(
                r#"{{"shape":{{"inputs":{},"outputs":{}}},"signer":"{}","post_quantum":{},"signature_size":{},"key_push_size":{},"baseline_weight":{},{}}}"#,
                row.shape.inputs,
                row.shape.outputs,
                row.signer.name,
                post_quantum_json(row.signer.sizes),
                row.signer.sizes.signature,
                row.signer.sizes.public_key,
                row.baseline_weight,
                regimes.join(","),
            )
        })
        .collect();
    format!(
        r#"{{"fee_rate":{TABLE_FEE_RATE},"pqdata_area_bytes":{PQDATA_AREA_BYTES},"rows":[{}]}}"#,
        rows.join(",")
    )
}

const TABLE_TITLE: &str = "Weight and fee per transaction by new signature type";

const TABLE_INTRO: &str = "One typical payment per transaction shape, every input spent with one signer [1][2][3]. secp256k1 and P-521 are not post-quantum; every other signer is. Ratio is weight over the same shape spent by P2TR key-path today. Fee at 10 sat/vB. Max txs per block counts blocks of nothing but that transaction [6].";

/// The column headings of a Pricing regime's table.
fn table_header(regime: PricingRegime) -> Vec<String> {
    let mut header = cells(&["Shape", "Signer", "Weight (WU)", "vsize (vB)"]);
    // No proposal prices pqdata, so (c)'s fee has no unit.
    if regime == PricingRegime::PqdataArea {
        header.extend(cells(&["pqdata (bytes)", "Fee"]));
    } else {
        header.extend(cells(&["Fee (sat)"]));
    }
    header.extend(cells(&["Ratio", "Max txs/block"]));
    header
}

/// One row's cells under a Pricing regime, matching `table_header`.
fn table_cells(row: &TableRow, regime: PricingRegime) -> Vec<String> {
    let cost = row.cost(regime);
    let mut cells = vec![
        shape_label(row),
        marked(row.signer.name, row.signer.sizes),
        grouped(cost.weight),
        grouped(cost.vsize),
    ];
    if regime == PricingRegime::PqdataArea {
        cells.push(grouped(cost.pqdata_bytes));
    }
    cells.push(cost.fee.map_or("not defined".to_string(), grouped));
    cells.push(format!("{}x", ratio(cost.weight, row.baseline_weight)));
    cells.push(grouped(cost.max_txs_per_block));
    cells
}

fn table_markdown(rows: &[TableRow]) -> String {
    let mut out = format!("# {TABLE_TITLE}\n\n{TABLE_INTRO}\n");
    for (regime, _, heading) in REGIMES {
        let _ = write!(out, "\n## {heading}\n\n");
        let _ = writeln!(out, "| {} |", table_header(regime).join(" | "));
        if regime == PricingRegime::PqdataArea {
            out.push_str("|---|---|---:|---:|---:|---|---:|---:|\n");
        } else {
            out.push_str("|---|---|---:|---:|---:|---:|---:|\n");
        }
        for row in rows {
            let _ = writeln!(out, "| {} |", table_cells(row, regime).join(" | "));
        }
    }
    let _ = write!(out, "\n## Notes\n\n{TABLE_NOTES}");
    out
}

/// `table_markdown`'s content as plain text with columns lined up for a
/// terminal: the same headings and notes, no markdown syntax.
fn table_aligned(rows: &[TableRow]) -> String {
    let mut out = format!("{TABLE_TITLE}\n\n{TABLE_INTRO}\n");
    for (regime, _, heading) in REGIMES {
        let _ = write!(out, "\n{heading}\n\n");
        let mut cells = vec![table_header(regime)];
        cells.extend(rows.iter().map(|row| table_cells(row, regime)));
        // Shape and Signer are text; the rest are numbers.
        for line in aligned_left(&cells, "  ", 2) {
            let _ = writeln!(out, "{line}");
        }
    }
    let _ = write!(out, "\nNotes\n\n{TABLE_NOTES}");
    out
}

const TABLE_NOTES: &str = "1. Every input spends a depth-1 P2MR leaf: witness `[sig, <push key> OP_CHECKSIG, control block]`, control block 33 bytes (control byte plus one 32-byte sibling). Depth 1 because a realistic output has a second, fallback leaf. A single-leaf output is valid too (BIP 360 0.13.0) and spends 32 WU cheaper per input. Every output is a 34-byte scriptPubKey. The P2TR key-path baseline spends a 64-byte Schnorr signature: 444 WU at 1-in/1-out.
2. Every signature here except secp256k1's and P-521's, and the ML-DSA and Falcon public keys (897 to 2,592 bytes), exceed tapscript's 520-byte stack element limit; the other keys do not. Those rows assume a leaf version whose limits admit their sizes. Both SLH-DSA signatures (7,856 and 17,088 bytes) also exceed the 6,000-byte limit of the Hashstone draft's leaf version 0xc2 (footnote 3), so neither fits that leaf.
3. Sizes, signature / key as pushed. secp256k1 (64 / 32) and P-521 (132 / 66) from the Hashstone draft, `bitcoin-hashstone/bips` PR 4 at commit 621d3bb (2026-12-22); Waystone's own P-521 key is 131 / 67, the same weight here. SHRINCS from draft BIP 363, `bitcoin/bips` PR 2407 at commit 19e3902 (2026-12-18): 548 at k=1, 612 at k=5 and 5,777 stateless, with a 48-byte key pushed plain, as in the Hashstone draft. P-521 + SHRINCS (131 + 548 or 131 + 5,777 / 1 + 66 + 48) from Waystone's proposal text (2026-12-17) only: no BIP draft of it was found. No signature carries a `hash_type` byte, which both proposals make optional. The k rows are the k-th signature of an unbalanced tree (UXMSS), where the k-th signature sits at depth k, except a key's last one, which sits at depth k − 1. A balanced tree (BXMSS) signs at a fixed depth instead: 693 bytes at depth 10 (1,024 signatures). The other signers are in neither proposal: ML-DSA from FIPS 204 Table 2, SLH-DSA from FIPS 205 Table 2, Falcon-512 at its padded 666-byte signature from the Falcon round-3 spec, Table 3.3.
4. (b) is ajtowns' hypothetical 1:6 example, not a proposal. It and (c) price post-quantum signatures only: secp256k1 and P-521 signatures stay at full weight in the witness, and a P-521 + SHRINCS signature is one item, priced whole. Signature bytes weigh 4/6 WU, their length prefixes and the keys 1 WU, rounded up once per transaction. The 32 WU per-input witness-style commitment of that example is left out, per sipa's -8 vB offset.
5. (c) moves each post-quantum signature, with its length prefix, out of the witness into the pqdata area, which counts both; keys stay in the witness. As in (b), the 32 WU per-input commitment is left out. The 10,000,000-byte pqdata area per block is ajtowns' sizing, not a proposal. Max txs per block = min(4,000,000 / weight, 10,000,000 / pqdata bytes). The fee is not defined: no proposal prices pqdata. ajtowns also suggests a 100 kB per-transaction pqdata cap; every row here is under it.
6. Max txs per block is rounded down and assumes a block of nothing but that row's transaction.
";

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut hex, byte| {
        // Writing to a String never fails.
        let _ = write!(hex, "{byte:02x}");
        hex
    })
}

fn exposed_type_name(exposed_type: ExposedType) -> &'static str {
    match exposed_type {
        ExposedType::P2pkCompressed => "P2PK compressed",
        ExposedType::P2pkUncompressed => "P2PK uncompressed",
        ExposedType::BareMultisig(_) => "bare multisig",
        ExposedType::P2tr => "P2TR",
    }
}

/// The type's name with its threshold, such as `bare multisig 1-of-3`.
fn exposed_type_label(exposed_type: ExposedType) -> String {
    match exposed_type {
        ExposedType::BareMultisig(MultisigThreshold { m, n }) => {
            format!("{} {m}-of-{n}", exposed_type_name(exposed_type))
        }
        _ => exposed_type_name(exposed_type).to_string(),
    }
}

/// Satoshis as BTC with all 8 decimal places.
fn btc(sats: u64) -> String {
    format!("{}.{:08}", sats / 100_000_000, sats % 100_000_000)
}

fn move_cost_totals_json(totals: &MoveCostTotals) -> String {
    format!(
        r#"{{"coins":{},"value":{},"floor_weight":{},"floor_blocks":{},"ceiling_weight":{},"ceiling_blocks":{}}}"#,
        totals.coins,
        totals.value,
        totals.floor_weight,
        totals.floor_blocks(),
        totals.ceiling_weight,
        totals.ceiling_blocks(),
    )
}

/// `move-cost --json`. Values are in satoshis.
fn move_cost_json(header: &SnapshotHeader, cost: &MoveCost) -> String {
    let rows: Vec<String> = cost
        .rows
        .iter()
        .map(|row| {
            let threshold = match row.exposed_type {
                ExposedType::BareMultisig(MultisigThreshold { m, n }) => {
                    format!(r#","threshold":{{"m":{m},"n":{n}}}"#)
                }
                _ => String::new(),
            };
            format!(
                r#"{{"exposed_type":"{}"{threshold},"all":{},"above_dust":{}}}"#,
                exposed_type_name(row.exposed_type),
                move_cost_totals_json(&row.all),
                move_cost_totals_json(&row.above_dust),
            )
        })
        .collect();
    let (all, above_dust) = cost.total();
    let assumptions: Vec<String> = MOVE_COST_ASSUMPTIONS
        .iter()
        .map(|a| json_string(a))
        .collect();
    format!(
        r#"{{"snapshot":{{"base_block_hash":"{}","coins":{}}},"scanned":{{"coins":{},"value":{}}},"rows":[{}],"total":{{"all":{},"above_dust":{}}},"assumptions":[{}]}}"#,
        Hash256(header.base_block_hash),
        header.coins_count,
        cost.scanned_coins,
        cost.scanned_value,
        rows.join(","),
        move_cost_totals_json(&all),
        move_cost_totals_json(&above_dust),
        assumptions.join(","),
    )
}

fn move_cost_human(header: &SnapshotHeader, cost: &MoveCost) -> String {
    let mut lines = vec![
        format!("snapshot base block: {}", Hash256(header.base_block_hash)),
        format!(
            "coins scanned: {} ({} BTC)",
            cost.scanned_coins,
            btc(cost.scanned_value)
        ),
    ];
    let width = cost
        .rows
        .iter()
        .map(|row| exposed_type_label(row.exposed_type).len())
        .chain(["total".len()])
        .max()
        .unwrap_or(0);
    let line = |label: &str, totals: &MoveCostTotals| {
        format!(
            "  {label:<width$}  {:>10}  {:>20}  {:>14}  {:>10.2}  {:>14}  {:>10.2}",
            totals.coins,
            btc(totals.value),
            totals.floor_weight,
            totals.floor_blocks(),
            totals.ceiling_weight,
            totals.ceiling_blocks(),
        )
    };
    let (all, above_dust) = cost.total();
    let mut section =
        |heading: &str, total: &MoveCostTotals, pick: fn(&MoveCostRow) -> MoveCostTotals| {
            lines.push(heading.to_string());
            if cost.rows.is_empty() {
                lines.push("  (none)".to_string());
            }
            for row in &cost.rows {
                lines.push(line(&exposed_type_label(row.exposed_type), &pick(row)));
            }
            lines.push(line("total", total));
        };
    section(
        "all Exposed coins (coins, BTC, floor WU, floor blocks, ceiling WU, ceiling blocks):",
        &all,
        |row| row.all,
    );
    section("coins of at least 546 sats:", &above_dust, |row| {
        row.above_dust
    });
    lines.push("assumptions:".to_string());
    for assumption in MOVE_COST_ASSUMPTIONS {
        lines.push(format!("- {assumption}"));
    }
    lines.join("\n")
}

/// `aggregate --json`: the same numbers as the human output, with the scheme and
/// fee rate echoed so a saved file says what produced it.
fn aggregate_json(
    result: &AggregateResult,
    sizes: Sizes,
    fee_rate: Option<FeeRate>,
    blocks: bool,
) -> String {
    let totals = |weight: u64, vsize: u64| format!(r#"{{"weight":{weight},"vsize":{vsize}}}"#);
    let counts = &result.counts;
    let migrated = result.migrated.map_or_else(
        || "null".to_string(),
        |total| totals(total.weight, total.vsize),
    );
    let fee_field = result.fees.map_or_else(String::new, |fees| {
        let migrated = fees
            .migrated
            .map_or_else(|| "null".to_string(), |fee| fee.to_string());
        format!(
            r#","fee":{{"baseline":{},"migrated":{migrated}}}"#,
            fees.baseline
        )
    });
    let regimes = result.regimes.map_or_else(
        || "null".to_string(),
        |regimes| {
            let rows: Vec<String> = regimes.iter().map(regime_totals_json).collect();
            format!("[{}]", rows.join(","))
        },
    );
    let breakdown: Vec<String> = sorted_breakdown(&result.breakdown)
        .into_iter()
        .map(breakdown_row_json)
        .collect();
    let exposure: Vec<String> = result
        .exposure
        .iter()
        .map(|row| {
            format!(
                r#"{{"key_exposure":"{}","mapped_inputs":{},"baseline_weight":{},"migrated_weight":{},"added_weight":{},"unmapped_inputs":{},"unmapped_baseline_weight":{}}}"#,
                key_exposure_name(row.key_exposure),
                row.mapped_inputs,
                row.baseline_weight,
                row.migrated_weight,
                row.added_weight(),
                row.unmapped_inputs,
                row.unmapped_baseline_weight,
            )
        })
        .collect();
    let errors: Vec<String> = result
        .errors
        .iter()
        .map(|error| {
            format!(
                r#"{{"line":{},"message":{}}}"#,
                error.line,
                json_string(&error.message)
            )
        })
        .collect();
    let assumptions: Vec<String> = aggregate_assumptions(sizes)
        .iter()
        .map(|a| json_string(a))
        .collect();
    let blocks_field = if blocks {
        let rows: Vec<String> = result.blocks.iter().map(block_row_json).collect();
        format!(r#","blocks":[{}]"#, rows.join(","))
    } else {
        String::new()
    };
    format!(
        r#"{{"scheme":"{}","post_quantum":{},"signature_sizes":{},"fee_rate":{},"counts":{{"parsed":{},"fully_mapped":{},"partially_mapped":{},"unmapped_inputs":{},"parse_errors":{}}},"baseline":{},"migrated":{migrated},"partially_mapped":{}{fee_field},"regimes":{regimes},"breakdown":[{}],"key_exposure":[{}]{blocks_field},"assumptions":[{}],"errors":[{}]}}"#,
        sizes.json_name(),
        post_quantum_json(sizes.signature_sizes()),
        signature_sizes_json(sizes.signature_sizes()),
        fee_rate.map_or_else(|| "null".to_string(), |rate| rate.to_string()),
        counts.parsed,
        counts.fully_mapped,
        counts.partially_mapped,
        counts.unmapped_inputs,
        counts.parse_errors,
        totals(result.baseline.weight, result.baseline.vsize),
        totals(
            result.partially_mapped.weight,
            result.partially_mapped.vsize
        ),
        breakdown.join(","),
        exposure.join(","),
        assumptions.join(","),
        errors.join(","),
    )
}

/// One `aggregate --json` regime row.
fn regime_totals_json(totals: &RegimeTotals) -> String {
    format!(
        r#"{{"regime":"{}","weight":{},"vsize":{},"pqdata_bytes":{},"fee":{},"blocks_needed":{}}}"#,
        regime_key(totals.regime),
        totals.weight,
        totals.vsize,
        totals.pqdata_bytes,
        totals
            .fee
            .map_or_else(|| "null".to_string(), |fee| fee.to_string()),
        exact_decimal(blocks_needed(totals)),
    )
}

/// One hundred-millionth of a block, the unit [`blocks_needed`] counts in:
/// both block limits divide 10^8 evenly, so the count is exact.
const BLOCK_FRACTION: u64 = 100_000_000;

/// Blocks a regime's transactions fill, in hundred-millionths:
/// max(weight / [`MAX_BLOCK_WEIGHT`], pqdata bytes / [`PQDATA_AREA_BYTES`]).
fn blocks_needed(totals: &RegimeTotals) -> u64 {
    let by_weight = totals.weight * (BLOCK_FRACTION / MAX_BLOCK_WEIGHT);
    let by_pqdata = totals.pqdata_bytes * (BLOCK_FRACTION / PQDATA_AREA_BYTES);
    by_weight.max(by_pqdata)
}

/// `weight` as an exact decimal multiple of [`MAX_BLOCK_WEIGHT`]: weight x 25
/// / 10^8, so at most 8 decimal places and no float rounding.
fn limit_multiple(weight: u64) -> String {
    exact_decimal(weight * (BLOCK_FRACTION / MAX_BLOCK_WEIGHT))
}

/// `scaled` hundred-millionths as an exact decimal without trailing zeros.
fn exact_decimal(scaled: u64) -> String {
    let fraction = format!("{:08}", scaled % 100_000_000);
    let fraction = fraction.trim_end_matches('0');
    if fraction.is_empty() {
        (scaled / 100_000_000).to_string()
    } else {
        format!("{}.{fraction}", scaled / 100_000_000)
    }
}

/// `weight` as a multiple of [`MAX_BLOCK_WEIGHT`] to one decimal place,
/// rounded half up, such as `x7.9`.
fn limit_multiple_label(weight: u64) -> String {
    let tenths = (weight * 10 + MAX_BLOCK_WEIGHT / 2) / MAX_BLOCK_WEIGHT;
    format!("x{}.{}", tenths / 10, tenths % 10)
}

/// One `aggregate --blocks --json` block row.
fn block_row_json(row: &BlockRow) -> String {
    let null = || "null".to_string();
    format!(
        r#"{{"hash":"{}","transactions":{},"weight":{},"migrated_weight":{},"migrated_limit_multiple":{},"partially_mapped":{}}}"#,
        row.hash,
        row.transactions,
        row.weight,
        row.migrated_weight
            .map_or_else(null, |weight| weight.to_string()),
        row.migrated_weight.map_or_else(null, limit_multiple),
        row.partially_mapped,
    )
}

/// The `aggregate --blocks` table: one row per block, then what a migrated
/// weight over the limit means.
fn blocks_table(blocks: &[BlockRow]) -> Vec<String> {
    let mut lines = vec!["by block".to_string()];
    if blocks.is_empty() {
        lines.push("  (none)".to_string());
        return lines;
    }
    let mut rows = vec![cells(&[
        "block hash",
        "txs",
        "today WU",
        "migrated WU",
        "x limit",
    ])];
    for row in blocks {
        rows.push(vec![
            row.hash.to_string(),
            grouped(row.transactions as u64),
            grouped(row.weight),
            row.migrated_weight.map_or_else(dash, grouped),
            row.migrated_weight.map_or_else(dash, limit_multiple_label),
        ]);
    }
    let table = aligned(&rows, "  ");
    lines.push(table[0].clone());
    for (line, row) in table[1..].iter().zip(blocks) {
        if row.migrated_weight.is_none() {
            lines.push(format!(
                "{line}  ({} partially mapped)",
                row.partially_mapped
            ));
        } else {
            lines.push(line.clone());
        }
    }
    lines.push(
        "over the limit means these transactions wouldn't fit in one block, not that the block is invalid; \"-\" means a partially mapped transaction leaves the block without a migrated weight"
            .to_string(),
    );
    lines
}

/// One breakdown row as JSON, named the way `migrate --json` names its inputs.
fn breakdown_row_json(row: &BreakdownRow) -> String {
    match row.kind {
        BreakdownKind::Mapped(spend_type) => format!(
            r#"{{"status":"mapped","spend_type":"{}"{},"key_exposure":"{}","inputs":{},"baseline_weight":{},"migrated_weight":{},"added_weight":{}}}"#,
            spend_type_name(spend_type),
            threshold_field(spend_type),
            key_exposure_name(spend_type.key_exposure()),
            row.inputs,
            row.baseline_weight,
            row.migrated_weight
                .expect("a Mapped row has a migrated weight"),
            row.added_weight()
                .expect("a Mapped row has an Added weight"),
        ),
        BreakdownKind::Unmapped(reason) => format!(
            r#"{{"status":"unmapped","reason":"{}","key_exposure":"{}","inputs":{},"baseline_weight":{}}}"#,
            unmapped_reason_name(reason),
            key_exposure_name(reason.key_exposure()),
            row.inputs,
            row.baseline_weight,
        ),
    }
}

/// `,"threshold":{"m":M,"n":N}` for a multisig spend type, nothing otherwise.
fn threshold_field(spend_type: BaselineSpendType) -> String {
    match spend_type.threshold() {
        Some(MultisigThreshold { m, n }) => format!(r#","threshold":{{"m":{m},"n":{n}}}"#),
        None => String::new(),
    }
}

/// The breakdown in report order: Mapped rows by Added weight, then Unmapped
/// rows (which have none) by baseline Input weight, largest first in both.
fn sorted_breakdown(breakdown: &[BreakdownRow]) -> Vec<&BreakdownRow> {
    let (mut mapped, mut unmapped): (Vec<&BreakdownRow>, Vec<&BreakdownRow>) = breakdown
        .iter()
        .partition(|row| matches!(row.kind, BreakdownKind::Mapped(_)));
    mapped.sort_by_key(|row| std::cmp::Reverse(row.added_weight()));
    unmapped.sort_by_key(|row| std::cmp::Reverse(row.baseline_weight));
    mapped.extend(unmapped);
    mapped
}

fn aggregate_human(result: &AggregateResult, sizes: Sizes, blocks: bool) -> String {
    let mut lines = vec![
        format!("scheme: {}", sizes.label()),
        format!("transactions parsed: {}", result.counts.parsed),
        format!("fully mapped: {}", result.counts.fully_mapped),
        format!("partially mapped: {}", result.counts.partially_mapped),
        format!("unmapped inputs: {}", result.counts.unmapped_inputs),
        format!("parse errors: {}", result.counts.parse_errors),
        format!("baseline weight: {}", result.baseline.weight),
        format!("baseline vsize: {}", result.baseline.vsize),
    ];
    match &result.migrated {
        Some(total) => {
            lines.push(format!("migrated weight: {}", total.weight));
            lines.push(format!("migrated vsize: {}", total.vsize));
        }
        None => {
            lines.push("migrated total: unavailable (no fully mapped transactions)".to_string());
        }
    }
    if let Some(fees) = &result.fees {
        lines.push(format!("baseline fee: {} sat", fees.baseline));
        match fees.migrated {
            Some(migrated_fee) => lines.push(format!("migrated fee: {migrated_fee} sat")),
            None => {
                lines.push("migrated fee: unavailable (no fully mapped transactions)".to_string());
            }
        }
    }
    lines.push(format!(
        "partially mapped baseline weight: {} ({} of baseline)",
        result.partially_mapped.weight,
        percent(result.partially_mapped.weight, result.baseline.weight)
    ));
    lines.extend(regimes_table(result.regimes.as_ref()));
    lines.extend(breakdown_table(&result.breakdown));
    lines.extend(exposure_table(&result.exposure));
    if blocks {
        lines.extend(blocks_table(&result.blocks));
    }
    let reasons: Vec<UnmappedReason> = result
        .breakdown
        .iter()
        .filter_map(|row| match row.kind {
            BreakdownKind::Unmapped(reason) => Some(reason),
            BreakdownKind::Mapped(_) => None,
        })
        .collect();
    lines.extend(unmapped_notes(&reasons));
    if !result.errors.is_empty() {
        lines.push("errors:".to_string());
        for error in &result.errors {
            lines.push(format!("- line {}: {}", error.line, error.message));
        }
    }
    lines.push("assumptions".to_string());
    for assumption in aggregate_assumptions(sizes) {
        lines.push(format!("  - {assumption}"));
    }
    lines.join("\n")
}

/// What `aggregate` states: the lines about the sizes, then where to find the
/// templates' own. Those are `migrate`'s to state, since they depend on each
/// transaction's inputs.
fn aggregate_assumptions(sizes: Sizes) -> Vec<String> {
    let mut assumptions = sizes.assumptions();
    assumptions.push(TEMPLATE_POINTER.to_string());
    assumptions
}

const TEMPLATE_POINTER: &str = "how each spend type migrates is assumed too, such as pricing a contract as one leaf, which usually overstates one whose branches would be split into separate leaves: `pqweight migrate` states those assumptions for a transaction, and docs/migration-templates.md has every layout";

/// The fully mapped transactions under each Pricing regime, with what (b)
/// and (c) are and how blocks are counted.
fn regimes_table(regimes: Option<&[RegimeTotals; 3]>) -> Vec<String> {
    let mut lines = vec!["by pricing regime (fully mapped transactions only)".to_string()];
    let Some(regimes) = regimes else {
        lines.push("  (none: no fully mapped transactions)".to_string());
        return lines;
    };
    let mut rows = vec![cells(&[
        "regime",
        "WU",
        "vsize",
        "fee sat",
        "pqdata bytes",
        "blocks",
    ])];
    for totals in regimes {
        let label = match totals.regime {
            PricingRegime::Today => "(a) today",
            PricingRegime::OneToSix => "(b) 1:6 signature bytes",
            PricingRegime::PqdataArea => "(c) pqdata area",
        };
        let tenths = (blocks_needed(totals) * 10 + BLOCK_FRACTION / 2) / BLOCK_FRACTION;
        rows.push(vec![
            label.to_string(),
            grouped(totals.weight),
            grouped(totals.vsize),
            totals.fee.map_or_else(dash, grouped),
            grouped(totals.pqdata_bytes),
            format!("{}.{}", tenths / 10, tenths % 10),
        ]);
    }
    lines.extend(aligned(&rows, "  "));
    lines.push(
        "(b) weighs each PQ signature byte at 4/6 WU (ajtowns' 1:6 example); (c) moves PQ signatures to a separate 10,000,000-byte pqdata area outside the 4,000,000 WU limit (ajtowns' sizing), which no proposal prices. Neither is a proposal, and both leave signatures that are not post-quantum at full weight. blocks = max(WU / 4,000,000, pqdata bytes / 10,000,000)"
            .to_string(),
    );
    lines
}

/// The breakdown as two sections, Mapped rows then Unmapped rows, in
/// [`sorted_breakdown`]'s order, under one header so both line up.
fn breakdown_table(breakdown: &[BreakdownRow]) -> Vec<String> {
    let total_inputs: usize = breakdown.iter().map(|row| row.inputs).sum();
    let total_weight: u64 = breakdown.iter().map(|row| row.baseline_weight).sum();
    let total_added = shareable_total(breakdown.iter().filter_map(BreakdownRow::added_weight));
    let sorted = sorted_breakdown(breakdown);
    let is_mapped = |row: &BreakdownRow| matches!(row.kind, BreakdownKind::Mapped(_));

    let mut rows = vec![cells(&[
        "spend type",
        "inputs",
        "% inputs",
        "today WU",
        "% today",
        "migrated WU",
        "added WU",
        "% added",
    ])];
    for row in &sorted {
        let label = match row.kind {
            BreakdownKind::Mapped(spend_type) => spend_type_label(spend_type),
            BreakdownKind::Unmapped(reason) => unmapped_reason_name(reason).to_string(),
        };
        rows.push(vec![
            label,
            grouped(row.inputs as u64),
            percent(row.inputs as u64, total_inputs as u64),
            grouped(row.baseline_weight),
            percent(row.baseline_weight, total_weight),
            row.migrated_weight.map_or_else(dash, grouped),
            row.added_weight().map_or_else(dash, grouped_signed),
            row.added_weight()
                .map_or_else(dash, |weight| added_share(weight, total_added)),
        ]);
    }
    let table = aligned(&rows, "  ");

    let mut lines = vec![
        "by spend type (WU columns are Input weight; added = migrated - today)".to_string(),
        table[0].clone(),
    ];
    for (heading, mapped) in [("mapped", true), ("unmapped", false)] {
        lines.push(heading.to_string());
        let section: Vec<&String> = table[1..]
            .iter()
            .zip(&sorted)
            .filter(|(_, row)| is_mapped(row) == mapped)
            .map(|(line, _)| line)
            .collect();
        if section.is_empty() {
            lines.push("  (none)".to_string());
        }
        lines.extend(section.into_iter().cloned());
    }
    lines
}

/// One row per Key exposure, in the library's fixed order.
fn exposure_table(exposure: &[ExposureRow]) -> Vec<String> {
    let total_added = shareable_total(exposure.iter().map(ExposureRow::added_weight));
    let mut rows = vec![cells(&[
        "key exposure",
        "mapped",
        "today WU",
        "migrated WU",
        "added WU",
        "% added",
        "unmapped",
        "unmapped WU",
    ])];
    for row in exposure {
        rows.push(vec![
            key_exposure_name(row.key_exposure).to_string(),
            grouped(row.mapped_inputs as u64),
            grouped(row.baseline_weight),
            grouped(row.migrated_weight),
            grouped_signed(row.added_weight()),
            added_share(row.added_weight(), total_added),
            grouped(row.unmapped_inputs as u64),
            grouped(row.unmapped_baseline_weight),
        ]);
    }
    let mut lines = vec![
        "by key exposure (mapped = inputs with a template; WU columns before \"unmapped\" are theirs)"
            .to_string(),
    ];
    lines.extend(aligned(&rows, "  "));
    lines
}

/// `rows` as lines of columns two spaces apart, each as wide as its widest
/// cell: the first column left-aligned, the rest (numbers) right-aligned.
/// The first row is normally the header.
fn aligned(rows: &[Vec<String>], indent: &str) -> Vec<String> {
    aligned_left(rows, indent, 1)
}

/// `aligned`, with the first `text_columns` columns left-aligned.
fn aligned_left(rows: &[Vec<String>], indent: &str, text_columns: usize) -> Vec<String> {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    let widths: Vec<usize> = (0..columns)
        .map(|column| {
            rows.iter()
                .filter_map(|row| row.get(column))
                .map(String::len)
                .max()
                .unwrap_or(0)
        })
        .collect();
    rows.iter()
        .map(|row| {
            let mut line = indent.to_string();
            for (column, (cell, width)) in row.iter().zip(&widths).enumerate() {
                if column == 0 {
                    let _ = write!(line, "{cell:width$}");
                } else if column < text_columns {
                    let _ = write!(line, "  {cell:width$}");
                } else {
                    let _ = write!(line, "  {cell:>width$}");
                }
            }
            line.trim_end().to_string()
        })
        .collect()
}

fn cells(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_string()).collect()
}

fn dash() -> String {
    "-".to_string()
}

/// [`grouped`] for a signed value such as Added weight, which is negative when
/// a template is smaller than today's spend.
fn grouped_signed(n: i64) -> String {
    let digits = grouped(n.unsigned_abs());
    if n < 0 { format!("-{digits}") } else { digits }
}

/// The total a table's Added weights are shares of, or `None` when shares would
/// mislead: a row that shrinks cancels others out of the total, so the rest
/// could come out over 100% or with the wrong sign.
fn shareable_total(added: impl Iterator<Item = i64>) -> Option<u64> {
    added
        .map(|weight| u64::try_from(weight).ok())
        .sum::<Option<u64>>()
        .filter(|&total| total > 0)
}

/// `added` as a percentage of its table's [`shareable_total`], or "-" when
/// there is none.
fn added_share(added: i64, total: Option<u64>) -> String {
    match (u64::try_from(added), total) {
        (Ok(added), Some(total)) => percent(added, total),
        _ => dash(),
    }
}

/// `part` as a percentage of `whole` to one decimal place, such as `64.4%`.
fn percent(part: u64, whole: u64) -> String {
    if whole == 0 {
        return "-".to_string();
    }
    // Display only: counts and weights this large (over 2^52) never occur, so
    // the precision loss doesn't affect the one decimal shown.
    #[allow(clippy::cast_precision_loss)]
    let ratio = part as f64 / whole as f64;
    format!("{:.1}%", ratio * 100.0)
}

fn key_exposure_name(key_exposure: KeyExposure) -> &'static str {
    match key_exposure {
        KeyExposure::ExposedInOutput => "Exposed in output",
        KeyExposure::HashedUntilSpend => "Hashed until spend",
        KeyExposure::NoKey => "No key",
        KeyExposure::Undetermined => "Undetermined",
    }
}

fn unmapped_reason_name(reason: UnmappedReason) -> &'static str {
    match reason {
        UnmappedReason::P2trScriptPath => "P2TR script-path",
        UnmappedReason::P2trKeyPathAnnex => "P2TR key-path with annex",
        UnmappedReason::P2wshNonMultisig => "P2WSH non-multisig",
        UnmappedReason::P2shSegwitNonMultisig => "P2SH-wrapped segwit non-multisig",
        UnmappedReason::P2shNonMultisig => "P2SH non-multisig",
        UnmappedReason::P2pk => "P2PK",
        UnmappedReason::BareMultisig => "bare multisig",
        UnmappedReason::LegacyOther => "legacy other",
        UnmappedReason::Unknown => "unknown",
    }
}

/// Every parameter set `--scheme` accepts, after the proposal signers. Names
/// come from `scheme_name` only, so parsing and printing can't disagree.
const PARAMETER_SETS: [ParameterSet; 6] = [
    ParameterSet::MlDsa44,
    ParameterSet::MlDsa65,
    ParameterSet::MlDsa87,
    ParameterSet::Falcon512,
    ParameterSet::SlhDsa128s,
    ParameterSet::SlhDsa128f,
];

/// Every proposal signer `--scheme` accepts, first in the comparison and in
/// the error. Names come from `proposal_signer_name` only.
const PROPOSAL_SIGNERS: [ProposalSigner; 7] = [
    ProposalSigner::Secp256k1,
    ProposalSigner::P521,
    ProposalSigner::ShrincsK1,
    ProposalSigner::ShrincsK5,
    ProposalSigner::ShrincsStateless,
    ProposalSigner::P521ShrincsK1,
    ProposalSigner::P521ShrincsStateless,
];

/// Everything `--scheme` accepts, in the order the error lists them.
fn schemes() -> impl Iterator<Item = Sizes> {
    PROPOSAL_SIGNERS
        .into_iter()
        .map(Sizes::Proposal)
        .chain(PARAMETER_SETS.into_iter().map(Sizes::ParameterSet))
}

fn parse_scheme(scheme: &str) -> Result<Sizes, String> {
    if let Some(sizes) = schemes().find(|sizes| sizes.json_name() == scheme) {
        return Ok(sizes);
    }
    let names: Vec<&str> = schemes().map(Sizes::json_name).collect();
    Err(format!(
        "unknown --scheme {scheme:?}; expected one of {}",
        names.join(", ")
    ))
}

fn scheme_name(parameter_set: ParameterSet) -> &'static str {
    match parameter_set {
        ParameterSet::MlDsa44 => "ml-dsa-44",
        ParameterSet::MlDsa65 => "ml-dsa-65",
        ParameterSet::MlDsa87 => "ml-dsa-87",
        ParameterSet::Falcon512 => "falcon-512",
        ParameterSet::SlhDsa128s => "slh-dsa-128s",
        ParameterSet::SlhDsa128f => "slh-dsa-128f",
    }
}

fn proposal_signer_name(signer: ProposalSigner) -> &'static str {
    match signer {
        ProposalSigner::Secp256k1 => "secp256k1",
        ProposalSigner::P521 => "p521",
        ProposalSigner::ShrincsK1 => "shrincs-k1",
        ProposalSigner::ShrincsK5 => "shrincs-k5",
        ProposalSigner::ShrincsStateless => "shrincs-stateless",
        ProposalSigner::P521ShrincsK1 => "p521-shrincs-k1",
        ProposalSigner::P521ShrincsStateless => "p521-shrincs-stateless",
    }
}

fn spend_type_name(spend_type: BaselineSpendType) -> &'static str {
    match spend_type {
        BaselineSpendType::P2wpkh => "P2WPKH",
        BaselineSpendType::P2trKeyPath => "P2TR key-path",
        BaselineSpendType::P2shP2wpkh => "P2SH-P2WPKH",
        BaselineSpendType::P2pkh => "P2PKH",
        BaselineSpendType::PayToAnchor => "pay-to-anchor",
        BaselineSpendType::Coinbase => "coinbase",
        BaselineSpendType::P2wshMultisig(_) => "P2WSH multisig",
        BaselineSpendType::P2shP2wshMultisig(_) => "P2SH-P2WSH multisig",
        BaselineSpendType::P2shMultisig(_) => "P2SH multisig",
        BaselineSpendType::P2trScriptPathSingleKey => "P2TR script-path single-key",
        BaselineSpendType::P2trScriptPathMultiKey => "P2TR script-path multi-key",
        BaselineSpendType::P2wshContract => "P2WSH contract",
        BaselineSpendType::P2shP2wshContract => "P2SH-P2WSH contract",
    }
}

/// The spend type's name with its threshold, such as `P2WSH multisig 2-of-3`.
fn spend_type_label(spend_type: BaselineSpendType) -> String {
    match spend_type.threshold() {
        Some(MultisigThreshold { m, n }) => format!("{} {m}-of-{n}", spend_type_name(spend_type)),
        None => spend_type_name(spend_type).to_string(),
    }
}

fn migrate_human(
    baseline: &TransactionWeight,
    migration: &Migration,
    sizes: Sizes,
    fee_rate: Option<FeeRate>,
) -> String {
    let migrated = migration.migrated.as_ref();
    // (rate, fee today, migrated fee if there's a migrated total).
    let fees = fee_rate.map(|rate| {
        (
            rate,
            fee(baseline.vsize, rate),
            migrated.map(|total| fee(total.vsize, rate)),
        )
    });

    let mut lines = vec![migrate_summary(baseline, migration, sizes, fees)];

    // Today vs migrated; "-" where there's no migrated total.
    let shown = |value: Option<u64>| value.map_or_else(dash, grouped);
    let mut rows = vec![
        cells(&["", "today", "migrated"]),
        vec![
            "weight (WU)".to_string(),
            grouped(baseline.weight),
            shown(migrated.map(|total| total.weight)),
        ],
        vec![
            "vsize (vB)".to_string(),
            grouped(baseline.vsize),
            shown(migrated.map(|total| total.vsize)),
        ],
    ];
    if let Some((rate, baseline_fee, migrated_fee)) = fees {
        rows.push(vec![
            format!("fee (sat, {rate} sat/vB)"),
            grouped(baseline_fee),
            shown(migrated_fee),
        ]);
    }
    lines.push(String::new());
    lines.extend(aligned(&rows, ""));

    lines.push(String::new());
    lines.push("inputs".to_string());
    lines.extend(migrate_input_lines(migration));

    if let Some(exceeds) = migration.exceeds_relay_limit {
        lines.push(String::new());
        lines.push(format!(
            "fits the {} WU relay limit: {}",
            grouped(RELAY_WEIGHT_LIMIT),
            if exceeds { "no" } else { "yes" }
        ));
    }

    lines.push(String::new());
    lines.push("assumptions".to_string());
    for assumption in &migration.assumptions {
        lines.push(format!("  - {assumption}"));
    }
    lines.extend(unmapped_notes(&unmapped_reasons(migration)));
    lines.join("\n")
}

/// A `notes` section explaining each distinct Unmapped reason in `reasons`
/// that has an explanation, or nothing when none do.
fn unmapped_notes(reasons: &[UnmappedReason]) -> Vec<String> {
    let notes: Vec<String> = distinct(reasons)
        .into_iter()
        .filter_map(|reason| {
            unmapped_note(reason)
                .map(|note| format!("  - {} is unmapped: {note}", unmapped_reason_name(reason)))
        })
        .collect();
    if notes.is_empty() {
        return notes;
    }
    let mut lines = vec![String::new(), "notes".to_string()];
    lines.extend(notes);
    lines
}

/// Why an Unmapped reason has no template, for the reasons a reader is likely
/// to ask about.
fn unmapped_note(reason: UnmappedReason) -> Option<&'static str> {
    match reason {
        UnmappedReason::P2pk => Some(
            "no template covers it, because neither mainnet Coverage sample has one. \
             Before a soft fork disables ECDSA the spend is unchanged (nothing added); after it, \
             the coin can't be spent without a rescue mechanism nobody has specified. \
             `pqweight move-cost` measures moving these coins to PQ outputs first.",
        ),
        _ => None,
    }
}

/// `migrate`'s first line: how many times heavier (and pricier, given a fee
/// rate), or how many inputs are unmapped when there's no migrated total.
fn migrate_summary(
    baseline: &TransactionWeight,
    migration: &Migration,
    sizes: Sizes,
    fees: Option<(FeeRate, u64, Option<u64>)>,
) -> String {
    let scheme = sizes.label();
    let Some(total) = &migration.migrated else {
        let unmapped = migration
            .inputs
            .iter()
            .filter(|input| matches!(input, InputResult::Unmapped { .. }))
            .count();
        return format!(
            "{scheme}: no migrated total, {unmapped} of {} inputs unmapped",
            migration.inputs.len()
        );
    };
    let mut summary = format!(
        "{scheme}: {} the weight",
        times(total.weight, baseline.weight)
    );
    if let Some((_, baseline_fee, Some(migrated_fee))) = fees
        && baseline_fee > 0
    {
        let _ = write!(summary, ", {} the fee", times(migrated_fee, baseline_fee));
    }
    summary
}

/// One line per input: what it is, its Input weight today -> migrated (or just
/// today for an unmapped input), and its Key exposure.
fn migrate_input_lines(migration: &Migration) -> Vec<String> {
    let inputs: Vec<(String, String, KeyExposure)> = migration
        .inputs
        .iter()
        .map(|input| match input {
            InputResult::Mapped {
                spend_type,
                baseline_weight,
                template_weight,
            } => (
                spend_type_label(*spend_type),
                format!(
                    "{} -> {} WU",
                    grouped(*baseline_weight),
                    grouped(*template_weight)
                ),
                spend_type.key_exposure(),
            ),
            InputResult::Unmapped {
                reason,
                baseline_weight,
            } => (
                format!("unmapped: {}", unmapped_reason_name(*reason)),
                format!("{} WU", grouped(*baseline_weight)),
                reason.key_exposure(),
            ),
        })
        .collect();
    let index_width = format!("#{}", inputs.len().saturating_sub(1)).len();
    let kind_width = inputs.iter().map(|input| input.0.len()).max().unwrap_or(0);
    let weight_width = inputs.iter().map(|input| input.1.len()).max().unwrap_or(0);
    inputs
        .iter()
        .enumerate()
        .map(|(i, (kind, weights, key_exposure))| {
            format!(
                "  {:index_width$}  {kind:kind_width$}  {weights:>weight_width$}  key: {}",
                format!("#{i}"),
                key_exposure_name(*key_exposure)
            )
        })
        .collect()
}

/// `n` with a comma every three digits, such as `10,180`.
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// `part / whole` to one decimal place, rounded half up, such as `9.3x`.
/// `whole` must not be zero.
fn times(part: u64, whole: u64) -> String {
    let tenths = (part * 10 + whole / 2) / whole;
    format!("{}.{}x", tenths / 10, tenths % 10)
}

/// `migrate --json` for one transaction. `line`, when given, is its line number
/// in a `--json-lines` batch, printed as the first field.
fn migrate_json(
    line: Option<usize>,
    sizes: Sizes,
    baseline: &TransactionWeight,
    migration: &Migration,
    fee_rate: Option<FeeRate>,
) -> String {
    let inputs: Vec<String> = migration
        .inputs
        .iter()
        .map(|input| match input {
            InputResult::Mapped {
                spend_type,
                baseline_weight,
                template_weight,
            } => {
                format!(
                    r#"{{"status":"mapped","spend_type":"{}"{},"baseline_weight":{baseline_weight},"template_weight":{template_weight},"key_exposure":"{}"}}"#,
                    spend_type_name(*spend_type),
                    threshold_field(*spend_type),
                    key_exposure_name(spend_type.key_exposure())
                )
            }
            InputResult::Unmapped {
                reason,
                baseline_weight,
            } => format!(
                r#"{{"status":"unmapped","reason":"{}","baseline_weight":{baseline_weight},"key_exposure":"{}"}}"#,
                unmapped_reason_name(*reason),
                key_exposure_name(reason.key_exposure())
            ),
        })
        .collect();

    let migrated = migration
        .migrated
        .as_ref()
        .map_or_else(|| "null".to_string(), weight_json);

    let exceeds_relay_limit = match migration.exceeds_relay_limit {
        Some(true) => "true",
        Some(false) => "false",
        None => "null",
    };

    let assumptions: Vec<String> = migration
        .assumptions
        .iter()
        .map(|a| json_string(a))
        .collect();

    let fee_field = match (fee_rate, &migration.migrated) {
        (Some(rate), Some(total)) => {
            let baseline_fee = fee(baseline.vsize, rate);
            let migrated_fee = fee(total.vsize, rate);
            format!(
                r#","fee":{{"baseline":{baseline_fee},"pq":{migrated_fee},"difference":{}}}"#,
                i128::from(migrated_fee) - i128::from(baseline_fee)
            )
        }
        _ => String::new(),
    };

    // Every regime is priced or none is: both need a migrated total.
    let regimes = REGIMES
        .iter()
        .map(|(regime, key, _)| {
            migration.regime_weight(*regime).map(|priced| {
                format!(
                    r#""{key}":{{"weight":{},"vsize":{},"pqdata_bytes":{}}}"#,
                    priced.weight, priced.vsize, priced.pqdata_bytes
                )
            })
        })
        .collect::<Option<Vec<String>>>()
        .map_or_else(
            || "null".to_string(),
            |fields| format!("{{{}}}", fields.join(",")),
        );

    let line_field = line.map_or_else(String::new, |line| format!(r#""line":{line},"#));
    format!(
        r#"{{{line_field}"scheme":"{}","post_quantum":{},"signature_sizes":{},"inputs":[{}],"baseline":{},"migrated":{migrated},"regimes":{regimes},"exceeds_relay_limit":{exceeds_relay_limit},"assumptions":[{}]{fee_field}}}"#,
        sizes.json_name(),
        post_quantum_json(sizes.signature_sizes()),
        signature_sizes_json(sizes.signature_sizes()),
        inputs.join(","),
        weight_json(baseline),
        assumptions.join(","),
    )
}

/// Whether these signatures are post-quantum, `null` for user-supplied sizes:
/// the tool can't know.
fn post_quantum_json(sizes: SignatureSizes) -> &'static str {
    match sizes.post_quantum {
        Some(true) => "true",
        Some(false) => "false",
        None => "null",
    }
}

/// `{"signature":N,"public_key":M}`, as every `migrate --json` and
/// `aggregate --json` result echoes the sizes it used.
fn signature_sizes_json(sizes: SignatureSizes) -> String {
    format!(
        r#"{{"signature":{},"public_key":{}}}"#,
        sizes.signature, sizes.public_key
    )
}

/// A transaction's weight as the JSON object `weight --json` prints.
fn weight_json(weight: &TransactionWeight) -> String {
    format!(
        r#"{{"weight":{},"vsize":{},"stripped_size":{},"total_size":{}}}"#,
        weight.weight, weight.vsize, weight.stripped_size, weight.total_size
    )
}

/// The one positional argument as transaction hex, or stdin if there is none
/// or it is `-`.
fn hex_arg_or_stdin(positional: &[&str]) -> Result<String, String> {
    reject_unknown_flags(positional)?;
    match positional {
        [] | ["-"] => read_stdin(),
        [hex] => Ok((*hex).to_string()),
        _ => Err(USAGE.to_string()),
    }
}

/// The text of the file at the one positional argument, or of stdin if there
/// is none or it is `-`. With `--json-lines` a lone argument is always read as the path.
fn read_path_or_stdin(positional: &[&str]) -> Result<String, String> {
    reject_unknown_flags(positional)?;
    match positional {
        [] | ["-"] => read_stdin(),
        [path] => std::fs::read_to_string(path)
            .map(without_bom)
            .map_err(|err| format!("could not read {path}: {err}")),
        _ => Err(USAGE.to_string()),
    }
}

/// An error naming the first of `positional` that looks like a flag, `-`
/// (stdin) aside. Commands take their known flags out first, so what is left
/// that starts with `-` is a mistyped or unknown flag, not a transaction or a
/// path.
fn reject_unknown_flags(positional: &[&str]) -> Result<(), String> {
    match positional
        .iter()
        .find(|arg| arg.starts_with('-') && **arg != "-")
    {
        Some(flag) => Err(format!("unknown flag {flag}\n{USAGE}")),
        None => Ok(()),
    }
}

/// `text` as a JSON string literal, quotes included.
fn json_string(text: &str) -> String {
    let mut out = String::from('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => {
                // Writing to a String never fails.
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn read_stdin() -> Result<String, String> {
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .map_err(|err| format!("could not read stdin: {err}"))?;
    Ok(without_bom(input))
}

/// `text` without a leading UTF-8 byte order mark. Windows PowerShell 5.1 adds
/// one to everything it pipes into a program, and Notepad can save files with
/// one.
fn without_bom(text: String) -> String {
    match text.strip_prefix('\u{feff}') {
        Some(rest) => rest.to_string(),
        None => text,
    }
}

fn decode_hex(hex: &str) -> Result<Vec<u8>, String> {
    if !hex.len().is_multiple_of(2) {
        return Err("invalid hex: odd number of digits".to_string());
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| {
            hex.get(i..i + 2)
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
                .ok_or_else(|| format!("invalid hex at position {i}"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{grouped, is_command_like, limit_multiple, limit_multiple_label, ratio, times};

    #[test]
    fn command_like_words_are_told_apart_from_hex_and_txids() {
        for word in ["wieght", "move_cost", "migrate2", "ml-dsa-44", "abcdefg0"] {
            assert!(is_command_like(word), "{word}");
        }
        let txid = "a1075db55d416d3ca199f55b6084e2115b9345e16c5cf302fc80e9d5fbf5d48d";
        for not_word in ["face", "0200000001", txid, "-", "--json", ""] {
            assert!(!is_command_like(not_word), "{not_word}");
        }
    }

    #[test]
    fn ratio_gives_hundredths_rounded_half_up() {
        // 4,155 / 444 = 9.358..., so 9.36.
        assert_eq!(ratio(4_155, 444), "9.36");
        // 1,732 / 444 = 3.900..., the zero kept.
        assert_eq!(ratio(1_732, 444), "3.90");
        // 1,005 / 1,000 = 1.005 exactly: half rounds up.
        assert_eq!(ratio(1_005, 1_000), "1.01");
    }

    #[test]
    fn grouped_puts_a_comma_every_three_digits() {
        assert_eq!(grouped(0), "0");
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(1_000), "1,000");
        assert_eq!(grouped(10_180), "10,180");
        assert_eq!(grouped(1_234_567), "1,234,567");
    }

    #[test]
    fn times_rounds_half_up_to_one_place() {
        // 4069 / 436 = 9.33.
        assert_eq!(times(4069, 436), "9.3x");
        assert_eq!(times(436, 436), "1.0x");
        // 0.95 exactly rounds up; 0.949 down.
        assert_eq!(times(95, 100), "1.0x");
        assert_eq!(times(949, 1000), "0.9x");
    }

    #[test]
    fn limit_multiple_is_the_exact_decimal_without_trailing_zeros() {
        assert_eq!(limit_multiple(4_000_000), "1");
        assert_eq!(limit_multiple(6_000_000), "1.5");
        // 1 WU is 25 / 10^8 of the limit: the smallest step, 8 places.
        assert_eq!(limit_multiple(1), "0.00000025");
        // 32,781,178 x 25 = 819,529,450.
        assert_eq!(limit_multiple(32_781_178), "8.1952945");
    }

    #[test]
    fn limit_multiple_label_rounds_half_up_to_one_place() {
        assert_eq!(limit_multiple_label(0), "x0.0");
        // 32,781,178 / 4,000,000 = 8.195...
        assert_eq!(limit_multiple_label(32_781_178), "x8.2");
        // 3,799,999 is just under 0.95: rounds down. 3,800,000 is exactly 0.95: up.
        assert_eq!(limit_multiple_label(3_799_999), "x0.9");
        assert_eq!(limit_multiple_label(3_800_000), "x1.0");
    }
}
