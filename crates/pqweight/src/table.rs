//! The weight/fee table: one typical payment per **Transaction shape**, its
//! inputs spent with each PQ signer, priced under each **Pricing regime**.
//!
//! Byte layouts are in `docs/migration-templates.md`, "Transaction shape".

use crate::MAX_BLOCK_WEIGHT;
use crate::migration::{ParameterSet, compact_size_len, push_opcode_len};

/// A **Transaction shape**: a synthetic transaction described only by its
/// input and output counts, with every input spent the same way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransactionShape {
    /// Number of inputs.
    pub inputs: u64,
    /// Number of outputs, each a 34-byte scriptPubKey.
    pub outputs: u64,
}

/// The shapes the table has a row for: 1-in/1-out, 1-in/2-out, 2-in/2-out.
pub const TRANSACTION_SHAPES: [TransactionShape; 3] = [
    TransactionShape {
        inputs: 1,
        outputs: 1,
    },
    TransactionShape {
        inputs: 1,
        outputs: 2,
    },
    TransactionShape {
        inputs: 2,
        outputs: 2,
    },
];

/// A PQ signer as the table spends it: a name, its signature size, and the
/// bytes its leaf pushes before `OP_CHECKSIG`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Signer {
    /// Display name, such as `ML-DSA-44` or `SHRINCS stateful k=1`.
    pub name: &'static str,
    /// PQ signature bytes.
    pub signature_size: u64,
    /// Bytes the leaf pushes as the key: the public key, or `flag || pk` for
    /// SHRINCS.
    pub key_push_size: u64,
}

/// A **Pricing regime**: how a migrated transaction's bytes count toward block
/// limits and fees. Only `Today` is a rule in force; the others are
/// hypotheticals from public discussion, not proposals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PricingRegime {
    /// (a) Today's segwit Weight.
    Today,
    /// (b) Each PQ signature byte weighs 4/6 WU instead of 1, rounded up once
    /// per transaction; length prefixes and keys stay at 1 WU. ajtowns'
    /// hypothetical 1:6 example, not a proposal.
    OneToSix,
    /// (c) Each PQ signature item, length prefix included, leaves the witness
    /// for a separate pqdata area that does not count toward the 4,000,000 WU
    /// limit and holds the items as they left; keys stay in
    /// the witness. The area holds [`PQDATA_AREA_BYTES`] per block (ajtowns'
    /// sizing, not a proposal), and no proposal prices it, so there is no fee.
    PqdataArea,
}

impl PricingRegime {
    /// Whether a proposal prices this regime's bytes, so it has a fee. No
    /// proposal prices the pqdata area.
    #[must_use]
    pub fn has_fee(self) -> bool {
        self != Self::PqdataArea
    }
}

/// What a row costs under one Pricing regime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegimeCost {
    /// Weight counted toward the 4,000,000 WU block limit.
    pub weight: u64,
    /// `weight` divided by 4, rounded up.
    pub vsize: u64,
    /// The fee at [`TABLE_FEE_RATE`], or `None` where no proposal prices the
    /// regime's bytes.
    pub fee: Option<u64>,
    /// Bytes outside the 4,000,000 WU limit, in a separate area.
    pub pqdata_bytes: u64,
    /// Transactions of this row that fit one block, rounded down.
    pub max_txs_per_block: u64,
}

/// The one fee rate the table states, in sat/vB.
pub const TABLE_FEE_RATE: u64 = 10;

/// The pqdata area's capacity per block under [`PricingRegime::PqdataArea`]:
/// ajtowns' sizing, not a proposal.
pub const PQDATA_AREA_BYTES: u64 = 10_000_000;

/// One table row: a shape spent with one signer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableRow {
    /// The Transaction shape.
    pub shape: TransactionShape,
    /// The signer every input uses.
    pub signer: Signer,
    /// The same shape spent by P2TR key-path today, the ratio's denominator.
    pub baseline_weight: u64,
}

/// Version 4, input count 1, output count 1 and locktime 4, at 4 WU each,
/// plus the segwit marker and flag at 1 WU each. Counts stay 1 byte below 253.
const OVERHEAD_WEIGHT: u64 = 4 * (4 + 1 + 1 + 4) + 2;

/// An output: value 8, script length 1, 34-byte scriptPubKey, at 4 WU each.
const OUTPUT_WEIGHT: u64 = 4 * (8 + 1 + 34);

/// An input's non-witness bytes: outpoint 36, empty scriptSig's length 1,
/// sequence 4, at 4 WU each.
const INPUT_NON_WITNESS_WEIGHT: u64 = 4 * (36 + 1 + 4);

/// A P2TR key-path witness: item count 1, length 1, 64-byte Schnorr signature.
const P2TR_KEY_PATH_WITNESS: u64 = 1 + 1 + 64;

/// A transaction's size under one Pricing regime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegimeWeight {
    /// Weight counted toward the 4,000,000 WU block limit.
    pub weight: u64,
    /// `weight` divided by 4, rounded up.
    pub vsize: u64,
    /// Bytes outside the 4,000,000 WU limit, in a separate area. Zero except
    /// under [`PricingRegime::PqdataArea`].
    pub pqdata_bytes: u64,
}

/// What one transaction's PQ signatures take up, the input every regime's
/// rule needs beyond today's weight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct PqSignatures {
    /// The PQ signatures' own bytes, summed over the transaction.
    pub(crate) bytes: u64,
    /// The signature items as they sit in the pqdata area: each item's
    /// length prefix and bytes.
    pub(crate) item_bytes: u64,
    /// Witness bytes that leave when the signature items move out: each
    /// item's length prefix and bytes, plus however much shorter each input's
    /// item count gets.
    pub(crate) witness_bytes: u64,
}

