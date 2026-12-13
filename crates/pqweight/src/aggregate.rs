//! Sums `migrate()` over many transactions: what would this cost the network,
//! and how often does template coverage fail, across a batch rather than one
//! spend.

use crate::migration::{
    BaselineSpendType, InputResult, KeyExposure, Migration, SignatureSizes, UnmappedReason, migrate,
};
use crate::table::PricingRegime;
use crate::{FeeRate, Hash256, TransactionWeight, fee, parse_block, transaction_weight};

/// Weight and vsize summed across transactions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AggregateTotals {
    pub weight: u64,
    pub vsize: u64,
}

/// Fee totals at a given rate, each summed **per transaction** (`fee(tx1) +
/// fee(tx2) + ...`), never from one `fee()` call on a summed vsize: each real
/// transaction pays its own fee and its own round-up separately.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AggregateFeeTotals {
    /// Summed over every transaction that parsed.
    pub baseline: u64,
    /// Summed over fully-mapped transactions only. `None` when none exist.
    pub migrated: Option<u64>,
}

/// The fully mapped transactions summed under one **Pricing regime**, each
/// transaction rounded to its own vsize and fee, as for [`AggregateFeeTotals`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegimeTotals {
    pub regime: PricingRegime,
    /// Weight counted toward the 4,000,000 WU block limit.
    pub weight: u64,
    pub vsize: u64,
    /// Bytes in the separate pqdata area; zero outside
    /// [`PricingRegime::PqdataArea`].
    pub pqdata_bytes: u64,
    /// `None` when no fee rate was given, and under
    /// [`PricingRegime::PqdataArea`], which no proposal prices.
    pub fee: Option<u64>,
}

/// The Pricing regimes in the order [`AggregateResult::regimes`] lists them.
const REGIMES: [PricingRegime; 3] = [
    PricingRegime::Today,
    PricingRegime::OneToSix,
    PricingRegime::PqdataArea,
];

/// A line that failed to parse as a transaction (or, for
/// [`aggregate_blocks`], to verify as a block): recorded, not silently
/// dropped, and does not abort the batch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AggregateError {
    /// 1-indexed line number in the input.
    pub line: usize,
    pub message: String,
}

/// Transaction counts across the batch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AggregateCounts {
    pub parsed: usize,
    pub fully_mapped: usize,
    /// Transactions with at least one Unmapped input (including ones where
    /// every input is Unmapped).
    pub partially_mapped: usize,
    /// Total Unmapped input count across every parsed transaction.
    pub unmapped_inputs: usize,
    pub parse_errors: usize,
}

/// What a breakdown row groups inputs by: the Baseline spend type of Mapped
/// inputs, or the Unmapped reason of Unmapped ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BreakdownKind {
    Mapped(BaselineSpendType),
    Unmapped(UnmappedReason),
}

/// Every input of one kind across the batch, from every parsed transaction
/// (fully or partially mapped).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BreakdownRow {
    pub kind: BreakdownKind,
    pub inputs: usize,
    /// Summed **Input weight** today.
    pub baseline_weight: u64,
    /// Summed **Input weight** after migration. `None` for Unmapped rows.
    pub migrated_weight: Option<u64>,
}

impl BreakdownRow {
    /// The block space migrating this row's inputs would add, as in
    /// [`ExposureRow::added_weight`]. `None` for Unmapped rows, which have none.
    #[must_use]
    pub fn added_weight(&self) -> Option<i64> {
        self.migrated_weight
            .map(|migrated| migrated.cast_signed() - self.baseline_weight.cast_signed())
    }
}

/// Every input with one **Key exposure** across the batch: Mapped inputs summed
/// for their **Added weight**, Unmapped ones counted apart since they have none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExposureRow {
    pub key_exposure: KeyExposure,
    pub mapped_inputs: usize,
    /// Summed **Input weight** today of the Mapped inputs.
    pub baseline_weight: u64,
    /// Summed **Input weight** after migration of the Mapped inputs.
    pub migrated_weight: u64,
    pub unmapped_inputs: usize,
    /// Summed **Input weight** today of the Unmapped inputs. When this isn't
    /// zero, the row's Added weight is a lower bound.
    pub unmapped_baseline_weight: u64,
}

