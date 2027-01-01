//! Size check: a real signature from each signer, verified and then measured,
//! against the sizes pqweight cites from the specs.
//!
//! Not covered: P-521 and P-521 + SHRINCS, whose sizes rest on the proposals'
//! texts alone.
//!
//! It covers sizes only. It says nothing about whether the Migration templates
//! that use those sizes are right.
//!
//! The two slowest signers are ignored by default. To run them:
//! `cargo test -p pqweight --test signature_sizes -- --ignored`

use std::convert::Infallible;

use bitcoin::secp256k1::{Keypair, Message, Secp256k1};
use fn_dsa::{
    DOMAIN_NONE, FN_DSA_LOGN_512, HASH_ID_RAW, KeyPairGenerator, KeyPairGenerator512, SigningKey,
    SigningKey512, VerifyingKey, VerifyingKey512,
};
use ml_dsa::{MlDsa44, MlDsa65, MlDsa87, MlDsaParams};
use pqweight::{ParameterSet, ProposalSigner, SignatureSizes};
use shrincs::TreeStructure;
use slh_dsa::signature::{Keypair as _, Signer, Verifier, rand_core};
use slh_dsa::{Sha2_128f, Sha2_128s};

const MESSAGE: &[u8] = b"pqweight size check";

/// How many bytes a signature and a public key take, in that order.
type SizePair = (u64, u64);

/// The sizes of a signature and public key that go on-chain as their library
/// serializes them.
fn measured(signature: &[u8], public_key: &[u8]) -> SizePair {
    (signature.len() as u64, public_key.len() as u64)
}

/// The sizes pqweight cites.
fn cited(sizes: SignatureSizes) -> SizePair {
    (sizes.signature, sizes.public_key)
}

#[test]
fn a_real_bip340_signature_and_key_have_the_cited_secp256k1_sizes() {
    let secp = Secp256k1::new();
    let key = Keypair::from_seckey_slice(&secp, &[7; 32]).unwrap();
    let (public_key, _) = key.x_only_public_key();
    let message = Message::from_digest([7; 32]);
    let signature = secp.sign_schnorr_no_aux_rand(&message, &key);
    secp.verify_schnorr(&signature, &message, &public_key)
        .unwrap();
    assert_eq!(
        measured(&signature.serialize(), &public_key.serialize()),
        cited(ProposalSigner::Secp256k1.sizes())
    );
}

/// `SplitMix64` from a fixed seed, so a failure reproduces. It is not secure, and
/// claims to be only because the libraries ask for a cryptographic generator.
struct FixedRng(u64);

impl FixedRng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn next_half(&mut self) -> u32 {
        (self.next() >> 32) as u32
    }

    fn fill(&mut self, dst: &mut [u8]) {
        for chunk in dst.chunks_mut(8) {
            chunk.copy_from_slice(&self.next().to_le_bytes()[..chunk.len()]);
        }
    }
}

/// `rand_core` 0.10, for `slh-dsa`.
impl rand_core::TryRng for FixedRng {
    type Error = Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Infallible> {
        Ok(self.next_half())
    }

    fn try_next_u64(&mut self) -> Result<u64, Infallible> {
        Ok(self.next())
    }

    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Infallible> {
        self.fill(dst);
        Ok(())
    }
}

impl rand_core::TryCryptoRng for FixedRng {}

/// `rand_core` 0.6, for `fn-dsa`.
impl fn_dsa::RngCore for FixedRng {
    fn next_u32(&mut self) -> u32 {
        self.next_half()
    }

    fn next_u64(&mut self) -> u64 {
        self.next()
    }

    fn fill_bytes(&mut self, dst: &mut [u8]) {
        self.fill(dst);
    }

    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), fn_dsa::RngError> {
        self.fill(dst);
        Ok(())
    }
}

impl fn_dsa::CryptoRng for FixedRng {}

fn ml_dsa_sizes<P: MlDsaParams>() -> SizePair {
    let key = ml_dsa::SigningKey::<P>::from_seed(&[7; 32].into());
    let public_key = key.verifying_key();
    let signature: ml_dsa::Signature<P> = key.sign(MESSAGE);
    public_key.verify(MESSAGE, &signature).unwrap();
    measured(&signature.encode(), &public_key.encode())
}

#[test]
fn a_real_ml_dsa_44_signature_and_key_have_the_cited_sizes() {
    assert_eq!(
        ml_dsa_sizes::<MlDsa44>(),
        cited(ParameterSet::MlDsa44.sizes())
    );
}

