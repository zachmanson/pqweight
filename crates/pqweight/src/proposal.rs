//! The **Signers** the two current draft soft forks add: secp256k1 and P-521
//! keys in a P2MR leaf, SHRINCS at a stated signature count k (stateful) or
//! stateless, and P-521 and SHRINCS combined in one key. A stateful SHRINCS
//! signature grows with k, so none of these is a
//! [`ParameterSet`](crate::ParameterSet).
//!
//! Sources, all drafts that move, so recheck against a newer commit before
//! citing:
//!
//! - Hashstone: `bip-tapscript-c2.md` and `bip-p521-schnorr.md` in
//!   `bitcoin-hashstone/bips` PR #4 at commit
//!   621d3bb8e3ccf8643a1313177a997361cb538d52 (2026-12-22). Keys are pushed
//!   plain.
//! - SHRINCS: `bip-0363.md` in `bitcoin/bips` PR #2407 at commit
//!   19e39029f73ff8a1b096ec67798d8d9675955406 (2026-12-18).
//! - Waystone: its proposal text (2026-12-17). No BIP draft of it was found.
//!
//! Both proposals make the trailing `hash_type` byte optional, so no signature
//! here has one.

use crate::migration::SignatureSizes;

/// A signer from a current draft soft fork, with cited sizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProposalSigner {
    /// BIP 340 Schnorr in a P2MR leaf: 64-byte signature, 32-byte key.
    Secp256k1,
    /// P-521 Schnorr: 132-byte signature, 66-byte key.
    P521,
    /// SHRINCS stateful, the key's first signature (k = 1): 548 bytes.
    ShrincsK1,
    /// SHRINCS stateful, the key's fifth signature (k = 5): 612 bytes.
    ShrincsK5,
    /// SHRINCS stateless: 5,777 bytes.
    ShrincsStateless,
    /// P-521 and SHRINCS stateful at k = 1, concatenated: 679 bytes.
    P521ShrincsK1,
    /// P-521 and SHRINCS stateless, concatenated: 5,908 bytes.
    P521ShrincsStateless,
}

/// BIP 363: a stateful signature is leaf height 1 + randomizer 16 + leaf
/// index 1 (k ≤ 8) + FXMSS `2 + 512 + 16k`, so 532 + 16k. This needs an
/// unbalanced tree that can make at least k + 1 signatures: the last one it makes
/// sits at the same depth as the one before it, so it is 16 bytes shorter.
const fn stateful_size(k: u64) -> u64 {
    1 + 16 + 1 + 2 + 512 + 16 * k
}
/// BIP 363, `SHRINCS_SL_SIGNATURE_SIZE`.
const STATELESS: u64 = 5_777;
/// BIP 363: `pk_seed || sl_root || sf_root`.
const SHRINCS_KEY: u64 = 48;

/// `bip-p521-schnorr.md`: a 66-byte nonce point and a 66-byte scalar.
const P521_SIGNATURE: u64 = 132;
/// `bip-p521-schnorr.md`: a full point, its parity in a spare bit.
const P521_KEY: u64 = 66;
/// The P-521 part of a Waystone signature. Its proposal text gives the size
/// and no encoding.
const WAYSTONE_P521_SIGNATURE: u64 = 131;
/// A Waystone P-521 + SHRINCS key: a 1-byte key type, then both keys.
const WAYSTONE_HYBRID_KEY: u64 = 1 + P521_KEY + SHRINCS_KEY;

impl ProposalSigner {
    /// Which SHRINCS signature of its key this is, for a stateful signer;
    /// `None` for every other.
    fn k(self) -> Option<u64> {
        match self {
            Self::ShrincsK1 | Self::P521ShrincsK1 => Some(1),
            Self::ShrincsK5 => Some(5),
            Self::Secp256k1 | Self::P521 | Self::ShrincsStateless | Self::P521ShrincsStateless => {
                None
            }
        }
    }

    /// This signer's cited **Signature sizes**, both as they sit on-chain.
    #[must_use]
    pub fn sizes(self) -> SignatureSizes {
        let shrincs = self.k().map_or(STATELESS, stateful_size);
        let (signature, public_key) = match self {
            Self::Secp256k1 => (64, 32),
            Self::P521 => (P521_SIGNATURE, P521_KEY),
            Self::ShrincsK1 | Self::ShrincsK5 | Self::ShrincsStateless => (shrincs, SHRINCS_KEY),
            Self::P521ShrincsK1 | Self::P521ShrincsStateless => {
                (WAYSTONE_P521_SIGNATURE + shrincs, WAYSTONE_HYBRID_KEY)
            }
        };
        SignatureSizes {
            signature,
            public_key,
            post_quantum: Some(!matches!(self, Self::Secp256k1 | Self::P521)),
        }
    }

    /// The stated assumptions that come with this signer's sizes, to pass to
    /// [`migrate`](crate::migrate) alongside [`ProposalSigner::sizes`].
    #[must_use]
    pub fn assumptions(self) -> Vec<String> {
        const HASHSTONE: &str = "Hashstone draft (bitcoin-hashstone/bips PR #4 at commit 621d3bb, 2026-12-22); the draft may change";
        const BIP_363: &str = "SHRINCS sizes are from draft BIP 363 (bitcoin/bips PR #2407 at commit 19e3902, 2026-12-18); the draft may change";
        const WAYSTONE: &str = "from Waystone's proposal text (2026-12-17) only: no BIP draft of it was found, and the encoding of the 131-byte P-521 part isn't specified";
        let mut assumptions = match self {
            Self::Secp256k1 => vec![
                format!(
                    "secp256k1 sizes are BIP 340's 64-byte signature and 32-byte key, kept in leaf version 0xc2 by the {HASHSTONE}"
                ),
                "secp256k1 is not post-quantum: Shor's algorithm breaks it".to_string(),
            ],
            Self::P521 => vec![
                format!(
                    "P-521 sizes, a 132-byte signature and a 66-byte key, are from the {HASHSTONE}. Waystone's own P-521 key is 131 and 67 bytes, the same weight in a wallet spend"
                ),
                "P-521 is not post-quantum: Shor's algorithm breaks it".to_string(),
            ],
            Self::ShrincsK1 | Self::ShrincsK5 | Self::ShrincsStateless => vec![
                BIP_363.to_string(),
                format!(
                    "every SHRINCS public key is pushed plain (48 bytes), as in the {HASHSTONE}"
                ),
            ],
            Self::P521ShrincsK1 | Self::P521ShrincsStateless => vec![
                BIP_363.to_string(),
                format!(
                    "P-521 + SHRINCS is one signature of {WAYSTONE_P521_SIGNATURE} + {} bytes and one key of 1 + {P521_KEY} + {SHRINCS_KEY} bytes (key type, P-521, SHRINCS), {WAYSTONE}",
                    self.sizes().signature - WAYSTONE_P521_SIGNATURE
                ),
            ],
        };
        assumptions.push(
            "no signature carries a hash_type byte, which both current proposals make optional"
                .to_string(),
        );
        if let Some(k) = self.k() {
            assumptions.push(format!(
                "every key makes its k-th signature (k = {k}), and a stateful SHRINCS signature grows 16 bytes per earlier signature; this assumes an unbalanced tree that can make at least {} signatures, because a key's last signature is the same size as the one before it",
                k + 1
            ));
        }
        assumptions
    }
}
