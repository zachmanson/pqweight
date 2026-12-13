//! The **Prevout check**: each input's Baseline spend type or Unmapped reason,
//! from `pqweight::migrate`, against the output it spends. The output's type
//! must be one that spend type allows, and whatever the spend reveals must hash
//! to the output's commitment. Shared by the Fixture tests and the
//! `prevout-check` example, so the check CI runs is the one the Coverage
//! samples are checked with.
//!
//! The spend is read and hashed with `rust-bitcoin` (dev-dependency only, ADR
//! 0001), never with pqweight's own parser or hashes. Like the Second
//! calculation, this is never an Oracle.

// Each test binary compiles this module separately and uses only some of it.
#![allow(dead_code)]

use std::fmt;

use bitcoin::hashes::Hash;
use bitcoin::script::Instruction;
use bitcoin::secp256k1::{Secp256k1, XOnlyPublicKey};
use bitcoin::taproot::ControlBlock;
use bitcoin::{
    PubkeyHash, Script, ScriptBuf, ScriptHash, Transaction, TxIn, WPubkeyHash, WScriptHash,
};
use pqweight::{
    BaselineSpendType, InputResult, ParameterSet, UnmappedReason, migrate, parse_block,
};

/// The type of a spent scriptPubKey, read from its bytes with `rust-bitcoin`'s
/// predicates. Never the explorer's label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OutputType {
    P2pkh,
    P2sh,
    P2wpkh,
    P2wsh,
    P2tr,
    /// `OP_1 <0x4e73>`.
    PayToAnchor,
    /// A witness program of any other version or length.
    OtherWitnessProgram,
    P2pk,
    BareMultisig,
    /// A single `OP_1` to `OP_16`: leaves true on an empty stack.
    BareTrue,
    /// Anything the other types don't name.
    Other,
}

impl OutputType {
    pub fn of(script_pubkey: &Script) -> Self {
        let bytes = script_pubkey.as_bytes();
        // Pay-to-anchor is also a witness program, so it is matched first.
        if script_pubkey == ScriptBuf::new_p2a().as_script() {
            Self::PayToAnchor
        } else if script_pubkey.is_p2tr() {
            Self::P2tr
        } else if script_pubkey.is_p2wsh() {
            Self::P2wsh
        } else if script_pubkey.is_p2wpkh() {
            Self::P2wpkh
        } else if script_pubkey.is_witness_program() {
            Self::OtherWitnessProgram
        } else if script_pubkey.is_p2sh() {
            Self::P2sh
        } else if script_pubkey.is_p2pkh() {
            Self::P2pkh
        } else if script_pubkey.is_p2pk() {
            Self::P2pk
        } else if script_pubkey.is_multisig() {
            Self::BareMultisig
        } else if let [op] = bytes
            && (0x51..=0x60).contains(op)
        {
            Self::BareTrue
        } else {
            Self::Other
        }
    }
}

impl fmt::Display for OutputType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::P2pkh => "P2PKH",
            Self::P2sh => "P2SH",
            Self::P2wpkh => "P2WPKH",
            Self::P2wsh => "P2WSH",
            Self::P2tr => "P2TR",
            Self::PayToAnchor => "pay-to-anchor",
            Self::OtherWitnessProgram => "other witness program",
            Self::P2pk => "P2PK",
            Self::BareMultisig => "bare multisig",
            Self::BareTrue => "bare OP_1 to OP_16",
            Self::Other => "other",
        })
    }
}

/// The scriptPubKey of every output one transaction spends, in input order
/// (`None` for a coinbase input).
pub type Prevouts = Vec<Option<Vec<u8>>>;

/// How much of the spent output the check could confirm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Commitment {
    /// What the spend reveals hashes to the output's commitment.
    Checked,
    /// Only the output's type: the spend reveals nothing the output commits to.
    TypeOnly,
    /// Nothing beyond the type rule: the classification names only a shape.
    NotChecked,
}

/// What the check found for one input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// A coinbase input spends no output, so there is nothing to check.
    Coinbase,
    /// The spent output is of a type the classification allows, and its
    /// commitment, if checked, matches.
    Agrees(Commitment),
    /// The classification doesn't allow the spent output's type.
    WrongOutputType,
    /// The output's type is allowed but this commitment doesn't hold.
    CommitmentMismatch(&'static str),
}

impl Outcome {
    /// Whether the classification and the spent output disagree.
    pub fn is_mismatch(&self) -> bool {
        matches!(self, Self::WrongOutputType | Self::CommitmentMismatch(_))
    }
}

