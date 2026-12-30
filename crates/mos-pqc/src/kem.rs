#![forbid(unsafe_code)]

//! FIPS 203 **ML-KEM-1024** + byte-exact `.NET 10 <-> Rust` **`INNVTKE1`** Hybrid KEM Envelope
//! (`ML-KEM-1024` + `HKDF-SHA-512` [raw 1,568 B `kem_ct` salt] + `AES-256-GCM`).

use crate::{PqcError, fill_os_random, slice_to_array};
use aes_gcm::{Aes256Gcm, AeadInOut, Key, KeyInit, Nonce, Tag};
use fips203::ml_kem_1024;
use fips203::traits::{Decaps, Encaps, KeyGen, SerDes};
use hkdf::Hkdf;
use sha2::Sha512;
use subtle::ConstantTimeEq;
use zeroize::{Zeroize, Zeroizing};

/// Canonical 8-byte wire magic matching `BouncyCastlePqcCryptoProvider.cs`.
pub const HYBRID_ENVELOPE_MAGIC: &[u8; 8] = b"INNVTKE1";
/// Canonical HKDF-SHA-512 info prefix (followed directly by caller `associated_data`).
pub const HYBRID_HKDF_INFO_PREFIX: &[u8] = b"INNVT-HYBRID-KEM-AES256GCM-V1\0";

pub const ML_KEM_1024_SEED_LEN: usize = 64;
pub const ML_KEM_1024_EK_LEN: usize = ml_kem_1024::EK_LEN; // 1,568 B
pub const ML_KEM_1024_DK_LEN: usize = ml_kem_1024::DK_LEN; // 3,168 B
pub const ML_KEM_1024_CT_LEN: usize = ml_kem_1024::CT_LEN; // 1,568 B
pub const ML_KEM_1024_SS_LEN: usize = fips203::SSK_LEN; // 32 B
pub const AES_256_GCM_NONCE_LEN: usize = 12;
pub const AES_256_GCM_TAG_LEN: usize = 16;
/// Minimum `INNVTKE1` envelope length (`8 + 1568 + 12 + 16 = 1,604` bytes).
pub const HYBRID_ENVELOPE_MIN_LEN: usize =
    HYBRID_ENVELOPE_MAGIC.len() + ML_KEM_1024_CT_LEN + AES_256_GCM_NONCE_LEN + AES_256_GCM_TAG_LEN;

/// Seed-first **ML-KEM-1024** keypair with automatic zeroization of secret material on drop.
pub struct MlKem1024KeyPair {
    encapsulation_key: Vec<u8>,
    decapsulation_key: Zeroizing<Vec<u8>>,
    seed: Zeroizing<[u8; ML_KEM_1024_SEED_LEN]>,
}

impl MlKem1024KeyPair {
    pub fn encapsulation_key(&self) -> &[u8] {
        &self.encapsulation_key
    }

    pub fn decapsulation_key(&self) -> &[u8] {
        &self.decapsulation_key
    }

    pub fn seed(&self) -> &[u8; ML_KEM_1024_SEED_LEN] {
        &self.seed
    }
}

/// Generates a fresh **ML-KEM-1024** keypair from a 64-byte OS CSPRNG seed (`d || z`).
pub fn ml_kem_1024_generate() -> Result<MlKem1024KeyPair, PqcError> {
    let mut seed = Zeroizing::new([0u8; ML_KEM_1024_SEED_LEN]);
    fill_os_random(&mut *seed)?;
    Ok(ml_kem_1024_from_seed(&seed))
}

/// Deterministically derives an **ML-KEM-1024** keypair from `seed = d[32] || z[32]`, matching
/// `.NET 10` `MLKem.ImportPrivateSeed` and `BouncyCastlePqcCryptoProvider.ImportMlKem1024FromSeed`.
pub fn ml_kem_1024_from_seed(seed: &[u8; ML_KEM_1024_SEED_LEN]) -> MlKem1024KeyPair {
    let mut d = Zeroizing::new([0u8; 32]);
    let mut z = Zeroizing::new([0u8; 32]);
    d.copy_from_slice(&seed[..32]);
    z.copy_from_slice(&seed[32..64]);
    let (ek, dk) = ml_kem_1024::KG::keygen_from_seed(*d, *z);
    MlKem1024KeyPair {
        encapsulation_key: ek.into_bytes().to_vec(),
        decapsulation_key: Zeroizing::new(dk.into_bytes().to_vec()),
        seed: Zeroizing::new(*seed),
    }
}

