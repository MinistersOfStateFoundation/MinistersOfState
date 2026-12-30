#![forbid(unsafe_code)]

//! High-level **Ministers of State** CNSA 2.0 manifest signing (`"mos-mod-v1"`, `"mos-save-v1"`)
//! and `INNVTKE1` encrypted savegame backup export/import helpers.

use crate::{
    COMPOSITE_SEED_LEN, CONTEXT_MOS_MOD_V1, CONTEXT_MOS_SAVE_V1, PqcError, composite_from_seed,
    composite_sign, composite_verify, open_innvtke1, seal_innvtke1,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha512};
use subtle::ConstantTimeEq;

/// Canonical algorithm identifier stored in JSON signed manifest envelopes.
pub const COMPOSITE_ALGORITHM_ID: &str = "Composite-Ed25519-ML-DSA-87";

/// Portable JSON envelope authenticating scenario-mod packs (`"mos-mod-v1"`) and savegames
/// (`"mos-save-v1"`) with SHA-512 + Composite `Ed25519 + ML-DSA-87`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedManifestEnvelope {
    pub algorithm: String,
    pub context: String,
    pub payload_sha512_hex: String,
    pub public_key_hex: String,
    pub signature_hex: String,
}

/// Computes the CNSA 2.0 `SHA-512` digest of `bytes`.
pub fn sha512_digest(bytes: &[u8]) -> [u8; 64] {
    Sha512::digest(bytes).into()
}

/// Encodes `bytes` as lowercase hexadecimal without external crates.
pub fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// Decodes an even-length hexadecimal string fail-closed.
pub fn decode_hex(hex: &str) -> Result<Vec<u8>, PqcError> {
    let raw = hex.as_bytes();
    if !raw.len().is_multiple_of(2) {
        return Err(PqcError::Serialization("hex string has odd length".into()));
    }
    let nibble = |c: u8| -> Result<u8, PqcError> {
        match c {
            b'0'..=b'9' => Ok(c - b'0'),
            b'a'..=b'f' => Ok(c - b'a' + 10),
            b'A'..=b'F' => Ok(c - b'A' + 10),
            _ => Err(PqcError::Serialization("invalid hex character".into())),
        }
    };
    let mut out = Vec::with_capacity(raw.len() / 2);
    let (pairs, _) = raw.as_chunks::<2>();
    for &[hi, lo] in pairs {
        out.push((nibble(hi)? << 4) | nibble(lo)?);
    }
    Ok(out)
}

fn sign_manifest_for_context(
    seed: &[u8; COMPOSITE_SEED_LEN],
    payload: &[u8],
    context: &[u8],
) -> Result<SignedManifestEnvelope, PqcError> {
    let kp = composite_from_seed(seed);
    let sig = composite_sign(seed, payload, context)?;
    let digest = sha512_digest(payload);
    let ctx_str = std::str::from_utf8(context)
        .map_err(|e| PqcError::Serialization(e.to_string()))?
        .to_string();
    Ok(SignedManifestEnvelope {
        algorithm: COMPOSITE_ALGORITHM_ID.to_string(),
        context: ctx_str,
        payload_sha512_hex: encode_hex(&digest),
        public_key_hex: encode_hex(kp.public_key()),
        signature_hex: encode_hex(&sig),
    })
}

fn verify_manifest_for_context(
    envelope: &SignedManifestEnvelope,
    payload: &[u8],
    expected_context: &[u8],
) -> Result<bool, PqcError> {
    if envelope.algorithm != COMPOSITE_ALGORITHM_ID
        || envelope.context.as_bytes() != expected_context
    {
        return Ok(false);
    }
    let expected_digest = decode_hex(&envelope.payload_sha512_hex)?;
    let actual_digest = sha512_digest(payload);
    let digest_ok = expected_digest.len() == actual_digest.len()
        && bool::from(expected_digest.as_slice().ct_eq(actual_digest.as_slice()));

    let pk = decode_hex(&envelope.public_key_hex)?;
    let sig = decode_hex(&envelope.signature_hex)?;
    let sig_ok = composite_verify(&pk, payload, &sig, expected_context)?;
    Ok(digest_ok & sig_ok)
}

/// Authenticates a scenario-mod JSON pack (`Innvt.MosScenarioMod.v1`) under `"mos-mod-v1"`.
pub fn sign_scenario_mod_manifest(
    seed: &[u8; COMPOSITE_SEED_LEN],
    mod_json_bytes: &[u8],
) -> Result<SignedManifestEnvelope, PqcError> {
    sign_manifest_for_context(seed, mod_json_bytes, CONTEXT_MOS_MOD_V1)
}

/// Verifies a scenario-mod manifest strictly under `"mos-mod-v1"`.
pub fn verify_scenario_mod_manifest(
    envelope: &SignedManifestEnvelope,
    mod_json_bytes: &[u8],
) -> Result<bool, PqcError> {
    verify_manifest_for_context(envelope, mod_json_bytes, CONTEXT_MOS_MOD_V1)
}

/// Authenticates a serialized `SaveArchive` payload under `"mos-save-v1"`.
pub fn sign_savegame_manifest(
    seed: &[u8; COMPOSITE_SEED_LEN],
    save_bytes: &[u8],
) -> Result<SignedManifestEnvelope, PqcError> {
    sign_manifest_for_context(seed, save_bytes, CONTEXT_MOS_SAVE_V1)
}

/// Verifies a serialized `SaveArchive` manifest strictly under `"mos-save-v1"`.
pub fn verify_savegame_manifest(
    envelope: &SignedManifestEnvelope,
    save_bytes: &[u8],
) -> Result<bool, PqcError> {
    verify_manifest_for_context(envelope, save_bytes, CONTEXT_MOS_SAVE_V1)
}

/// Seals a savegame backup into a post-quantum **`INNVTKE1`** hybrid envelope bound to `"mos-save-v1"`.
pub fn seal_encrypted_save_backup(
    recipient_encapsulation_key: &[u8],
    save_bytes: &[u8],
) -> Result<Vec<u8>, PqcError> {
    seal_innvtke1(recipient_encapsulation_key, save_bytes, CONTEXT_MOS_SAVE_V1)
}

/// Opens and authenticates a post-quantum **`INNVTKE1`** savegame backup bound to `"mos-save-v1"`.
pub fn open_encrypted_save_backup(
    recipient_decapsulation_key: &[u8],
    envelope: &[u8],
) -> Result<Vec<u8>, PqcError> {
    open_innvtke1(recipient_decapsulation_key, envelope, CONTEXT_MOS_SAVE_V1)
}
