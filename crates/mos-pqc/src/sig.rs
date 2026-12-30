#![forbid(unsafe_code)]

//! FIPS 204 **ML-DSA-87** + canonical domain-separated **Composite `Ed25519 + ML-DSA-87`**
//! (`"INNVT-COMP-SIG-V1\0" || context || "\0" || SHA-512(msg)`) matching `.NET 10`
//! `BouncyCastlePqcCryptoProvider.cs` byte-for-byte.
//!
//! Security invariants:
//! - `ed25519-dalek 3.0.0` (`curve25519-dalek 5.1.1`) resolves `RUSTSEC-2026-0620`.
//! - Composite verification ALWAYS calls `VerifyingKey::verify_strict()` and evaluates both
//!   classical and post-quantum checks unconditionally (`ed_ok & ml_ok`, never `&&`).

use crate::{MAX_CONTEXT_LEN, PqcError, fill_os_random, slice_to_array};
use ed25519_dalek::{Signature as Ed25519Signature, Signer as Ed25519Signer, SigningKey, VerifyingKey};
use fips204::ml_dsa_87;
use fips204::traits::{
    KeyGen as MlDsaKeyGen, SerDes as MlDsaSerDes, Signer as MlDsaSigner, Verifier as MlDsaVerifier,
};
use sha2::{Digest, Sha512};
use zeroize::Zeroizing;

/// Canonical composite domain prefix matching `.NET 10` `BouncyCastlePqcCryptoProvider.cs`.
pub const COMPOSITE_SIG_DOMAIN_PREFIX: &[u8] = b"INNVT-COMP-SIG-V1\0";

pub const ML_DSA_87_SEED_LEN: usize = 32;
pub const ML_DSA_87_PK_LEN: usize = ml_dsa_87::PK_LEN; // 2,592 B
pub const ML_DSA_87_SK_LEN: usize = ml_dsa_87::SK_LEN; // 4,896 B
pub const ML_DSA_87_SIG_LEN: usize = ml_dsa_87::SIG_LEN; // 4,627 B

pub const ED25519_PK_LEN: usize = 32;
pub const ED25519_SK_LEN: usize = 32;
pub const ED25519_SIG_LEN: usize = 64;

pub const COMPOSITE_SEED_LEN: usize = ED25519_SK_LEN + ML_DSA_87_SEED_LEN; // 64 B
pub const COMPOSITE_PK_LEN: usize = ED25519_PK_LEN + ML_DSA_87_PK_LEN; // 2,624 B
pub const COMPOSITE_SIG_LEN: usize = ED25519_SIG_LEN + ML_DSA_87_SIG_LEN; // 4,691 B

/// Seed-first **ML-DSA-87** keypair with automatic zeroization of secret material on drop.
pub struct MlDsa87KeyPair {
    public_key: Vec<u8>,
    private_key: Zeroizing<Vec<u8>>,
    seed: Zeroizing<[u8; ML_DSA_87_SEED_LEN]>,
}

impl MlDsa87KeyPair {
    pub fn public_key(&self) -> &[u8] {
        &self.public_key
    }

    pub fn private_key(&self) -> &[u8] {
        &self.private_key
    }

    pub fn seed(&self) -> &[u8; ML_DSA_87_SEED_LEN] {
        &self.seed
    }
}

/// Seed-first **Composite `Ed25519 + ML-DSA-87`** keypair (`pk[2624]`, `seed[64]`).
pub struct CompositeKeyPair {
    public_key: Vec<u8>,
    seed: Zeroizing<[u8; COMPOSITE_SEED_LEN]>,
}

impl CompositeKeyPair {
    pub fn public_key(&self) -> &[u8] {
        &self.public_key
    }

    pub fn seed(&self) -> &[u8; COMPOSITE_SEED_LEN] {
        &self.seed
    }
}

fn validate_context(context: &[u8]) -> Result<(), PqcError> {
    if context.len() > MAX_CONTEXT_LEN {
        return Err(PqcError::InvalidContextLength(context.len()));
    }
    Ok(())
}

/// Generates a fresh **ML-DSA-87** keypair from a 32-byte OS CSPRNG seed (`xi`).
pub fn ml_dsa_87_generate() -> Result<MlDsa87KeyPair, PqcError> {
    let mut seed = Zeroizing::new([0u8; ML_DSA_87_SEED_LEN]);
    fill_os_random(&mut *seed)?;
    Ok(ml_dsa_87_from_seed(&seed))
}