/// Encapsulates a fresh 32-byte shared secret against a 1,568-byte **ML-KEM-1024** public key.
pub fn ml_kem_1024_encapsulate(
    encapsulation_key: &[u8],
) -> Result<(Vec<u8>, Zeroizing<[u8; ML_KEM_1024_SS_LEN]>), PqcError> {
    let ek_arr: [u8; ML_KEM_1024_EK_LEN] = slice_to_array(encapsulation_key)?;
    let ek = ml_kem_1024::EncapsKey::try_from_bytes(ek_arr)
        .map_err(|e| PqcError::InvalidKey(e.to_string()))?;
    let (ss, ct) = ek
        .try_encaps()
        .map_err(|e| PqcError::RngFailure(e.to_string()))?;
    Ok((ct.into_bytes().to_vec(), Zeroizing::new(ss.into_bytes())))
}

/// Decapsulates a 1,568-byte **ML-KEM-1024** ciphertext using a 3,168-byte decapsulation key.
pub fn ml_kem_1024_decapsulate(
    decapsulation_key: &[u8],
    ciphertext: &[u8],
) -> Result<Zeroizing<[u8; ML_KEM_1024_SS_LEN]>, PqcError> {
    let dk_arr: [u8; ML_KEM_1024_DK_LEN] = slice_to_array(decapsulation_key)?;
    let ct_arr: [u8; ML_KEM_1024_CT_LEN] =
        ciphertext
            .try_into()
            .map_err(|_| PqcError::InvalidCiphertext(format!(
                "expected {ML_KEM_1024_CT_LEN}-byte ML-KEM-1024 ciphertext, got {}",
                ciphertext.len()
            )))?;
    let dk = ml_kem_1024::DecapsKey::try_from_bytes(dk_arr)
        .map_err(|e| PqcError::InvalidKey(e.to_string()))?;
    let ct = ml_kem_1024::CipherText::try_from_bytes(ct_arr)
        .map_err(|e| PqcError::InvalidCiphertext(e.to_string()))?;
    let ss = dk
        .try_decaps(&ct)
        .map_err(|e| PqcError::InvalidCiphertext(e.to_string()))?;
    Ok(Zeroizing::new(ss.into_bytes()))
}

fn derive_innvtke1_aes_key(
    kem_ct: &[u8],
    shared_secret: &[u8; ML_KEM_1024_SS_LEN],
    associated_data: &[u8],
) -> Result<Zeroizing<[u8; 32]>, PqcError> {
    // CRITICAL wire contract: HKDF-SHA-512 salt is the RAW 1,568-byte kem_ct (NOT SHA-512(kem_ct)).
    let hkdf = Hkdf::<Sha512>::new(Some(kem_ct), shared_secret);
    let mut info = Vec::with_capacity(HYBRID_HKDF_INFO_PREFIX.len() + associated_data.len());
    info.extend_from_slice(HYBRID_HKDF_INFO_PREFIX);
    info.extend_from_slice(associated_data);

    let mut aes_key = Zeroizing::new([0u8; 32]);
    hkdf.expand(&info, &mut *aes_key)
        .map_err(|_| PqcError::KeyDerivationFailed)?;
    Ok(aes_key)
}

fn build_hybrid_gcm_aad(associated_data: &[u8]) -> Vec<u8> {
    let mut aad = Vec::with_capacity(HYBRID_ENVELOPE_MAGIC.len() + associated_data.len());
    aad.extend_from_slice(HYBRID_ENVELOPE_MAGIC);
    aad.extend_from_slice(associated_data);
    aad
}

fn seal_with_parts(
    kem_ct: &[u8; ML_KEM_1024_CT_LEN],
    shared_secret: &Zeroizing<[u8; ML_KEM_1024_SS_LEN]>,
    nonce: [u8; AES_256_GCM_NONCE_LEN],
    plaintext: &[u8],
    associated_data: &[u8],
) -> Result<Vec<u8>, PqcError> {
    let aes_key = derive_innvtke1_aes_key(kem_ct, shared_secret, associated_data)?;
    let gcm_aad = build_hybrid_gcm_aad(associated_data);
    let key_arr: Key<Aes256Gcm> = (*aes_key).into();
    let cipher = Aes256Gcm::new(&key_arr);

    let mut ciphertext = plaintext.to_vec();
    let tag: Tag = cipher
        .encrypt_inout_detached(
            &Nonce::from(nonce),
            &gcm_aad,
            ciphertext.as_mut_slice().into(),
        )
        .map_err(|_| {
            ciphertext.zeroize();
            PqcError::EncryptionFailed
        })?;
    let tag_bytes: [u8; AES_256_GCM_TAG_LEN] = tag.into();

    let mut out = Vec::with_capacity(HYBRID_ENVELOPE_MIN_LEN + ciphertext.len());
    out.extend_from_slice(HYBRID_ENVELOPE_MAGIC);
    out.extend_from_slice(kem_ct);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&tag_bytes);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// Seals `plaintext` into a wire-exact **`INNVTKE1`** hybrid envelope:
/// `b"INNVTKE1"[8] || kem_ct[1568] || nonce[12] || tag[16] || ciphertext[N]`.
pub fn seal_innvtke1(
    recipient_encapsulation_key: &[u8],
    plaintext: &[u8],
    associated_data: &[u8],
) -> Result<Vec<u8>, PqcError> {
    let (kem_ct_vec, shared_secret) = ml_kem_1024_encapsulate(recipient_encapsulation_key)?;
    let kem_ct: [u8; ML_KEM_1024_CT_LEN] = slice_to_array(&kem_ct_vec)?;
    let mut nonce = [0u8; AES_256_GCM_NONCE_LEN];
    fill_os_random(&mut nonce)?;
    seal_with_parts(&kem_ct, &shared_secret, nonce, plaintext, associated_data)
}

/// Deterministic `INNVTKE1` seal helper for cross-language `.NET 10 <-> Rust` KAT verification.
pub fn seal_innvtke1_deterministic(
    recipient_encapsulation_key: &[u8],
    plaintext: &[u8],
    associated_data: &[u8],
    encaps_seed: &[u8; 32],
    nonce: [u8; AES_256_GCM_NONCE_LEN],
) -> Result<Vec<u8>, PqcError> {
    let ek_arr: [u8; ML_KEM_1024_EK_LEN] = slice_to_array(recipient_encapsulation_key)?;
    let ek = ml_kem_1024::EncapsKey::try_from_bytes(ek_arr)
        .map_err(|e| PqcError::InvalidKey(e.to_string()))?;
    let (ss, ct) = ek.encaps_from_seed(encaps_seed);
    let shared_secret = Zeroizing::new(ss.into_bytes());
    let kem_ct = ct.into_bytes();
    seal_with_parts(&kem_ct, &shared_secret, nonce, plaintext, associated_data)
}

/// Opens and authenticates a wire-exact **`INNVTKE1`** hybrid envelope, zeroizing secret buffers
/// and any failed decryption buffer before returning.
pub fn open_innvtke1(
    recipient_decapsulation_key: &[u8],
    envelope: &[u8],
    associated_data: &[u8],
) -> Result<Vec<u8>, PqcError> {
    if envelope.len() < HYBRID_ENVELOPE_MIN_LEN {
        return Err(PqcError::InvalidEnvelope(format!(
            "envelope length {} < minimum {HYBRID_ENVELOPE_MIN_LEN}",
            envelope.len()
        )));
    }
    if !bool::from(envelope[..8].ct_eq(HYBRID_ENVELOPE_MAGIC.as_slice())) {
        return Err(PqcError::InvalidEnvelope(
            "envelope header magic mismatch (expected INNVTKE1)".into(),
        ));
    }

    let kem_end = 8 + ML_KEM_1024_CT_LEN;
    let nonce_end = kem_end + AES_256_GCM_NONCE_LEN;
    let tag_end = nonce_end + AES_256_GCM_TAG_LEN;

    let kem_ct = &envelope[8..kem_end];
    let nonce_bytes: [u8; AES_256_GCM_NONCE_LEN] = slice_to_array(&envelope[kem_end..nonce_end])?;
    let tag_bytes: [u8; AES_256_GCM_TAG_LEN] = slice_to_array(&envelope[nonce_end..tag_end])?;
    let ciphertext = &envelope[tag_end..];

    let shared_secret = ml_kem_1024_decapsulate(recipient_decapsulation_key, kem_ct)?;
    let aes_key = derive_innvtke1_aes_key(kem_ct, &shared_secret, associated_data)?;
    let gcm_aad = build_hybrid_gcm_aad(associated_data);

    let key_arr: Key<Aes256Gcm> = (*aes_key).into();
    let cipher = Aes256Gcm::new(&key_arr);

    let mut plaintext = ciphertext.to_vec();
    if cipher
        .decrypt_inout_detached(
            &Nonce::from(nonce_bytes),
            &gcm_aad,
            plaintext.as_mut_slice().into(),
            &Tag::from(tag_bytes),
        )
        .is_err()
    {
        plaintext.zeroize();
        return Err(PqcError::DecryptionFailed);
    }

    Ok(plaintext)
}