#[test]
fn a_real_ml_dsa_65_signature_and_key_have_the_cited_sizes() {
    assert_eq!(
        ml_dsa_sizes::<MlDsa65>(),
        cited(ParameterSet::MlDsa65.sizes())
    );
}

#[test]
fn a_real_ml_dsa_87_signature_and_key_have_the_cited_sizes() {
    assert_eq!(
        ml_dsa_sizes::<MlDsa87>(),
        cited(ParameterSet::MlDsa87.sizes())
    );
}

/// SHA2 only: the SHAKE parameter sets have the same sizes.
fn slh_dsa_sizes<P: slh_dsa::ParameterSet>() -> SizePair {
    let key = slh_dsa::SigningKey::<P>::new(&mut FixedRng(7));
    let public_key = key.verifying_key();
    let signature: slh_dsa::Signature<P> = key.sign(MESSAGE);
    public_key.verify(MESSAGE, &signature).unwrap();
    measured(&signature.to_bytes(), &public_key.to_bytes())
}

#[test]
#[ignore = "slow in a debug build; CI runs it in its own step"]
fn a_real_slh_dsa_128s_signature_and_key_have_the_cited_sizes() {
    assert_eq!(
        slh_dsa_sizes::<Sha2_128s>(),
        cited(ParameterSet::SlhDsa128s.sizes())
    );
}

#[test]
fn a_real_slh_dsa_128f_signature_and_key_have_the_cited_sizes() {
    assert_eq!(
        slh_dsa_sizes::<Sha2_128f>(),
        cited(ParameterSet::SlhDsa128f.sizes())
    );
}

/// `fn-dsa` pads every signature to 666 bytes and retries when one does not
/// fit. So this shows that a real signer makes valid signatures at the padded
/// size, not that Falcon signatures are naturally that long.
#[test]
fn a_real_falcon_512_signature_and_key_have_the_cited_padded_sizes() {
    let mut rng = FixedRng(7);
    let mut secret_key = [0; fn_dsa::sign_key_size(FN_DSA_LOGN_512)];
    let mut public_key = [0; fn_dsa::vrfy_key_size(FN_DSA_LOGN_512)];
    KeyPairGenerator512::default().keygen(
        FN_DSA_LOGN_512,
        &mut rng,
        &mut secret_key,
        &mut public_key,
    );

    let mut signature = [0; fn_dsa::signature_size(FN_DSA_LOGN_512)];
    SigningKey512::decode(&secret_key).unwrap().sign(
        &mut rng,
        &DOMAIN_NONE,
        &HASH_ID_RAW,
        MESSAGE,
        &mut signature,
    );

    let verifier = VerifyingKey512::decode(&public_key).unwrap();
    assert!(verifier.verify(&signature, &DOMAIN_NONE, &HASH_ID_RAW, MESSAGE));
    assert_eq!(
        measured(&signature, &public_key),
        cited(ParameterSet::Falcon512.sizes())
    );
}

/// The sizes of a SHRINCS signature after `earlier_signatures` others from the
/// same key, or of a stateless one for `None`.
fn shrincs_sizes(earlier_signatures: Option<u64>) -> SizePair {
    // Depth 5 makes 6 signatures. At depth 4 the fifth would be the key's last
    // one, which is 16 bytes shorter than 532 + 16k.
    let structure = TreeStructure::Unbalanced { depth: 5 };
    let keys = shrincs::keygen(&[7; shrincs::SEED_SIZE], structure).unwrap();
    let signature = shrincs::sign(MESSAGE, b"", &keys.secret, earlier_signatures, None).unwrap();
    assert!(shrincs::verify(
        MESSAGE,
        signature.as_bytes(),
        b"",
        &keys.public
    ));

    measured(signature.as_bytes(), &keys.public)
}

#[test]
fn a_real_first_shrincs_signature_and_key_have_the_cited_sizes() {
    assert_eq!(
        shrincs_sizes(Some(0)),
        cited(ProposalSigner::ShrincsK1.sizes())
    );
}

#[test]
fn a_real_fifth_shrincs_signature_and_key_have_the_cited_sizes() {
    assert_eq!(
        shrincs_sizes(Some(4)),
        cited(ProposalSigner::ShrincsK5.sizes())
    );
}

#[test]
#[ignore = "slow in a debug build; CI runs it in its own step"]
fn a_real_stateless_shrincs_signature_and_key_have_the_cited_sizes() {
    assert_eq!(
        shrincs_sizes(None),
        cited(ProposalSigner::ShrincsStateless.sizes())
    );
}