/// Deterministically derives an **ML-DSA-87** keypair from `xi[32]`, matching `.NET 10`
/// `MLDsa.ImportMLDsaPrivateSeed` and `BouncyCastlePqcCryptoProvider.ImportMlDsa87FromSeed`.
pub fn ml_dsa_87_from_seed(seed: &[u8; ML_DSA_87_SEED_LEN]) -> MlDsa87KeyPair {
    let (pk, sk) = ml_dsa_87::KG::keygen_from_seed(seed);
    MlDsa87KeyPair {
        public_key: pk.into_bytes().to_vec(),
        private_key: Zeroizing::new(sk.into_bytes().to_vec()),
        seed: Zeroizing::new(*seed),
    }
}

/// Signs `message` with a 4,896-byte **ML-DSA-87** private key bound to `context` (`<= 255 B`).
pub fn ml_dsa_87_sign(
    private_key: &[u8],
    message: &[u8],
    context: &[u8],
) -> Result<Vec<u8>, PqcError> {
    validate_context(context)?;
    let sk_arr: [u8; ML_DSA_87_SK_LEN] = slice_to_array(private_key)?;
    let sk = ml_dsa_87::PrivateKey::try_from_bytes(sk_arr)
        .map_err(|e| PqcError::InvalidKey(e.to_string()))?;
    let sig = sk
        .try_sign(message, context)
        .map_err(|e| PqcError::SigningFailed(e.to_string()))?;
    Ok(sig.to_vec())
}

/// Verifies a 4,627-byte **ML-DSA-87** signature against `public_key` (`2,592 B`) and `context`.
pub fn ml_dsa_87_verify(
    public_key: &[u8],
    message: &[u8],
    signature: &[u8],
    context: &[u8],
) -> Result<bool, PqcError> {
    validate_context(context)?;
    let pk_arr: [u8; ML_DSA_87_PK_LEN] = slice_to_array(public_key)?;
    let pk = ml_dsa_87::PublicKey::try_from_bytes(pk_arr)
        .map_err(|e| PqcError::InvalidKey(e.to_string()))?;
    let Ok(sig_arr): Result<[u8; ML_DSA_87_SIG_LEN], _> = signature.try_into() else {
        return Ok(false);
    };
    Ok(pk.verify(message, &sig_arr, context))
}

/// Constructs the canonical domain-separated composite transcript:
/// `M' = b"INNVT-COMP-SIG-V1\0" || context || [0x00] || SHA-512(message)[64]`.
pub fn build_composite_transcript(message: &[u8], context: &[u8]) -> Result<Vec<u8>, PqcError> {
    validate_context(context)?;
    let digest = Sha512::digest(message);
    let mut m_prime = Vec::with_capacity(COMPOSITE_SIG_DOMAIN_PREFIX.len() + context.len() + 1 + 64);
    m_prime.extend_from_slice(COMPOSITE_SIG_DOMAIN_PREFIX);
    m_prime.extend_from_slice(context);
    m_prime.push(0x00);
    m_prime.extend_from_slice(&digest);
    Ok(m_prime)
}

/// Generates a fresh **Composite `Ed25519 + ML-DSA-87`** keypair from a 64-byte OS CSPRNG seed.
pub fn composite_generate() -> Result<CompositeKeyPair, PqcError> {
    let mut seed = Zeroizing::new([0u8; COMPOSITE_SEED_LEN]);
    fill_os_random(&mut *seed)?;
    Ok(composite_from_seed(&seed))
}

/// Deterministically derives a **Composite `Ed25519 + ML-DSA-87`** keypair from
/// `seed = ed25519_sk[32] || ml_dsa_87_seed[32]`.
pub fn composite_from_seed(seed: &[u8; COMPOSITE_SEED_LEN]) -> CompositeKeyPair {
    let mut ed_sk_bytes = Zeroizing::new([0u8; ED25519_SK_LEN]);
    let mut ml_seed = Zeroizing::new([0u8; ML_DSA_87_SEED_LEN]);
    ed_sk_bytes.copy_from_slice(&seed[..ED25519_SK_LEN]);
    ml_seed.copy_from_slice(&seed[ED25519_SK_LEN..COMPOSITE_SEED_LEN]);

    let ed_sk = SigningKey::from_bytes(&ed_sk_bytes);
    let ed_pk = ed_sk.verifying_key().to_bytes();
    let (ml_pk, _ml_sk) = ml_dsa_87::KG::keygen_from_seed(&ml_seed);

    let mut public_key = Vec::with_capacity(COMPOSITE_PK_LEN);
    public_key.extend_from_slice(&ed_pk);
    public_key.extend_from_slice(&ml_pk.into_bytes());

    CompositeKeyPair {
        public_key,
        seed: Zeroizing::new(*seed),
    }
}