impl ExposureRow {
    /// The block space migrating this row's Mapped inputs would add: migrated
    /// minus baseline **Input weight**. Signed, since a template may in
    /// principle shrink an input. Weights never come near 2^63, so the casts
    /// never wrap.
    #[must_use]
    pub fn added_weight(&self) -> i64 {
        self.migrated_weight.cast_signed() - self.baseline_weight.cast_signed()
    }
}

/// The result of running `migrate()` over many transactions and summing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AggregateResult {
    /// Today's weight/vsize, summed over every transaction that parsed.
    pub baseline: AggregateTotals,
    /// Migrated weight/vsize, summed over fully-mapped transactions only.
    /// `None` when no transaction is fully mapped (nothing to sum).
    pub migrated: Option<AggregateTotals>,
    /// Today's weight/vsize of the partially mapped transactions alone: the part
    /// of `baseline` that has no migrated total.
    pub partially_mapped: AggregateTotals,
    /// `None` unless a fee rate was given.
    pub fees: Option<AggregateFeeTotals>,
    /// The fully mapped transactions under each Pricing regime: (a), (b),
    /// (c) in that order. `None` when no transaction is fully mapped, as for
    /// `migrated`; (a) repeats `migrated` and the migrated fee.
    pub regimes: Option<[RegimeTotals; 3]>,
    pub counts: AggregateCounts,
    /// One row per kind of input seen, in order of first appearance.
    pub breakdown: Vec<BreakdownRow>,
    /// One row per Key exposure, always all four, in the order `Exposed in
    /// output`, `Hashed until spend`, `No key`, `Undetermined`.
    pub exposure: Vec<ExposureRow>,
    /// One row per verified block, in input order. Empty unless the input was
    /// blocks ([`aggregate_blocks`]).
    pub blocks: Vec<BlockRow>,
    pub errors: Vec<AggregateError>,
}

/// One block of an [`aggregate_blocks`] run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockRow {
    /// Computed from the block's own header bytes.
    pub hash: Hash256,
    pub transactions: usize,
    /// **Block weight** today.
    pub weight: u64,
    /// **Block weight** after migration: the same header and transaction
    /// count, plus every transaction's migrated weight. `None` when any
    /// transaction is partially mapped, since the block then has no migrated
    /// weight (the all-or-nothing rule).
    pub migrated_weight: Option<u64>,
    /// How many of its transactions are partially mapped.
    pub partially_mapped: usize,
}

/// Runs `migrate()` over `lines` (one raw transaction hex string per line,
/// blank lines skipped) and sums the results.
///
/// A line that fails to decode or parse is recorded in
/// [`AggregateResult::errors`] with its line number; the rest of the batch is
/// still aggregated.
pub fn aggregate(
    lines: impl Iterator<Item = String>,
    sizes: SignatureSizes,
    fee_rate: Option<FeeRate>,
) -> AggregateResult {
    let mut sums = Sums::default();
    let mut errors = Vec::new();
    for (line, hex) in numbered_non_blank(lines) {
        match crate::decode_hex(&hex).and_then(|bytes| measure(&bytes, sizes)) {
            Ok(tx) => sums.add(&tx, fee_rate),
            Err(message) => errors.push(AggregateError { line, message }),
        }
    }
    sums.finish(fee_rate, errors, Vec::new())
}

/// Like [`aggregate`], but each line is a whole raw block in hex (as
/// `bitcoin-cli getblock <hash> 0` prints it). Each block is verified by
/// [`parse_block`](crate::parse_block) and gets a [`BlockRow`]; the totals are
/// sums over its transactions, exactly as `aggregate` gives for them.
///
/// A block that fails to decode or verify is recorded in
/// [`AggregateResult::errors`] and dropped whole: none of its transactions
/// are summed.
pub fn aggregate_blocks(
    lines: impl Iterator<Item = String>,
    sizes: SignatureSizes,
    fee_rate: Option<FeeRate>,
) -> AggregateResult {
    let mut sums = Sums::default();
    let mut errors = Vec::new();
    let mut blocks = Vec::new();
    for (line, hex) in numbered_non_blank(lines) {
        match measure_block(&hex, sizes) {
            Ok((row, txs)) => {
                for tx in &txs {
                    sums.add(tx, fee_rate);
                }
                blocks.push(row);
            }
            Err(message) => errors.push(AggregateError { line, message }),
        }
    }
    sums.finish(fee_rate, errors, blocks)
}

