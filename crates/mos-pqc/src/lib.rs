#![forbid(unsafe_code)]

//! Pure-Rust Apache-2.0 **NSA CNSA 2.0 Post-Quantum Cryptography** (`mos-pqc`) for
//! **Ministers of State** (`MinistersOfStateFoundation/MinistersOfState`).
//!
//! Implements the canonical Innvt wire specification (`SNV-RUST-PQC-20261230`) byte-for-byte
//! compatible with `.NET 10` (`Innvt.Framework.Contracts.Crypto` / `BouncyCastlePqcCryptoProvider`):
//! - **FIPS 203 `ML-KEM-1024`** + **`INNVTKE1`** Hybrid KEM (`ML-KEM-1024` + `HKDF-SHA-512` with
//!   raw 1,568-byte `kem_ct` salt + `AES-256-GCM`) for encrypted save/backup exports
//! - **FIPS 204 `ML-DSA-87`** + canonical domain-separated **Composite `Ed25519 + ML-DSA-87`**
//!   (`"INNVT-COMP-SIG-V1\0" || context || "\0" || SHA-512(msg)`) with unconditional
//!   `ed25519_dalek::VerifyingKey::verify_strict()` for scenario-mod (`"mos-mod-v1"`) and
//!   savegame (`"mos-save-v1"`) authentication.

pub mod envelope;
pub mod kem;
pub mod sig;

use std::fmt;

/// Domain context for authenticating `Innvt.MosScenarioMod.v1` scenario packs.
pub const CONTEXT_MOS_MOD_V1: &[u8] = b"mos-mod-v1";
/// Domain context & AAD for authenticating and sealing Ministers of State save/backup envelopes.
pub const CONTEXT_MOS_SAVE_V1: &[u8] = b"mos-save-v1";
/// Maximum NIST FIPS 204 context length (`255` bytes).
pub const MAX_CONTEXT_LEN: usize = 255;

/// Typed fail-closed error returned by all CNSA 2.0 cryptographic operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PqcError {
    RngFailure(String),
    InvalidKeyLength { expected: usize, actual: usize },
    InvalidKey(String),
    InvalidContextLength(usize),
    InvalidEnvelope(String),
    InvalidCiphertext(String),
    KeyDerivationFailed,
    EncryptionFailed,
    DecryptionFailed,
    SigningFailed(String),
    Serialization(String),
}

impl fmt::Display for PqcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RngFailure(msg) => write!(f, "CSPRNG failure: {msg}"),
            Self::InvalidKeyLength { expected, actual } => {
                write!(f, "invalid key length: expected {expected} B, got {actual} B")
            }
            Self::InvalidKey(msg) => write!(f, "invalid key: {msg}"),
            Self::InvalidContextLength(len) => {
                write!(f, "context length {len} exceeds FIPS 204 limit ({MAX_CONTEXT_LEN})")
            }
            Self::InvalidEnvelope(msg) => write!(f, "invalid envelope: {msg}"),
            Self::InvalidCiphertext(msg) => write!(f, "invalid ciphertext: {msg}"),
            Self::KeyDerivationFailed => write!(f, "HKDF-SHA-512 key derivation failed"),
            Self::EncryptionFailed => write!(f, "AES-256-GCM encryption failed"),
            Self::DecryptionFailed => write!(f, "AES-256-GCM authentication or decryption failed"),
            Self::SigningFailed(msg) => write!(f, "signature generation failed: {msg}"),
            Self::Serialization(msg) => write!(f, "serialization error: {msg}"),
        }
    }
}

impl std::error::Error for PqcError {}

pub(crate) fn fill_os_random(dest: &mut [u8]) -> Result<(), PqcError> {
    getrandom::fill(dest).map_err(|e| PqcError::RngFailure(e.to_string()))
}

pub(crate) fn slice_to_array<const N: usize>(slice: &[u8]) -> Result<[u8; N], PqcError> {
    slice.try_into().map_err(|_| PqcError::InvalidKeyLength {
        expected: N,
        actual: slice.len(),
    })
}