/// Prices one transaction, whose weight today is `weight`, under `regime`.
/// The one place each regime's rule is written; `docs/migration-templates.md`
/// states the same rules.
pub(crate) fn regime_weight(
    regime: PricingRegime,
    weight: u64,
    signatures: PqSignatures,
) -> RegimeWeight {
    let (weight, pqdata_bytes) = match regime {
        PricingRegime::Today => (weight, 0),
        PricingRegime::OneToSix => (
            weight - signatures.bytes + (4 * signatures.bytes).div_ceil(6),
            0,
        ),
        PricingRegime::PqdataArea => (weight - signatures.witness_bytes, signatures.item_bytes),
    };
    RegimeWeight {
        weight,
        vsize: weight.div_ceil(4),
        pqdata_bytes,
    }
}

impl TableRow {
    /// What this row costs under `regime`.
    #[must_use]
    pub fn cost(&self, regime: PricingRegime) -> RegimeCost {
        let inputs = self.shape.inputs;
        let today = OVERHEAD_WEIGHT
            + inputs * INPUT_NON_WITNESS_WEIGHT
            + self.shape.outputs * OUTPUT_WEIGHT
            + inputs * pq_witness_size(self.signer);
        // The item count stays 1 byte: two items remain per input.
        let signatures = PqSignatures {
            bytes: inputs * self.signer.signature_size,
            item_bytes: inputs * signature_item_size(self.signer),
            witness_bytes: inputs * signature_item_size(self.signer),
        };
        let RegimeWeight {
            weight,
            vsize,
            pqdata_bytes,
        } = regime_weight(regime, today, signatures);
        let by_weight = MAX_BLOCK_WEIGHT / weight;
        RegimeCost {
            weight,
            vsize,
            fee: regime.has_fee().then_some(vsize * TABLE_FEE_RATE),
            pqdata_bytes,
            max_txs_per_block: match pqdata_bytes {
                0 => by_weight,
                bytes => by_weight.min(PQDATA_AREA_BYTES / bytes),
            },
        }
    }
}

/// The signature as a witness item: its compact-size length and its bytes.
fn signature_item_size(signer: Signer) -> u64 {
    compact_size_len(signer.signature_size) + signer.signature_size
}

/// A depth-1 P2MR leaf spend's witness, `[sig, <push key> OP_CHECKSIG, cb]`:
/// item count 1, each item with its compact-size length, a 33-byte control
/// block (control byte plus one 32-byte sibling hash).
fn pq_witness_size(signer: Signer) -> u64 {
    let leaf = push_opcode_len(signer.key_push_size) + signer.key_push_size + 1;
    let control_block = 33;
    1 + signature_item_size(signer)
        + compact_size_len(leaf)
        + leaf
        + compact_size_len(control_block)
        + control_block
}

fn signers() -> Vec<Signer> {
    let fixed = [
        ("ML-DSA-44", ParameterSet::MlDsa44),
        ("ML-DSA-65", ParameterSet::MlDsa65),
        ("ML-DSA-87", ParameterSet::MlDsa87),
        ("Falcon-512", ParameterSet::Falcon512),
        ("SLH-DSA-128s", ParameterSet::SlhDsa128s),
        ("SLH-DSA-128f", ParameterSet::SlhDsa128f),
    ];
    let shrincs = [
        ("SHRINCS stateful k=1", SHRINCS_STATEFUL_K1),
        ("SHRINCS stateful k=5", SHRINCS_STATEFUL_K5),
        ("SHRINCS stateless", SHRINCS_STATELESS),
    ];
    fixed
        .into_iter()
        .map(|(name, set)| Signer {
            name,
            signature_size: set.signature_size(),
            key_push_size: set.public_key_size(),
        })
        .chain(shrincs.into_iter().map(|(name, signature_size)| Signer {
            name,
            signature_size,
            key_push_size: SHRINCS_KEY_PUSH,
        }))
        .collect()
}

// SHRINCS sizes are table-only (they depend on k, which `ParameterSet` can't
// hold). Source: the draft BIP `SHRINCS/shrincs-bip` at commit
// ab78e53e09736576adc53a76a0e6aa0efbc8b6b7 (2026-11-30); the draft moves, so
// recheck against a newer commit before citing.

/// `SHRINCS.md`: a stateful signature is leaf height 1 + randomizer 16 + leaf
/// index 1 (k ≤ 8) + FXMSS `2 + 512 + 16k`. The first signature, k = 1.
const SHRINCS_STATEFUL_K1: u64 = 548;
/// The same at k = 5: 548 + 16 × 4.
const SHRINCS_STATEFUL_K5: u64 = 612;
/// `SHRINCS.md`, `SHRINCS_SL_SIGNATURE_SIZE`.
const SHRINCS_STATELESS: u64 = 5_777;
/// The 48-byte public key with its 1-byte algorithm flag prefix,
/// `flag || pubkey`, as leaf version 0xC2 reads it
/// (`leaf-version-0xC2.mediawiki`).
const SHRINCS_KEY_PUSH: u64 = 1 + 48;

fn p2tr_key_path_weight(shape: TransactionShape) -> u64 {
    OVERHEAD_WEIGHT
        + shape.inputs * (INPUT_NON_WITNESS_WEIGHT + P2TR_KEY_PATH_WITNESS)
        + shape.outputs * OUTPUT_WEIGHT
}

/// Every Transaction shape × signer, in shape order then signer order.
#[must_use]
pub fn table() -> Vec<TableRow> {
    TRANSACTION_SHAPES
        .into_iter()
        .flat_map(|shape| {
            signers().into_iter().map(move |signer| TableRow {
                shape,
                signer,
                baseline_weight: p2tr_key_path_weight(shape),
            })
        })
        .collect()
}