/// The label of an input with Unmapped reason Unknown, whose spent outputs the
/// example breaks down by type.
pub const UNKNOWN: &str = "Unmapped: unknown";

/// One input's classification and what the check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputCheck {
    /// The Baseline spend type or Unmapped reason, as the ticket's table names it.
    pub label: &'static str,
    /// The spent output's type, `None` for a coinbase input.
    pub output: Option<OutputType>,
    pub outcome: Outcome,
}

/// Checks every input of a raw transaction against the scriptPubKeys of the
/// outputs it spends, given in input order (`None` for a coinbase input).
pub fn check_transaction(
    bytes: &[u8],
    prevouts: &[Option<Vec<u8>>],
) -> Result<Vec<InputCheck>, String> {
    let migration = migrate(
        bytes,
        ParameterSet::MlDsa44.sizes(),
        &ParameterSet::MlDsa44.assumptions(),
    )
    .map_err(|e| format!("pqweight: {e:?}"))?;
    let tx: Transaction =
        bitcoin::consensus::deserialize(bytes).map_err(|e| format!("rust-bitcoin: {e}"))?;
    if migration.inputs.len() != tx.input.len() {
        return Err(format!(
            "pqweight has {} input results for {} inputs",
            migration.inputs.len(),
            tx.input.len()
        ));
    }
    if prevouts.len() != tx.input.len() {
        return Err(format!(
            "{} prevouts for {} inputs",
            prevouts.len(),
            tx.input.len()
        ));
    }
    migration
        .inputs
        .iter()
        .zip(&tx.input)
        .zip(prevouts)
        .enumerate()
        .map(|(index, ((result, input), prevout))| {
            let is_coinbase = matches!(
                result,
                InputResult::Mapped {
                    spend_type: BaselineSpendType::Coinbase,
                    ..
                }
            );
            match (is_coinbase, prevout) {
                (true, None) => Ok(InputCheck {
                    label: Row::of(result).label,
                    output: None,
                    outcome: Outcome::Coinbase,
                }),
                (false, Some(script_pubkey)) => Ok(check_input(
                    result,
                    input,
                    Script::from_bytes(script_pubkey),
                )),
                (true, Some(_)) => Err(format!(
                    "input {index} is a coinbase input but has a prevout"
                )),
                (false, None) => Err(format!(
                    "input {index} is not a coinbase input but has no prevout"
                )),
            }
        })
        .collect()
}

/// Checks every transaction of a raw block, after `pqweight::parse_block` has
/// verified it, given each transaction's prevouts in block order.
pub fn check_block(bytes: &[u8], prevouts: &[Prevouts]) -> Result<Vec<Vec<InputCheck>>, String> {
    let block = parse_block(bytes).map_err(|e| format!("pqweight: {e:?}"))?;
    if prevouts.len() != block.transactions.len() {
        return Err(format!(
            "prevouts for {} transactions, the block has {}",
            prevouts.len(),
            block.transactions.len()
        ));
    }
    block
        .transactions
        .iter()
        .zip(prevouts)
        .map(|(tx, prevouts)| check_transaction(tx, prevouts))
        .collect()
}

fn check_input(result: &InputResult, input: &TxIn, script_pubkey: &Script) -> InputCheck {
    let row = Row::of(result);
    let output = OutputType::of(script_pubkey);
    let outcome = if row.outputs.allow(output) {
        match row.commitment.check(input, script_pubkey) {
            Ok(commitment) => Outcome::Agrees(commitment),
            Err(failed) => Outcome::CommitmentMismatch(failed),
        }
    } else {
        Outcome::WrongOutputType
    };
    InputCheck {
        label: row.label,
        output: Some(output),
        outcome,
    }
}

/// One row of the ticket's table: a classification's name, the outputs it may
/// spend and the commitment checked.
struct Row {
    label: &'static str,
    outputs: Outputs,
    commitment: CommitmentRule,
}

