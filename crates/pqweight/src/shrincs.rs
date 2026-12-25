//! SHRINCS **Signers**: a SHRINCS signature at a stated signature count k
//! (stateful) or stateless. A stateful signature grows with k, so a SHRINCS
//! Signer is never a [`ParameterSet`](crate::ParameterSet).
//!
//! Sources, both drafts that move, so recheck against a newer commit before
//! citing:
//!
//! - Key and signature sizes: `SHRINCS.md` in `SHRINCS/shrincs-bip` at commit
//!   aba7b302fbd97059a52f06c3feb2acde9d3f56e0 (2026-12-13).
//! - The flag byte before the key and the `hash_type` byte after the
//!   signature: `leaf-version-0xc2.mediawiki` in `pqc-workgroup/CHECKSIGMUX`
//!   at commit ae38afd094107eb123dd9c947f541d47a7c3be413029e9520d0975c62ff2df18
//!   (2026-12-14). They belong to that leaf format, not to SHRINCS, and no
//!   document assigns SHRINCS a flag value yet.

use crate::migration::SignatureSizes;

/// A SHRINCS signer with cited sizes: the ones the weight table has a row for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shrincs {
    /// Stateful, the key's first signature (k = 1): 548 bytes, 549 with
    /// `hash_type`.
    StatefulK1,
    /// Stateful, the key's fifth signature (k = 5): 612 bytes, 613 with
    /// `hash_type`.
    StatefulK5,
    /// Stateless: 5,777 bytes, 5,778 with `hash_type`.
    Stateless,
}

/// `SHRINCS.md`: a stateful signature is leaf height 1 + randomizer 16 + leaf
/// index 1 (k ≤ 8) + FXMSS `2 + 512 + 16k`, so 532 + 16k. This needs an
/// unbalanced tree that can make at least k + 1 signatures: the last one it makes
/// sits at the same depth as the one before it, so it is 16 bytes shorter.
const fn stateful_size(k: u64) -> u64 {
    1 + 16 + 1 + 2 + 512 + 16 * k
}
/// `SHRINCS.md`, `SHRINCS_SL_SIGNATURE_SIZE`.
const STATELESS: u64 = 5_777;
/// Size of the sighash byte leaf version 0xC2 requires at the end of every non-empty
/// signature, `signature_data || hash_type`.
const HASH_TYPE_SIZE: u64 = 1;
/// The 48-byte public key with the 1-byte algorithm flag leaf version 0xC2
/// reads before it, `flag || pubkey_data`.
const KEY_PUSH: u64 = 1 + 48;

impl Shrincs {
    /// Which signature of its key this is, for a stateful signer; `None` for
    /// stateless.
    fn k(self) -> Option<u64> {
        match self {
            Self::StatefulK1 => Some(1),
            Self::StatefulK5 => Some(5),
            Self::Stateless => None,
        }
    }

    /// This signer's cited **Signature sizes**, both as they sit on-chain: the
    /// signature with its `hash_type` byte, the public key with its flag byte.
    #[must_use]
    pub fn sizes(self) -> SignatureSizes {
        let signature = self.k().map_or(STATELESS, stateful_size);
        SignatureSizes {
            signature: signature + HASH_TYPE_SIZE,
            public_key: KEY_PUSH,
        }
    }

    /// The stated assumptions that come with this signer's sizes, to pass to
    /// [`migrate`](crate::migrate) alongside [`Shrincs::sizes`]: where the
    /// sizes come from, the bytes the leaf format adds, and for a stateful
    /// signer which signature it is and what tree its key needs.
    #[must_use]
    pub fn assumptions(self) -> Vec<String> {
        let mut assumptions = vec![
            "SHRINCS sizes are from the draft BIP SHRINCS/shrincs-bip at commit aba7b30 (2026-12-13); the draft may change".to_string(),
            "every SHRINCS public key is pushed as flag || pubkey (49 bytes) and every SHRINCS signature carries 1 hash_type byte at its end, in every template; both bytes come from the leaf version 0xC2 draft pqc-workgroup/CHECKSIGMUX at commit ae38afd (2026-12-14), not from SHRINCS, and no document assigns SHRINCS a flag value yet".to_string(),
        ];
        if let Some(k) = self.k() {
            assumptions.push(format!(
                "every key makes its k-th signature (k = {k}), and a stateful SHRINCS signature grows 16 bytes per earlier signature; this assumes an unbalanced tree that can make at least {} signatures, because a key's last signature is the same size as the one before it",
                k + 1
            ));
        }
        assumptions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_the_draft_bips_548_612_and_5777_plus_hash_type_with_a_49_byte_key_push() {
        let sizes = [Shrincs::StatefulK1, Shrincs::StatefulK5, Shrincs::Stateless]
            .map(|signer| (signer.sizes().signature, signer.sizes().public_key));

        assert_eq!(sizes, [(549, 49), (613, 49), (5_778, 49)]);
    }
}