pub use envelope::{
    COMPOSITE_ALGORITHM_ID, SignedManifestEnvelope, decode_hex, encode_hex,
    open_encrypted_save_backup, seal_encrypted_save_backup, sha512_digest,
    sign_scenario_mod_manifest, sign_savegame_manifest, verify_scenario_mod_manifest,
    verify_savegame_manifest,
};
pub use kem::{
    AES_256_GCM_NONCE_LEN, AES_256_GCM_TAG_LEN, HYBRID_ENVELOPE_MAGIC, HYBRID_ENVELOPE_MIN_LEN,
    HYBRID_HKDF_INFO_PREFIX, ML_KEM_1024_CT_LEN, ML_KEM_1024_DK_LEN, ML_KEM_1024_EK_LEN,
    ML_KEM_1024_SEED_LEN, ML_KEM_1024_SS_LEN, MlKem1024KeyPair, ml_kem_1024_decapsulate,
    ml_kem_1024_encapsulate, ml_kem_1024_from_seed, ml_kem_1024_generate, open_innvtke1,
    seal_innvtke1, seal_innvtke1_deterministic,
};
pub use sig::{
    COMPOSITE_PK_LEN, COMPOSITE_SEED_LEN, COMPOSITE_SIG_DOMAIN_PREFIX, COMPOSITE_SIG_LEN,
    CompositeKeyPair, ED25519_PK_LEN, ED25519_SIG_LEN, ED25519_SK_LEN, ML_DSA_87_PK_LEN,
    ML_DSA_87_SEED_LEN, ML_DSA_87_SIG_LEN, ML_DSA_87_SK_LEN, MlDsa87KeyPair,
    build_composite_transcript, composite_from_seed, composite_generate, composite_sign,
    composite_verify, ml_dsa_87_from_seed, ml_dsa_87_generate, ml_dsa_87_sign, ml_dsa_87_verify,
};

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signature, VerifyingKey};

    #[test]
    fn ml_kem_1024_seed_determinism_encaps_decaps_and_implicit_rejection() {
        let seed = [0x42u8; ML_KEM_1024_SEED_LEN];
        let kp_a = ml_kem_1024_from_seed(&seed);
        let kp_b = ml_kem_1024_from_seed(&seed);

        assert_eq!(kp_a.encapsulation_key().len(), ML_KEM_1024_EK_LEN);
        assert_eq!(kp_a.decapsulation_key().len(), ML_KEM_1024_DK_LEN);
        assert_eq!(kp_a.encapsulation_key(), kp_b.encapsulation_key());
        assert_eq!(kp_a.decapsulation_key(), kp_b.decapsulation_key());

        let (ct, ss_enc) =
            ml_kem_1024_encapsulate(kp_a.encapsulation_key()).expect("encapsulate");
        assert_eq!(ct.len(), ML_KEM_1024_CT_LEN);

        let ss_dec = ml_kem_1024_decapsulate(kp_a.decapsulation_key(), &ct).expect("decapsulate");
        assert_eq!(*ss_enc, *ss_dec);

        // FIPS 203 implicit rejection: flipping 1 bit in kem_ct yields a different shared secret
        let mut tampered_ct = ct;
        tampered_ct[17] ^= 0x80;
        let ss_bad =
            ml_kem_1024_decapsulate(kp_a.decapsulation_key(), &tampered_ct).expect("implicit rej");
        assert_ne!(*ss_enc, *ss_bad);
    }

    #[test]
    fn innvtke1_hybrid_envelope_wire_layout_roundtrip_and_tamper_rejection() {
        let recipient = ml_kem_1024_generate().expect("keygen");
        let other = ml_kem_1024_generate().expect("other keygen");
        let plaintext = b"Republic of Samyukta Q12 SaveArchive JSON payload (FRBM audited)";
        let aad = CONTEXT_MOS_SAVE_V1;

        let envelope =
            seal_innvtke1(recipient.encapsulation_key(), plaintext, aad).expect("seal INNVTKE1");
        assert_eq!(&envelope[..8], HYBRID_ENVELOPE_MAGIC);
        assert_eq!(envelope.len(), HYBRID_ENVELOPE_MIN_LEN + plaintext.len());

        // Round-trip decryption succeeds
        let opened = open_innvtke1(recipient.decapsulation_key(), &envelope, aad).expect("open");
        assert_eq!(opened, plaintext);

        // Deterministic sealing yields identical wire bytes for identical inputs/randomness
        let encaps_seed = [0x11u8; 32];
        let nonce = [0x22u8; AES_256_GCM_NONCE_LEN];
        let det_a = seal_innvtke1_deterministic(
            recipient.encapsulation_key(),
            plaintext,
            aad,
            &encaps_seed,
            nonce,
        )
        .expect("det seal a");
        let det_b = seal_innvtke1_deterministic(
            recipient.encapsulation_key(),
            plaintext,
            aad,
            &encaps_seed,
            nonce,
        )
        .expect("det seal b");
        assert_eq!(det_a, det_b);
        assert_eq!(
            open_innvtke1(recipient.decapsulation_key(), &det_a, aad).expect("open det"),
            plaintext
        );

        // Tamper 1: Magic header byte
        let mut bad_magic = envelope.clone();
        bad_magic[7] = b'2';
        assert!(open_innvtke1(recipient.decapsulation_key(), &bad_magic, aad).is_err());

        // Tamper 2: 1 bit in ML-KEM-1024 ciphertext (triggers implicit rejection + HKDF salt change)
        let mut bad_kem_ct = envelope.clone();
        bad_kem_ct[8 + 500] ^= 0x01;
        assert!(open_innvtke1(recipient.decapsulation_key(), &bad_kem_ct, aad).is_err());

        // Tamper 3: 1 bit in AES-256-GCM nonce
        let mut bad_nonce = envelope.clone();
        bad_nonce[8 + ML_KEM_1024_CT_LEN] ^= 0x04;
        assert!(open_innvtke1(recipient.decapsulation_key(), &bad_nonce, aad).is_err());

        // Tamper 4: 1 bit in AES-256-GCM authentication tag
        let mut bad_tag = envelope.clone();
        bad_tag[8 + ML_KEM_1024_CT_LEN + AES_256_GCM_NONCE_LEN + 3] ^= 0x10;
        assert!(open_innvtke1(recipient.decapsulation_key(), &bad_tag, aad).is_err());

        // Tamper 5: 1 bit in ciphertext body
        let mut bad_body = envelope.clone();
        let last = bad_body.len() - 1;
        bad_body[last] ^= 0x01;
        assert!(open_innvtke1(recipient.decapsulation_key(), &bad_body, aad).is_err());

        // Tamper 6: Wrong AAD (domain-separation binding)
        assert!(open_innvtke1(recipient.decapsulation_key(), &envelope, CONTEXT_MOS_MOD_V1).is_err());

        // Tamper 7: Wrong recipient decapsulation key
        assert!(open_innvtke1(other.decapsulation_key(), &envelope, aad).is_err());

        // Tamper 8: Truncated envelope (< 1,604 B)
        assert!(open_innvtke1(recipient.decapsulation_key(), &envelope[..1603], aad).is_err());
    }

    #[test]
    fn ml_dsa_87_seed_determinism_context_binding_and_tamper_rejection() {
        let seed = [0x7Au8; ML_DSA_87_SEED_LEN];
        let kp_a = ml_dsa_87_from_seed(&seed);
        let kp_b = ml_dsa_87_from_seed(&seed);

        assert_eq!(kp_a.public_key().len(), ML_DSA_87_PK_LEN);
        assert_eq!(kp_a.private_key().len(), ML_DSA_87_SK_LEN);
        assert_eq!(kp_a.public_key(), kp_b.public_key());

        let msg = b"Innvt.MosScenarioMod.v1 canonical manifest";
        let sig = ml_dsa_87_sign(kp_a.private_key(), msg, CONTEXT_MOS_MOD_V1).expect("sign");
        assert_eq!(sig.len(), ML_DSA_87_SIG_LEN);

        assert!(ml_dsa_87_verify(kp_a.public_key(), msg, &sig, CONTEXT_MOS_MOD_V1).expect("ver"));
        assert!(!ml_dsa_87_verify(kp_a.public_key(), msg, &sig, CONTEXT_MOS_SAVE_V1).expect("ctx"));
        assert!(
            !ml_dsa_87_verify(kp_a.public_key(), b"tampered", &sig, CONTEXT_MOS_MOD_V1)
                .expect("msg")
        );

        let mut bad_sig = sig;
        bad_sig[120] ^= 0x02;
        assert!(!ml_dsa_87_verify(kp_a.public_key(), msg, &bad_sig, CONTEXT_MOS_MOD_V1).expect("s"));

        // FIPS 204 rejects context > 255 bytes fail-closed
        let oversized_ctx = [b'x'; 256];
        assert!(ml_dsa_87_sign(kp_a.private_key(), msg, &oversized_ctx).is_err());
    }

    #[test]
    fn composite_ed25519_ml_dsa_87_isolated_tamper_and_strict_verify() {
        let kp = composite_generate().expect("composite keygen");
        assert_eq!(kp.public_key().len(), COMPOSITE_PK_LEN);
        assert_eq!(kp.seed().len(), COMPOSITE_SEED_LEN);

        // Verify deterministic reconstruction from 64-byte seed
        let kp_rebuilt = composite_from_seed(kp.seed());
        assert_eq!(kp.public_key(), kp_rebuilt.public_key());

        let msg = b"Ministers of State ScenarioModV1 payload";
        let m_prime = build_composite_transcript(msg, CONTEXT_MOS_MOD_V1).expect("transcript");
        assert!(m_prime.starts_with(COMPOSITE_SIG_DOMAIN_PREFIX));
        assert_eq!(
            m_prime.len(),
            COMPOSITE_SIG_DOMAIN_PREFIX.len() + CONTEXT_MOS_MOD_V1.len() + 1 + 64
        );

        let sig = composite_sign(kp.seed(), msg, CONTEXT_MOS_MOD_V1).expect("composite sign");
        assert_eq!(sig.len(), COMPOSITE_SIG_LEN);
        assert!(
            composite_verify(kp.public_key(), msg, &sig, CONTEXT_MOS_MOD_V1).expect("valid")
        );

        // Isolated tamper 1: Flip 1 bit ONLY in the Ed25519 half (bytes 0..64)
        let mut bad_ed = sig.clone();
        bad_ed[10] ^= 0x01;
        assert!(
            !composite_verify(kp.public_key(), msg, &bad_ed, CONTEXT_MOS_MOD_V1)
                .expect("reject isolated Ed25519 tamper")
        );

        // Isolated tamper 2: Flip 1 bit ONLY in the ML-DSA-87 half (bytes 64..4691)
        let mut bad_ml = sig.clone();
        bad_ml[ED25519_SIG_LEN + 999] ^= 0x01;
        assert!(
            !composite_verify(kp.public_key(), msg, &bad_ml, CONTEXT_MOS_MOD_V1)
                .expect("reject isolated ML-DSA-87 tamper")
        );

        // Domain-separation context mismatch rejected
        assert!(
            !composite_verify(kp.public_key(), msg, &sig, CONTEXT_MOS_SAVE_V1)
                .expect("reject wrong context")
        );

        // RFC 8032 TV1 strict-verification check + non-canonical S = L rejection
        let tv1_pk: [u8; 32] = decode_hex(
            "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a",
        )
        .expect("pk hex")
        .try_into()
        .expect("32B");
        let tv1_sig: [u8; 64] = decode_hex(
            "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e06522490155\
             5fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b",
        )
        .expect("sig hex")
        .try_into()
        .expect("64B");
        let vk = VerifyingKey::from_bytes(&tv1_pk).expect("tv1 vk");
        assert!(vk.verify_strict(b"", &Signature::from_bytes(&tv1_sig)).is_ok());

        // Small-order / non-canonical Ed25519 S = L (group order) MUST fail verify_strict()
        let mut s_equals_l = [0u8; 64];
        let order_l: [u8; 32] = [
            0xed, 0xd3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9,
            0xde, 0x14, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x10,
        ];
        s_equals_l[32..64].copy_from_slice(&order_l);
        assert!(vk.verify_strict(b"", &Signature::from_bytes(&s_equals_l)).is_err());
    }

    #[test]
    fn scenario_mod_and_savegame_manifests_and_encrypted_backups_roundtrip() {
        let signer = composite_generate().expect("signer");
        let mod_json = include_str!("../../../docs/contracts/sample-scenario-mod-v1.json");

        let mod_env =
            sign_scenario_mod_manifest(signer.seed(), mod_json.as_bytes()).expect("sign mod");
        assert_eq!(mod_env.algorithm, COMPOSITE_ALGORITHM_ID);
        assert_eq!(mod_env.context, "mos-mod-v1");
        assert!(verify_scenario_mod_manifest(&mod_env, mod_json.as_bytes()).expect("verify mod"));

        // Cross-context misuse (passing a mod manifest to savegame verifier) MUST fail
        assert!(
            !verify_savegame_manifest(&mod_env, mod_json.as_bytes()).expect("cross-ctx rejected")
        );

        // Signed savegame + INNVTKE1 encrypted backup export round-trip
        let save_bytes = b"{\"format_version\":1,\"seed\":402819,\"quarter\":12}";
        let save_env = sign_savegame_manifest(signer.seed(), save_bytes).expect("sign save");
        assert!(verify_savegame_manifest(&save_env, save_bytes).expect("verify save"));

        let backup_kp = ml_kem_1024_generate().expect("backup kem keygen");
        let sealed =
            seal_encrypted_save_backup(backup_kp.encapsulation_key(), save_bytes).expect("seal");
        let restored =
            open_encrypted_save_backup(backup_kp.decapsulation_key(), &sealed).expect("open");
        assert_eq!(restored, save_bytes);
    }
}