impl Row {
    fn of(result: &InputResult) -> Self {
        use BaselineSpendType as S;
        use CommitmentRule as C;
        use OutputType as O;
        use UnmappedReason as U;
        let one_of = Outputs::OneOf;
        let (label, outputs, commitment) = match *result {
            InputResult::Mapped { spend_type, .. } => match spend_type {
                S::P2wpkh => ("P2WPKH", one_of(&[O::P2wpkh]), C::WitnessPubkey),
                S::P2shP2wpkh => ("P2SH-P2WPKH", one_of(&[O::P2sh]), C::P2shWitnessPubkey),
                S::P2pkh => ("P2PKH", one_of(&[O::P2pkh]), C::ScriptSigPubkey),
                S::P2wshMultisig(_) => ("P2WSH multisig", one_of(&[O::P2wsh]), C::WitnessScript),
                S::P2wshContract => ("P2WSH contract", one_of(&[O::P2wsh]), C::WitnessScript),
                S::P2shP2wshMultisig(_) => (
                    "P2SH-P2WSH multisig",
                    one_of(&[O::P2sh]),
                    C::P2shWitnessScript,
                ),
                S::P2shP2wshContract => (
                    "P2SH-P2WSH contract",
                    one_of(&[O::P2sh]),
                    C::P2shWitnessScript,
                ),
                S::P2shMultisig(_) => ("P2SH multisig", one_of(&[O::P2sh]), C::RedeemScript),
                S::P2trKeyPath => ("P2TR key-path", one_of(&[O::P2tr]), C::TypeOnly),
                S::P2trScriptPathSingleKey => (
                    "P2TR script-path single-key",
                    one_of(&[O::P2tr]),
                    C::TapLeaf,
                ),
                S::P2trScriptPathMultiKey => {
                    ("P2TR script-path multi-key", one_of(&[O::P2tr]), C::TapLeaf)
                }
                S::PayToAnchor => (
                    "Pay-to-anchor",
                    one_of(&[O::PayToAnchor, O::BareTrue]),
                    C::TypeOnly,
                ),
                S::Coinbase => ("Coinbase", Outputs::Any, C::NotChecked),
            },
            InputResult::Unmapped { reason, .. } => match reason {
                U::P2trScriptPath => (
                    "Unmapped: P2TR script-path",
                    one_of(&[O::P2tr]),
                    C::TapLeafIfItParses,
                ),
                U::P2trKeyPathAnnex => (
                    "Unmapped: P2TR key-path annex",
                    one_of(&[O::P2tr]),
                    C::TypeOnly,
                ),
                U::P2wshNonMultisig => (
                    "Unmapped: P2WSH non-multisig",
                    one_of(&[O::P2wsh]),
                    C::WitnessScript,
                ),
                U::P2shSegwitNonMultisig => (
                    "Unmapped: P2SH-wrapped segwit non-multisig",
                    one_of(&[O::P2sh]),
                    C::RedeemScript,
                ),
                U::P2shNonMultisig => (
                    "Unmapped: P2SH non-multisig",
                    one_of(&[O::P2sh]),
                    C::RedeemScript,
                ),
                U::P2pk => ("Unmapped: P2PK", one_of(&[O::P2pk]), C::TypeOnly),
                U::BareMultisig => (
                    "Unmapped: bare multisig",
                    one_of(&[O::BareMultisig]),
                    C::TypeOnly,
                ),
                U::LegacyOther => (
                    "Unmapped: legacy other",
                    Outputs::NotWitnessProgram,
                    C::NotChecked,
                ),
                U::Unknown => (UNKNOWN, Outputs::Any, C::NotChecked),
            },
        };
        Self {
            label,
            outputs,
            commitment,
        }
    }
}

