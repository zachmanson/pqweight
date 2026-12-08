//! Fetching a transaction by txid from a mempool.space-style REST API. The only
//! network code in pqweight: the library stays I/O-free.
//!
//! What a Fetched transaction can be trusted for: its non-witness bytes are
//! checked by recomputing the txid. Its witness, and the fee the explorer
//! reports, are not covered by the txid, so they are taken on trust.

/// The API used when neither `--api` nor `PQWEIGHT_API` names one.
pub const DEFAULT_API: &str = "https://mempool.space/api";

/// All the bitcoin there will ever be, in satoshis: no fee can be more.
const MAX_MONEY: u64 = 21_000_000 * 100_000_000;

/// How long one request may take, connecting included.
const TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

/// A transaction fetched by txid, with the checks in [`fetch`] passed.
pub struct Fetched {
    /// The raw transaction. Its txid is checked; its witness is not.
    pub bytes: Vec<u8>,
    /// The API base URL it came from, as given.
    pub api: String,
    /// The fee the explorer says it paid, in satoshis. Checked only to be at
    /// most [`MAX_MONEY`]; otherwise taken on trust.
    pub fee: u64,
}

/// Whether `text` is a txid rather than raw transaction hex: exactly 64 hex
/// digits. No valid raw transaction is 32 bytes, so the two can't collide.
pub fn is_txid(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// The API base URL: `--api` if given, else `PQWEIGHT_API` if set and not
/// empty, else [`DEFAULT_API`]. A trailing `/` is dropped.
pub fn api_base(flag: Option<&str>) -> String {
    let env = std::env::var("PQWEIGHT_API").ok();
    let api = flag
        .or(env.as_deref().filter(|api| !api.is_empty()))
        .unwrap_or(DEFAULT_API);
    api.trim_end_matches('/').to_string()
}

/// Fetches `txid`'s raw bytes (`GET {api}/tx/{txid}/hex`) and its fee and
/// weight (`GET {api}/tx/{txid}`). Fails if the bytes don't hash to `txid`,
/// or if their weight isn't the weight the explorer reports for them: a cheap
/// consistency check, not a verification, since an explorer can make both
/// agree.
pub fn fetch(txid: &str, api: &str) -> Result<Fetched, String> {
    let txid = txid.to_ascii_lowercase();
    let hex = get(api, &format!("/tx/{txid}/hex"), &txid)?;
    let bytes = crate::decode_hex(hex.trim())
        .map_err(|_| format!("{api} returned something that isn't transaction hex for {txid}"))?;
    let computed = pqweight::txid(&bytes)
        .map_err(|err| format!("{api} returned bytes for {txid} that aren't a transaction: {err}"))?
        .to_string();
    if computed != txid {
        return Err(format!(
            "{api} returned the wrong transaction: asked for {txid}, got bytes with txid {computed}"
        ));
    }

    let info = get(api, &format!("/tx/{txid}"), &txid)?;
    let info: serde_json::Value = serde_json::from_str(&info)
        .map_err(|_| format!("{api} returned something that isn't JSON for tx {txid}"))?;
    let field = |name: &str| {
        info[name]
            .as_u64()
            .ok_or_else(|| format!("{api} reported no {name} for {txid}"))
    };
    let fee = field("fee")?;
    if fee > MAX_MONEY {
        return Err(format!(
            "{api} reports an impossible fee for {txid}: {fee} sat is more than all bitcoin"
        ));
    }
    let reported_weight = field("weight")?;
    let weight = pqweight::transaction_weight(&bytes)
        .map_err(|err| err.to_string())?
        .weight;
    if reported_weight != weight {
        return Err(format!(
            "{api} is inconsistent: it reports weight {reported_weight} for {txid}, but the bytes it returned weigh {weight}"
        ));
    }
    Ok(Fetched {
        bytes,
        api: api.to_string(),
        fee,
    })
}

/// The body of `GET {api}{path}`, or one line saying what went wrong.
fn get(api: &str, path: &str, txid: &str) -> Result<String, String> {
    let url = format!("{api}{path}");
    // ureq sets no timeout by default, so a server that accepts the
    // connection and never answers would hang the command.
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .build()
        .into();
    let mut response = agent.get(&url).call().map_err(|err| match err {
        // A base URL that isn't an API base (missing its `/api`) 404s too.
        ureq::Error::StatusCode(404) => {
            format!("transaction {txid} not found at {api} (is {api} a mempool/esplora API base?)")
        }
        ureq::Error::StatusCode(status) => format!("{api} answered HTTP {status} for {url}"),
        other => format!("could not reach {api}: {other}"),
    })?;
    response
        .body_mut()
        .read_to_string()
        .map_err(|err| format!("could not read the response from {url}: {err}"))
}