/// The non-blank lines, trimmed, with their 1-indexed line numbers.
fn numbered_non_blank(
    lines: impl Iterator<Item = String>,
) -> impl Iterator<Item = (usize, String)> {
    lines
        .enumerate()
        .map(|(index, line)| (index + 1, line.trim().to_string()))
        .filter(|(_, hex)| !hex.is_empty())
}

/// One transaction's weight today and its migration.
struct Measured {
    baseline: TransactionWeight,
    migration: Migration,
}

fn measure(bytes: &[u8], sizes: SignatureSizes) -> Result<Measured, String> {
    Ok(Measured {
        baseline: transaction_weight(bytes).map_err(|err| err.to_string())?,
        // No assumption lines: nothing here reads `Migration::assumptions`.
        migration: migrate(bytes, sizes, &[]).map_err(|err| err.to_string())?,
    })
}

/// Verifies one block and measures all its transactions, or none.
fn measure_block(hex: &str, sizes: SignatureSizes) -> Result<(BlockRow, Vec<Measured>), String> {
    let bytes = crate::decode_hex(hex)?;
    let block = parse_block(&bytes).map_err(|err| err.to_string())?;
    let txs = block
        .transactions
        .iter()
        .enumerate()
        .map(|(index, tx)| {
            measure(tx, sizes).map_err(|message| format!("transaction {index}: {message}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let partially_mapped = txs
        .iter()
        .filter(|tx| tx.migration.migrated.is_none())
        .count();
    // The header and transaction count are all of a block that is not a
    // transaction, and migration leaves them as they are.
    let overhead = block.weight - txs.iter().map(|tx| tx.baseline.weight).sum::<u64>();
    let migrated_weight = txs
        .iter()
        .map(|tx| tx.migration.migrated.map(|total| total.weight))
        .sum::<Option<u64>>()
        .map(|weight| overhead + weight);
    let row = BlockRow {
        hash: block.hash,
        transactions: txs.len(),
        weight: block.weight,
        migrated_weight,
        partially_mapped,
    };
    Ok((row, txs))
}

/// Running sums over the transactions added so far.
struct Sums {
    baseline: AggregateTotals,
    migrated: AggregateTotals,
    partially_mapped: AggregateTotals,
    baseline_fee: u64,
    migrated_fee: u64,
    counts: AggregateCounts,
    breakdown: Vec<BreakdownRow>,
    regimes: [RegimeTotals; 3],
}

impl Default for Sums {
    fn default() -> Self {
        Self {
            baseline: AggregateTotals::default(),
            migrated: AggregateTotals::default(),
            partially_mapped: AggregateTotals::default(),
            baseline_fee: 0,
            migrated_fee: 0,
            counts: AggregateCounts::default(),
            breakdown: Vec::new(),
            regimes: REGIMES.map(|regime| RegimeTotals {
                regime,
                weight: 0,
                vsize: 0,
                pqdata_bytes: 0,
                fee: None,
            }),
        }
    }
}

impl Sums {
    fn add(&mut self, tx: &Measured, fee_rate: Option<FeeRate>) {
        self.counts.parsed += 1;
        self.baseline.weight += tx.baseline.weight;
        self.baseline.vsize += tx.baseline.vsize;
        if let Some(rate) = fee_rate {
            self.baseline_fee += fee(tx.baseline.vsize, rate);
        }

        for input in &tx.migration.inputs {
            add_to_breakdown(&mut self.breakdown, input);
        }

        self.counts.unmapped_inputs += tx
            .migration
            .inputs
            .iter()
            .filter(|input| matches!(input, InputResult::Unmapped { .. }))
            .count();

        if let Some(total) = tx.migration.migrated {
            self.counts.fully_mapped += 1;
            self.migrated.weight += total.weight;
            self.migrated.vsize += total.vsize;
            if let Some(rate) = fee_rate {
                self.migrated_fee += fee(total.vsize, rate);
            }
            for totals in &mut self.regimes {
                let priced = tx
                    .migration
                    .regime_weight(totals.regime)
                    .expect("a fully mapped transaction has a regime weight");
                totals.weight += priced.weight;
                totals.vsize += priced.vsize;
                totals.pqdata_bytes += priced.pqdata_bytes;
                if let Some(rate) = fee_rate
                    && totals.regime.has_fee()
                {
                    *totals.fee.get_or_insert(0) += fee(priced.vsize, rate);
                }
            }
        } else {
            self.counts.partially_mapped += 1;
            self.partially_mapped.weight += tx.baseline.weight;
            self.partially_mapped.vsize += tx.baseline.vsize;
        }
    }

    fn finish(
        mut self,
        fee_rate: Option<FeeRate>,
        errors: Vec<AggregateError>,
        blocks: Vec<BlockRow>,
    ) -> AggregateResult {
        self.counts.parse_errors = errors.len();
        let any_mapped = self.counts.fully_mapped > 0;
        AggregateResult {
            baseline: self.baseline,
            migrated: any_mapped.then_some(self.migrated),
            partially_mapped: self.partially_mapped,
            fees: fee_rate.map(|_| AggregateFeeTotals {
                baseline: self.baseline_fee,
                migrated: any_mapped.then_some(self.migrated_fee),
            }),
            regimes: any_mapped.then_some(self.regimes),
            counts: self.counts,
            exposure: exposure_rows(&self.breakdown),
            breakdown: self.breakdown,
            blocks,
            errors,
        }
    }
}

/// The breakdown regrouped by Key exposure, one row for each of the four values
/// even when no input has it.
fn exposure_rows(breakdown: &[BreakdownRow]) -> Vec<ExposureRow> {
    [
        KeyExposure::ExposedInOutput,
        KeyExposure::HashedUntilSpend,
        KeyExposure::NoKey,
        KeyExposure::Undetermined,
    ]
    .into_iter()
    .map(|key_exposure| {
        let mut row = ExposureRow {
            key_exposure,
            mapped_inputs: 0,
            baseline_weight: 0,
            migrated_weight: 0,
            unmapped_inputs: 0,
            unmapped_baseline_weight: 0,
        };
        for kind_row in breakdown {
            match kind_row.kind {
                BreakdownKind::Mapped(spend_type) if spend_type.key_exposure() == key_exposure => {
                    row.mapped_inputs += kind_row.inputs;
                    row.baseline_weight += kind_row.baseline_weight;
                    row.migrated_weight += kind_row.migrated_weight.unwrap_or(0);
                }
                BreakdownKind::Unmapped(reason) if reason.key_exposure() == key_exposure => {
                    row.unmapped_inputs += kind_row.inputs;
                    row.unmapped_baseline_weight += kind_row.baseline_weight;
                }
                BreakdownKind::Mapped(_) | BreakdownKind::Unmapped(_) => {}
            }
        }
        row
    })
    .collect()
}

/// Adds one input to the row for its kind, starting that row if it is the
/// first input of its kind.
fn add_to_breakdown(breakdown: &mut Vec<BreakdownRow>, input: &InputResult) {
    let (kind, migrated_weight) = match *input {
        InputResult::Mapped {
            spend_type,
            template_weight,
            ..
        } => (BreakdownKind::Mapped(spend_type), Some(template_weight)),
        InputResult::Unmapped { reason, .. } => (BreakdownKind::Unmapped(reason), None),
    };
    let index = breakdown
        .iter()
        .position(|row| row.kind == kind)
        .unwrap_or_else(|| {
            breakdown.push(BreakdownRow {
                kind,
                inputs: 0,
                baseline_weight: 0,
                migrated_weight: migrated_weight.map(|_| 0),
            });
            breakdown.len() - 1
        });
    let row = &mut breakdown[index];
    row.inputs += 1;
    row.baseline_weight += input.baseline_weight();
    row.migrated_weight = row.migrated_weight.zip(migrated_weight).map(|(a, b)| a + b);
}