/// The outputs a classification may spend.
enum Outputs {
    OneOf(&'static [OutputType]),
    /// Any output but a witness program: a segwit output can't be spent with a
    /// non-empty scriptSig.
    NotWitnessProgram,
    Any,
}

impl Outputs {
    fn allow(&self, output: OutputType) -> bool {
        match self {
            Self::OneOf(types) => types.contains(&output),
            Self::NotWitnessProgram => !matches!(
                output,
                OutputType::P2wpkh
                    | OutputType::P2wsh
                    | OutputType::P2tr
                    | OutputType::PayToAnchor
                    | OutputType::OtherWitnessProgram
            ),
            Self::Any => true,
        }
    }
}

/// What a classification's spend reveals, and how it must hash to the output.
enum CommitmentRule {
    /// P2WPKH: HASH160(witness pubkey) = program.
    WitnessPubkey,
    /// P2SH-P2WPKH: HASH160(redeem script) = script hash, and the redeem
    /// script is the P2WPKH program of HASH160(witness pubkey).
    P2shWitnessPubkey,
    /// P2PKH: HASH160(scriptSig pubkey) = key hash.
    ScriptSigPubkey,
    /// P2WSH: SHA256(witnessScript) = program.
    WitnessScript,
    /// P2SH-P2WSH: HASH160(redeem script) = script hash, and the redeem script
    /// is the P2WSH program of SHA256(witnessScript).
    P2shWitnessScript,
    /// P2SH: HASH160(last scriptSig push) = script hash.
    RedeemScript,
    /// P2TR script path: the output key is the internal key tweaked with the
    /// Merkle root from the leaf and control block path, parity matching.
    TapLeaf,
    /// As `TapLeaf` when the control block parses, otherwise type only.
    TapLeafIfItParses,
    TypeOnly,
    NotChecked,
}

impl CommitmentRule {
    /// The commitment confirmed, or the one that fails.
    fn check(&self, input: &TxIn, script_pubkey: &Script) -> Result<Commitment, &'static str> {
        let witness_last = || input.witness.last().unwrap_or_default();
        let holds = |ok: bool, what| if ok { Ok(()) } else { Err(what) };
        match self {
            Self::WitnessPubkey => holds(
                script_pubkey
                    == ScriptBuf::new_p2wpkh(&WPubkeyHash::hash(witness_last())).as_script(),
                "HASH160(witness pubkey) = program",
            )?,
            Self::P2shWitnessPubkey => {
                let redeem_script = redeem_script(input)?;
                holds(
                    script_pubkey == p2sh(redeem_script).as_script(),
                    "HASH160(redeem script) = script hash",
                )?;
                holds(
                    redeem_script
                        == ScriptBuf::new_p2wpkh(&WPubkeyHash::hash(witness_last())).as_script(),
                    "HASH160(witness pubkey) = the redeem script's program",
                )?;
            }
            Self::ScriptSigPubkey => {
                let pubkey = last_push(input).ok_or("scriptSig ends with a pubkey push")?;
                holds(
                    script_pubkey == ScriptBuf::new_p2pkh(&PubkeyHash::hash(pubkey)).as_script(),
                    "HASH160(scriptSig pubkey) = key hash",
                )?;
            }
            Self::WitnessScript => holds(
                script_pubkey == p2wsh(witness_last()).as_script(),
                "SHA256(witnessScript) = program",
            )?,
            Self::P2shWitnessScript => {
                let redeem_script = redeem_script(input)?;
                holds(
                    script_pubkey == p2sh(redeem_script).as_script(),
                    "HASH160(redeem script) = script hash",
                )?;
                holds(
                    redeem_script == p2wsh(witness_last()).as_script(),
                    "SHA256(witnessScript) = the redeem script's program",
                )?;
            }
            Self::RedeemScript => holds(
                script_pubkey == p2sh(redeem_script(input)?).as_script(),
                "HASH160(redeem script) = script hash",
            )?,
            Self::TapLeaf => {
                if tap_leaf(input, script_pubkey)? == Commitment::TypeOnly {
                    return Err("leaf and control block parse");
                }
            }
            Self::TapLeafIfItParses => return tap_leaf(input, script_pubkey),
            Self::TypeOnly => return Ok(Commitment::TypeOnly),
            Self::NotChecked => return Ok(Commitment::NotChecked),
        }
        Ok(Commitment::Checked)
    }
}

/// The last push of the scriptSig: a P2SH redeem script or a P2PKH pubkey.
fn last_push(input: &TxIn) -> Option<&[u8]> {
    match input.script_sig.instructions().last()? {
        Ok(Instruction::PushBytes(push)) => Some(push.as_bytes()),
        _ => None,
    }
}

fn redeem_script(input: &TxIn) -> Result<&Script, &'static str> {
    last_push(input)
        .map(Script::from_bytes)
        .ok_or("scriptSig ends with a redeem script push")
}

fn p2sh(redeem_script: &Script) -> ScriptBuf {
    ScriptBuf::new_p2sh(&ScriptHash::hash(redeem_script.as_bytes()))
}

fn p2wsh(witness_script: &[u8]) -> ScriptBuf {
    ScriptBuf::new_p2wsh(&WScriptHash::hash(witness_script))
}

/// Checks a P2TR script-path spend's leaf and control block against the output
/// key (BIP 341: the annex, if any, removed first). `TypeOnly` when there is no
/// leaf and control block that parse, `Err` when they don't commit to the key.
fn tap_leaf(input: &TxIn, script_pubkey: &Script) -> Result<Commitment, &'static str> {
    let (Some(leaf), Some(control_block)) = (
        input.witness.taproot_leaf_script(),
        input.witness.taproot_control_block(),
    ) else {
        return Ok(Commitment::TypeOnly);
    };
    let Ok(control_block) = ControlBlock::decode(control_block) else {
        return Ok(Commitment::TypeOnly);
    };
    let output_key = XOnlyPublicKey::from_slice(&script_pubkey.as_bytes()[2..])
        .map_err(|_| "the output key is a valid x-only key")?;
    if control_block.verify_taproot_commitment(
        &Secp256k1::verification_only(),
        output_key,
        leaf.script,
    ) {
        Ok(Commitment::Checked)
    } else {
        Err("output key = internal key tweaked with the leaf's Merkle root")
    }
}