/// Signs `message` under `context` with **Composite `Ed25519 + ML-DSA-87`**, returning the
/// canonical 4,691-byte signature `ed25519_sig[64] || ml_dsa_87_sig[4627]`.
pub fn composite_sign(
    seed: &[u8; COMPOSITE_SEED_LEN],
    message: &[u8],
    context: &[u8],
) -> Result<Vec<u8>, PqcError> {
    let m_prime = build_composite_transcript(message, context)?;

    let mut ed_sk_bytes = Zeroizing::new([0u8; ED25519_SK_LEN]);
    let mut ml_seed = Zeroizing::new([0u8; ML_DSA_87_SEED_LEN]);
    ed_sk_bytes.copy_from_slice(&seed[..ED25519_SK_LEN]);
    ml_seed.copy_from_slice(&seed[ED25519_SK_LEN..COMPOSITE_SEED_LEN]);

    let ed_sk = SigningKey::from_bytes(&ed_sk_bytes);
    let ed_sig = ed_sk.sign(&m_prime).to_bytes();

    let (_ml_pk, ml_sk) = ml_dsa_87::KG::keygen_from_seed(&ml_seed);
    let ml_sig = ml_sk
        .try_sign(&m_prime, context)
        .map_err(|e| PqcError::SigningFailed(e.to_string()))?;

    let mut out = Vec::with_capacity(COMPOSITE_SIG_LEN);
    out.extend_from_slice(&ed_sig);
    out.extend_from_slice(&ml_sig);
    Ok(out)
}

/// Verifies a 4,691-byte **Composite `Ed25519 + ML-DSA-87`** signature unconditionally:
/// ALWAYS uses `VerifyingKey::verify_strict()` and bitwise `&` (never short-circuiting `&&`).
pub fn composite_verify(
    public_key: &[u8],
    message: &[u8],
    signature: &[u8],
    context: &[u8],
) -> Result<bool, PqcError> {
    let m_prime = build_composite_transcript(message, context)?;
    if public_key.len() != COMPOSITE_PK_LEN {
        return Err(PqcError::InvalidKeyLength {
            expected: COMPOSITE_PK_LEN,
            actual: public_key.len(),
        });
    }
    if signature.len() != COMPOSITE_SIG_LEN {
        return Ok(false);
    }

    let ed_pk_arr: [u8; ED25519_PK_LEN] = slice_to_array(&public_key[..ED25519_PK_LEN])?;
    let ml_pk_arr: [u8; ML_DSA_87_PK_LEN] =
        slice_to_array(&public_key[ED25519_PK_LEN..COMPOSITE_PK_LEN])?;

    let ed_vk = VerifyingKey::from_bytes(&ed_pk_arr)
        .map_err(|e| PqcError::InvalidKey(format!("invalid Ed25519 public key: {e}")))?;
    let ml_vk = ml_dsa_87::PublicKey::try_from_bytes(ml_pk_arr)
        .map_err(|e| PqcError::InvalidKey(format!("invalid ML-DSA-87 public key: {e}")))?;

    let ed_sig_arr: [u8; ED25519_SIG_LEN] = slice_to_array(&signature[..ED25519_SIG_LEN])?;
    let ml_sig_arr: [u8; ML_DSA_87_SIG_LEN] =
        slice_to_array(&signature[ED25519_SIG_LEN..COMPOSITE_SIG_LEN])?;
    let ed_sig = Ed25519Signature::from_bytes(&ed_sig_arr);

    // Unconditional evaluation (bitwise & — never && short-circuit, ALWAYS verify_strict)
    let ed_ok = ed_vk.verify_strict(&m_prime, &ed_sig).is_ok();
    let ml_ok = ml_vk.verify(&m_prime, &ml_sig_arr, context);
    Ok(ed_ok & ml_ok)
}
