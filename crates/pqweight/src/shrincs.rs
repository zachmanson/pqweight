//! SHRINCS **Signers**: a SHRINCS signature at a stated signature count k
//! (stateful) or stateless. A stateful signature grows with k, so a SHRINCS
//! Signer is never a [`ParameterSet`](crate::ParameterSet).
//!
//! Source: the draft BIP `SHRINCS/shrincs-bip` at commit
//! ab78e53e09736576adc53a76a0e6aa0efbc8b6b7 (2026-11-30); the draft moves, so
//! recheck against a newer commit before citing.

use crate::migration::SignatureSizes;

/// A SHRINCS signer with cited sizes: the ones the weight table has a row for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shrincs {
    /// Stateful, the key's first signature (k = 1): 548 bytes.
    StatefulK1,
    /// Stateful, the key's fifth signature (k = 5): 612 bytes.
    StatefulK5,
    /// Stateless: 5,777 bytes.
    Stateless,
}

/// `SHRINCS.md`: a stateful signature is leaf height 1 + randomizer 16 + leaf
/// index 1 (k ≤ 8) + FXMSS `2 + 512 + 16k`, so 532 + 16k.
const fn stateful_size(k: u64) -> u64 {
    1 + 16 + 1 + 2 + 512 + 16 * k
}
/// `SHRINCS.md`, `SHRINCS_SL_SIGNATURE_SIZE`.
const STATELESS: u64 = 5_777;
/// The 48-byte public key with its 1-byte algorithm flag prefix,
/// `flag || pubkey`, as leaf version 0xC2 reads it
/// (`leaf-version-0xC2.mediawiki`).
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

    /// This signer's cited **Signature sizes**, the public key as pushed
    /// (`flag || pubkey`).
    #[must_use]
    pub fn sizes(self) -> SignatureSizes {
        let signature = self.k().map_or(STATELESS, stateful_size);
        SignatureSizes {
            signature,
            public_key: KEY_PUSH,
        }
    }

    /// The stated assumptions that come with this signer's sizes, to pass to
    /// [`migrate`](crate::migrate) alongside [`Shrincs::sizes`]: where the
    /// sizes come from, how the key is pushed, and for a stateful signer
    /// which signature it is.
    #[must_use]
    pub fn assumptions(self) -> Vec<String> {
        let mut assumptions = vec![
            "SHRINCS sizes are from the draft BIP SHRINCS/shrincs-bip at commit ab78e53 (2026-11-30); the draft may change".to_string(),
            "SHRINCS public keys are pushed as flag || pubkey (49 bytes), as leaf version 0xC2 reads them, in every template".to_string(),
        ];
        if let Some(k) = self.k() {
            assumptions.push(format!(
                "every key makes its k-th signature (k = {k}), and a stateful SHRINCS signature grows 16 bytes per earlier signature"
            ));
        }
        assumptions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_the_draft_bips_548_612_and_5777_with_a_49_byte_key_push() {
        let sizes = [Shrincs::StatefulK1, Shrincs::StatefulK5, Shrincs::Stateless]
            .map(|signer| (signer.sizes().signature, signer.sizes().public_key));

        assert_eq!(sizes, [(548, 49), (612, 49), (5_777, 49)]);
    }
}
