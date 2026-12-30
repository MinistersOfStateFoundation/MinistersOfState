#![forbid(unsafe_code)]

//! Wave 33 — Zero-Flash 3-State Startup Gate (`FirstRun` -> `UpdateWhatsNew` -> `Ready`),
//! Calm Visual-First Welcome & Collapsed Terms/Privacy/Simulation Charter, WhatsApp-Style
//! NSA CNSA 2.0 (`mos-pqc`) Savegame & Preferences Backup Choice, and Settings Re-Entry.
//!
//! Zero mock data, zero mock cryptography: encrypted savegame backups seal real `SaveArchive`
//! and `AppPreferences` payloads using `mos-pqc` (`ML-KEM-1024`, `HKDF-SHA-512`, and `AES-256-GCM`
//! `INNVTKE1` envelopes) and authenticate them with Composite `Ed25519 + ML-DSA-87` (`"mos-save-v1"`).
//!
//! Optional `Innvt One Cloud Saves` is strictly disabled/badged `Coming Soon — Paid Subscription`
//! and delivered exclusively through the private `Framework <-> SharedServices` gateway (Rule #0).

use crate::engine::{CampaignState, SaveArchive};
use mos_core::{Locale, ThemeMode};
use mos_pqc::{
    COMPOSITE_SEED_LEN, CompositeKeyPair, ML_KEM_1024_SEED_LEN, MlKem1024KeyPair,
    SignedManifestEnvelope, composite_from_seed, composite_generate, decode_hex, encode_hex,
    ml_kem_1024_from_seed, ml_kem_1024_generate, open_encrypted_save_backup,
    seal_encrypted_save_backup, sha512_digest, sign_savegame_manifest, verify_savegame_manifest,
};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::{Path, PathBuf};

/// Current semantic application version baked at compile time (`Cargo.toml`).
pub const CURRENT_APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Schema version for persisted local `AppPreferences`.
pub const PREFERENCES_SCHEMA_VERSION: u32 = 1;

/// Schema version for encrypted `PqcSaveBackupBundle` files.
pub const PQC_BACKUP_BUNDLE_VERSION: u32 = 1;

/// Exact CNSA 2.0 cipher suite label surfaced in UI & backup receipts.
pub const PQC_BACKUP_CIPHER_LABEL: &str =
    "ML-KEM-1024 (FIPS 203) + AES-256-GCM (INNVTKE1) + Composite Ed25519+ML-DSA-87 (FIPS 204)";

/// Default user-editable custom folder suggestion for offline/NAS/external backups.
pub const DEFAULT_CUSTOM_BACKUP_FOLDER: &str = "~/Documents/MinistersOfState-Backups";

/// Canonical preset custom folders offered in the interactive Bevy UI.
pub const CUSTOM_BACKUP_FOLDER_PRESETS: [&str; 3] = [
    "~/Documents/MinistersOfState-Backups",
    "~/Backups/MinistersOfState",
    "./saves/pqc-backups",
];

/// Zero-flash 3-state startup gate resolved synchronously BEFORE the first UI frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StartupGateState {
    /// Persistent first-run welcome + savegame backup choice. Never auto-dismisses.
    FirstRun,
    /// Shown once per version bump when onboarding was completed on an older version.
    UpdateWhatsNew,
    /// Ready for Title/Campaign screen & normal gameplay.
    Ready,
}

/// Two calm visual steps inside `StartupGateState::FirstRun`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FirstRunStep {
    /// Step 1: Calm visual welcome card, 3 highlights, and collapsed-by-default Charter.
    WelcomeCharter,
    /// Step 2: WhatsApp-style CNSA 2.0 (`mos-pqc`) Savegame Backup Destination picker.
    SaveBackupChoice,
}

/// Re-entry modal overlays available anytime from `G09 Settings` once `StartupGateState::Ready`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingsModal {
    WhatsNew,
    TermsCharter,
    SaveBackupChoice,
    WelcomeGuide,
}

/// WhatsApp-style savegame & preferences backup destinations backed by `mos-pqc`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SaveBackupDestination {
    /// Sandboxed local application data directory (zero cloud, instant offline).
    #[default]
    ThisDeviceLocal,
    /// User's iCloud Drive folder (`MinistersOfState/Backups`, Apple ecosystem sync).
    ICloudDrive,
    /// User's Google Drive sync folder (`MinistersOfState/Backups`).
    GoogleDrive,
    /// User's Microsoft OneDrive sync folder (`MinistersOfState/Backups`).
    OneDrive,
    /// Any validated local/external/NAS folder chosen by the player.
    CustomFolder { path: String },
    /// Disabled / badged upcoming paid tier delivered strictly via private
    /// `Framework <-> SharedServices` gateway (NEVER called directly by client).
    InnvtOneCloudSaves,
}

impl SaveBackupDestination {
    /// Returns the 6 canonical destinations in WhatsApp-style presentation order.
    pub fn catalog(custom_path: &str) -> [Self; 6] {
        [
            Self::ThisDeviceLocal,
            Self::ICloudDrive,
            Self::GoogleDrive,
            Self::OneDrive,
            Self::CustomFolder {
                path: custom_path.to_string(),
            },
            Self::InnvtOneCloudSaves,
        ]
    }

    /// Returns `false` for `InnvtOneCloudSaves` (strictly disabled until paid Framework gateway).
    pub fn is_selectable(&self) -> bool {
        !matches!(self, Self::InnvtOneCloudSaves)
    }

    /// Stable user-facing destination name.
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::ThisDeviceLocal => "This Device (Local)",
            Self::ICloudDrive => "iCloud Drive",
            Self::GoogleDrive => "Google Drive",
            Self::OneDrive => "OneDrive",
            Self::CustomFolder { .. } => "Custom Folder",
            Self::InnvtOneCloudSaves => "Innvt One Cloud Saves",
        }
    }

    /// Short status badge shown beside each destination choice.
    pub fn badge_label(&self) -> &'static str {
        match self {
            Self::ThisDeviceLocal => "OFFLINE · DEFAULT",
            Self::ICloudDrive => "APPLE CLOUD SYNC",
            Self::GoogleDrive => "GOOGLE DRIVE SYNC",
            Self::OneDrive => "ONEDRIVE SYNC",
            Self::CustomFolder { .. } => "USER FOLDER",
            Self::InnvtOneCloudSaves => "Coming Soon — Paid Subscription",
        }
    }

    /// Concise single-line explanation of where the `mos-pqc` encrypted bundle lives.
    pub fn description(&self) -> &'static str {
        match self {
            Self::ThisDeviceLocal => {
                "Sealed INNVTKE1 saves stay strictly on this device with zero cloud sync."
            }
            Self::ICloudDrive => {
                "Stores ML-KEM-1024 + AES-256-GCM encrypted backups in your iCloud Drive folder."
            }
            Self::GoogleDrive => {
                "Stores ML-KEM-1024 + AES-256-GCM encrypted backups in your Google Drive folder."
            }
            Self::OneDrive => {
                "Stores ML-KEM-1024 + AES-256-GCM encrypted backups in your OneDrive folder."
            }
            Self::CustomFolder { .. } => {
                "Exports signed ML-DSA-87 + INNVTKE1 backups to any folder, NAS, or USB drive."
            }
            Self::InnvtOneCloudSaves => {
                "Disabled · Delivered exclusively via private Framework / SharedServices gateway."
            }
        }
    }

    /// Human-readable folder target summary for the active choice.
    pub fn resolved_folder_label(&self) -> String {
        match self {
            Self::ThisDeviceLocal => "AppData/MinistersOfState/Backups (Local)".into(),
            Self::ICloudDrive => "iCloud Drive/MinistersOfState/Backups".into(),
            Self::GoogleDrive => "Google Drive/MinistersOfState/Backups".into(),
            Self::OneDrive => "OneDrive/MinistersOfState/Backups".into(),
            Self::CustomFolder { path } => path.clone(),
            Self::InnvtOneCloudSaves => {
                "Unavailable (Paid Subscription · Framework/SharedServices Gateway)".into()
            }
        }
    }

    /// Validates whether this destination may be selected or written to (fail-closed).
    pub fn validate_for_selection(&self) -> Result<(), BackupConfigError> {
        match self {
            Self::InnvtOneCloudSaves => Err(BackupConfigError::PaidGatewayComingSoon),
            Self::CustomFolder { path } => {
                let trimmed = path.trim();
                if trimmed.is_empty() {
                    return Err(BackupConfigError::InvalidCustomFolder(
                        "custom backup folder path cannot be empty".into(),
                    ));
                }
                if trimmed.contains('\0') {
                    return Err(BackupConfigError::InvalidCustomFolder(
                        "custom backup folder path contains NUL byte".into(),
                    ));
                }
                if Path::new(trimmed)
                    .components()
                    .any(|c| matches!(c, std::path::Component::ParentDir))
                {
                    return Err(BackupConfigError::InvalidCustomFolder(
                        "custom backup folder path must not contain '..' traversal".into(),
                    ));
                }
                Ok(())
            }
            Self::ThisDeviceLocal | Self::ICloudDrive | Self::GoogleDrive | Self::OneDrive => {
                Ok(())
            }
        }
    }
}

/// Typed fail-closed errors for Wave 33 preferences & `mos-pqc` savegame backup operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackupConfigError {
    /// `Innvt One Cloud Saves` is coming soon & paid-only via `Framework <-> SharedServices`.
    PaidGatewayComingSoon,
    InvalidCustomFolder(String),
    Pqc(String),
    Io(String),
    Serialization(String),
    IntegrityMismatch(String),
}

impl fmt::Display for BackupConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PaidGatewayComingSoon => write!(
                f,
                "Innvt One Cloud Saves is Coming Soon (Paid Subscription) and is delivered exclusively via the private Framework <-> SharedServices gateway."
            ),
            Self::InvalidCustomFolder(msg) => write!(f, "invalid custom backup folder: {msg}"),
            Self::Pqc(msg) => write!(f, "CNSA 2.0 mos-pqc error: {msg}"),
            Self::Io(msg) => write!(f, "backup I/O error: {msg}"),
            Self::Serialization(msg) => write!(f, "backup serialization error: {msg}"),
            Self::IntegrityMismatch(msg) => write!(f, "backup integrity verification failed: {msg}"),
        }
    }
}

impl std::error::Error for BackupConfigError {}

/// Verified cryptographic receipt from a real `mos-pqc` encrypted backup round-trip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PqcBackupReceipt {
    pub destination_label: String,
    pub backup_target: String,
    pub algorithm: String,
    pub sealed_bytes: usize,
    pub payload_sha512_prefix: String,
    pub signature_verified: bool,
    pub roundtrip_verified: bool,
    pub campaign_quarter: u8,
    pub app_version: String,
}

/// Persisted user preferences & Wave 33 onboarding / version / backup state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppPreferences {
    pub schema_version: u32,
    pub onboarding_completed: bool,
    pub terms_charter_acknowledged: bool,
    pub last_seen_version: Option<String>,
    pub locale: Locale,
    pub theme: ThemeMode,
    pub high_contrast: bool,
    pub audio_enabled: bool,
    pub backup_destination: SaveBackupDestination,
    pub custom_backup_folder: String,
    pub last_pqc_backup_receipt: Option<PqcBackupReceipt>,
}

impl Default for AppPreferences {
    fn default() -> Self {
        Self {
            schema_version: PREFERENCES_SCHEMA_VERSION,
            onboarding_completed: false,
            terms_charter_acknowledged: false,
            last_seen_version: None,
            locale: Locale::En,
            theme: ThemeMode::Dark,
            high_contrast: false,
            audio_enabled: true,
            backup_destination: SaveBackupDestination::ThisDeviceLocal,
            custom_backup_folder: DEFAULT_CUSTOM_BACKUP_FOLDER.into(),
            last_pqc_backup_receipt: None,
        }
    }
}

impl AppPreferences {
    /// Returns preferences already onboarded on `CURRENT_APP_VERSION` (for automated smoke/soak).
    pub fn ready_for_current_version() -> Self {
        Self {
            onboarding_completed: true,
            terms_charter_acknowledged: true,
            last_seen_version: Some(CURRENT_APP_VERSION.into()),
            ..Self::default()
        }
    }

    /// Evaluates the deterministic zero-flash 3-state startup gate synchronously BEFORE Frame 0.
    pub fn resolve_startup_gate(&self, current_version: &str) -> StartupGateState {
        if !self.onboarding_completed {
            StartupGateState::FirstRun
        } else if self.last_seen_version.as_deref() != Some(current_version) {
            StartupGateState::UpdateWhatsNew
        } else {
            StartupGateState::Ready
        }
    }

    /// Updates the selected savegame backup destination fail-closed (blocks `InnvtOneCloudSaves`).
    pub fn set_backup_destination(
        &mut self,
        destination: SaveBackupDestination,
    ) -> Result<(), BackupConfigError> {
        destination.validate_for_selection()?;
        if let SaveBackupDestination::CustomFolder { ref path } = destination {
            self.custom_backup_folder = path.trim().to_string();
        }
        self.backup_destination = destination;
        Ok(())
    }

    /// Completes persistent First-Run onboarding after verifying the active backup choice.
    pub fn complete_first_run(&mut self, current_version: &str) -> Result<(), BackupConfigError> {
        self.backup_destination.validate_for_selection()?;
        self.terms_charter_acknowledged = true;
        self.onboarding_completed = true;
        self.last_seen_version = Some(current_version.to_string());
        Ok(())
    }

    /// Marks the current version's `"What's New"` release sheet as seen.
    pub fn acknowledge_whats_new(&mut self, current_version: &str) {
        self.last_seen_version = Some(current_version.to_string());
    }

    /// Atomically persists preferences to `path` via sibling temporary file + rename.
    pub fn save_atomic(&self, path: &Path) -> Result<(), BackupConfigError> {
        let encoded = serde_json::to_string_pretty(self)
            .map_err(|e| BackupConfigError::Serialization(e.to_string()))?;
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|e| BackupConfigError::Io(e.to_string()))?;
        }
        let tmp_path = path.with_extension("prefs.tmp");
        std::fs::write(&tmp_path, encoded.as_bytes())
            .map_err(|e| BackupConfigError::Io(e.to_string()))?;
        std::fs::rename(&tmp_path, path).map_err(|e| BackupConfigError::Io(e.to_string()))?;
        Ok(())
    }

    /// Strictly reads & validates preferences from `path` (rejects bad schema or corrupt JSON).
    pub fn load_strict(path: &Path) -> Result<Self, BackupConfigError> {
        let raw = std::fs::read_to_string(path).map_err(|e| BackupConfigError::Io(e.to_string()))?;
        let prefs: Self = serde_json::from_str(&raw)
            .map_err(|e| BackupConfigError::Serialization(e.to_string()))?;
        if prefs.schema_version != PREFERENCES_SCHEMA_VERSION {
            return Err(BackupConfigError::IntegrityMismatch(format!(
                "unsupported preferences schema_version {} (expected {})",
                prefs.schema_version, PREFERENCES_SCHEMA_VERSION
            )));
        }
        prefs.backup_destination.validate_for_selection()?;
        Ok(prefs)
    }

    /// Loads preferences synchronously before Frame 0, defaulting cleanly to `FirstRun` if absent.
    pub fn load_or_default(path: &Path) -> Self {
        Self::load_strict(path).unwrap_or_default()
    }
}

/// Plaintext payload sealed inside a post-quantum `INNVTKE1` savegame backup bundle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MosBackupPayloadV1 {
    pub bundle_version: u32,
    pub app_version: String,
    pub destination_label: String,
    pub save_archive: SaveArchive,
    pub preferences: AppPreferences,
}

/// Portable encrypted & post-quantum signed savegame backup file (`.mosbackup.json`).
///
/// Confidentiality: FIPS 203 `ML-KEM-1024` + `HKDF-SHA-512` + `AES-256-GCM` (`INNVTKE1`, AAD `"mos-save-v1"`).
/// Authenticity: Composite `Ed25519 + ML-DSA-87` + `SHA-512` (`"mos-save-v1"`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PqcSaveBackupBundle {
    pub bundle_version: u32,
    pub app_version: String,
    pub destination_label: String,
    pub cipher_suite: String,
    pub innvtke1_envelope_hex: String,
    pub signed_manifest: SignedManifestEnvelope,
}

/// Local post-quantum backup keyring holding FIPS 203 `ML-KEM-1024` + Composite `Ed25519+ML-DSA-87` keys.
pub struct PqcBackupKeyring {
    kem: MlKem1024KeyPair,
    sig: CompositeKeyPair,
}

impl fmt::Debug for PqcBackupKeyring {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PqcBackupKeyring")
            .field("kem_ek_len", &self.kem.encapsulation_key().len())
            .field("sig_pk_len", &self.sig.public_key().len())
            .finish()
    }
}

impl PqcBackupKeyring {
    /// Generates a fresh OS-CSPRNG CNSA 2.0 keyring (`ML-KEM-1024` + `Composite Ed25519+ML-DSA-87`).
    pub fn generate() -> Result<Self, BackupConfigError> {
        let kem = ml_kem_1024_generate().map_err(|e| BackupConfigError::Pqc(e.to_string()))?;
        let sig = composite_generate().map_err(|e| BackupConfigError::Pqc(e.to_string()))?;
        Ok(Self { kem, sig })
    }

    /// Deterministically derives a keyring from explicit 64-byte KEM and Composite seeds (for tests/recovery).
    pub fn from_seeds(
        kem_seed: &[u8; ML_KEM_1024_SEED_LEN],
        composite_seed: &[u8; COMPOSITE_SEED_LEN],
    ) -> Self {
        Self {
            kem: ml_kem_1024_from_seed(kem_seed),
            sig: composite_from_seed(composite_seed),
        }
    }

    /// Seals `campaign` + `prefs` into a real `INNVTKE1` envelope, signs it with Composite
    /// `Ed25519 + ML-DSA-87`, and performs an immediate fail-closed verification roundtrip.
    pub fn seal_and_sign(
        &self,
        campaign: &CampaignState,
        prefs: &AppPreferences,
    ) -> Result<(PqcSaveBackupBundle, PqcBackupReceipt), BackupConfigError> {
        prefs.backup_destination.validate_for_selection()?;

        let save_archive =
            SaveArchive::pack(campaign).map_err(BackupConfigError::Serialization)?;
        let destination_label = prefs.backup_destination.display_name().to_string();
        let backup_target = prefs.backup_destination.resolved_folder_label();
        let payload = MosBackupPayloadV1 {
            bundle_version: PQC_BACKUP_BUNDLE_VERSION,
            app_version: CURRENT_APP_VERSION.into(),
            destination_label: destination_label.clone(),
            save_archive,
            preferences: prefs.clone(),
        };
        let plaintext = serde_json::to_vec(&payload)
            .map_err(|e| BackupConfigError::Serialization(e.to_string()))?;

        let sealed = seal_encrypted_save_backup(self.kem.encapsulation_key(), &plaintext)
            .map_err(|e| BackupConfigError::Pqc(e.to_string()))?;
        let signed_manifest = sign_savegame_manifest(self.sig.seed(), &sealed)
            .map_err(|e| BackupConfigError::Pqc(e.to_string()))?;

        let bundle = PqcSaveBackupBundle {
            bundle_version: PQC_BACKUP_BUNDLE_VERSION,
            app_version: CURRENT_APP_VERSION.into(),
            destination_label: destination_label.clone(),
            cipher_suite: PQC_BACKUP_CIPHER_LABEL.into(),
            innvtke1_envelope_hex: encode_hex(&sealed),
            signed_manifest,
        };

        // Live fail-closed verification roundtrip before reporting receipt
        let restored = self.verify_and_restore(&bundle)?;
        let restored_campaign = restored
            .save_archive
            .unpack()
            .map_err(BackupConfigError::IntegrityMismatch)?;
        let roundtrip_ok = restored_campaign.seed == campaign.seed
            && restored_campaign.quarter == campaign.quarter
            && restored_campaign.compass == campaign.compass
            && restored.preferences.backup_destination == prefs.backup_destination;
        if !roundtrip_ok {
            return Err(BackupConfigError::IntegrityMismatch(
                "decrypted backup payload did not match source campaign state".into(),
            ));
        }

        let digest = sha512_digest(&sealed);
        let payload_sha512_prefix = encode_hex(&digest[..8]);
        let receipt = PqcBackupReceipt {
            destination_label,
            backup_target,
            algorithm: PQC_BACKUP_CIPHER_LABEL.into(),
            sealed_bytes: sealed.len(),
            payload_sha512_prefix,
            signature_verified: true,
            roundtrip_verified: true,
            campaign_quarter: campaign.quarter,
            app_version: CURRENT_APP_VERSION.into(),
        };
        Ok((bundle, receipt))
    }

    /// Verifies the Composite `Ed25519 + ML-DSA-87` manifest, decrypts `INNVTKE1`, and validates CRC-32.
    pub fn verify_and_restore(
        &self,
        bundle: &PqcSaveBackupBundle,
    ) -> Result<MosBackupPayloadV1, BackupConfigError> {
        if bundle.bundle_version != PQC_BACKUP_BUNDLE_VERSION {
            return Err(BackupConfigError::IntegrityMismatch(format!(
                "unsupported PQC backup bundle_version {} (expected {})",
                bundle.bundle_version, PQC_BACKUP_BUNDLE_VERSION
            )));
        }
        let sealed = decode_hex(&bundle.innvtke1_envelope_hex)
            .map_err(|e| BackupConfigError::Pqc(e.to_string()))?;

        let sig_ok = verify_savegame_manifest(&bundle.signed_manifest, &sealed)
            .map_err(|e| BackupConfigError::Pqc(e.to_string()))?;
        if !sig_ok {
            return Err(BackupConfigError::IntegrityMismatch(
                "Composite Ed25519 + ML-DSA-87 savegame manifest signature failed".into(),
            ));
        }

        let plaintext = open_encrypted_save_backup(self.kem.decapsulation_key(), &sealed)
            .map_err(|e| BackupConfigError::Pqc(e.to_string()))?;
        let payload: MosBackupPayloadV1 = serde_json::from_slice(&plaintext)
            .map_err(|e| BackupConfigError::Serialization(e.to_string()))?;
        if payload.bundle_version != PQC_BACKUP_BUNDLE_VERSION {
            return Err(BackupConfigError::IntegrityMismatch(
                "inner backup payload version mismatch".into(),
            ));
        }
        // Fail-closed inner IEEE CRC-32 validation
        let _ = payload
            .save_archive
            .unpack()
            .map_err(BackupConfigError::IntegrityMismatch)?;
        Ok(payload)
    }

    /// Atomically writes a sealed & signed CNSA 2.0 backup bundle to `target_file`.
    pub fn export_bundle_atomic(
        &self,
        campaign: &CampaignState,
        prefs: &AppPreferences,
        target_file: &Path,
    ) -> Result<(PqcSaveBackupBundle, PqcBackupReceipt), BackupConfigError> {
        let (bundle, mut receipt) = self.seal_and_sign(campaign, prefs)?;
        let encoded = serde_json::to_string_pretty(&bundle)
            .map_err(|e| BackupConfigError::Serialization(e.to_string()))?;
        if let Some(parent) = target_file.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|e| BackupConfigError::Io(e.to_string()))?;
        }
        let tmp_path = target_file.with_extension("mosbackup.tmp");
        std::fs::write(&tmp_path, encoded.as_bytes())
            .map_err(|e| BackupConfigError::Io(e.to_string()))?;
        std::fs::rename(&tmp_path, target_file)
            .map_err(|e| BackupConfigError::Io(e.to_string()))?;
        receipt.backup_target = target_file.display().to_string();
        Ok((bundle, receipt))
    }

    /// Reads, verifies signature, decrypts `INNVTKE1`, and validates CRC-32 from `path`.
    pub fn import_bundle_from_path(
        &self,
        path: &Path,
    ) -> Result<MosBackupPayloadV1, BackupConfigError> {
        let raw = std::fs::read_to_string(path).map_err(|e| BackupConfigError::Io(e.to_string()))?;
        let bundle: PqcSaveBackupBundle = serde_json::from_str(&raw)
            .map_err(|e| BackupConfigError::Serialization(e.to_string()))?;
        self.verify_and_restore(&bundle)
    }
}

/// Three crisp visual highlights shown on the calm First-Run Welcome card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WelcomeHighlight {
    pub badge: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
}

pub const WELCOME_HIGHLIGHTS: [WelcomeHighlight; 3] = [
    WelcomeHighlight {
        badge: "PARLIAMENT & FEDERALISM",
        title: "Constitutional Strategy & Coalitions",
        summary: "Lead across 8 archetype States, a 540-seat Jan Sabha, 240-seat Rajya Parishad, and 16th Finance Commission devolution.",
    },
    WelcomeHighlight {
        badge: "LOCAL-FIRST AI",
        title: "Offline Ava AI Advisors",
        summary: "Debate 12 persistent cabinet personas with bounded U > T > A MemKernel memory and zero cloud telemetry.",
    },
    WelcomeHighlight {
        badge: "ONE-WAY FIREWALL",
        title: "Direct Read-Only rashtreeya:// Civic Link",
        summary: "Inspect 16 constitutional concepts offline or open Rashtreeya read-only with zero game write-back.",
    },
];

/// Collapsed-by-default Terms, Offline Privacy & Fictional Political Simulation Charter sections.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CharterSection {
    pub heading: &'static str,
    pub body: &'static str,
}

pub const TERMS_PRIVACY_CHARTER: [CharterSection; 4] = [
    CharterSection {
        heading: "1. Fictional Political Simulation Charter",
        body: "The Republic of Samyukta, its 8 States, 5 symmetrical factions, and 12 personas are strictly fictional and non-partisan. Real constitutional references flow strictly one-way from Rashtreeya [T] via Innvt.CivicConcepts.v1.",
    },
    CharterSection {
        heading: "2. 100% Offline-First Privacy",
        body: "Ministers of State collects zero analytics, zero telemetry, zero advertising identifiers, and zero hidden network beacons. Your gameplay, preferences, and AI hearings remain on your device.",
    },
    CharterSection {
        heading: "3. Post-Quantum Save Ownership (mos-pqc)",
        body: "Campaign saves and preferences are sealed with NSA CNSA 2.0 FIPS 203 ML-KEM-1024 + AES-256-GCM (INNVTKE1) and authenticated with Composite Ed25519 + FIPS 204 ML-DSA-87 into your chosen local or user-owned sync folder.",
    },
    CharterSection {
        heading: "4. Apache-2.0 Open Source & Optional Future Sync",
        body: "The standalone game is licensed under Apache-2.0. Optional Innvt One Cloud Saves is a future paid subscription delivered exclusively via the private Framework <-> SharedServices gateway — never required to play.",
    },
];

/// Structured `"What's New"` release entries shown once per semantic version bump (and from Settings).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WhatsNewItem {
    pub badge: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
}

pub const WHATS_NEW_V0_2_0: [WhatsNewItem; 4] = [
    WhatsNewItem {
        badge: "CNSA 2.0 PQC",
        title: "Post-Quantum Savegame Backup Choice",
        detail: "Choose This Device, iCloud Drive, Google Drive, OneDrive, or Custom Folder — sealed with ML-KEM-1024 + AES-256-GCM and signed with Composite Ed25519 + ML-DSA-87.",
    },
    WhatsNewItem {
        badge: "20-QUARTER CAMPAIGN",
        title: "Full 5-Year Republic of Samyukta & 6 Endings",
        detail: "Play Act I Ward Sabha through Act III Union Cabinet with Dual-Key concurrence, 16th FC weight sliders, and 6-pillar DDF party reform.",
    },
    WhatsNewItem {
        badge: "EN · ML · HI",
        title: "Authentic Indic Shaping & WCAG AAA+ Contrast",
        detail: "Live English, Malayalam, and Hindi shaping via parley/harfrust/swash, Dark/Light/High-Contrast palettes, procedural SFX, and full gamepad navigation.",
    },
    WhatsNewItem {
        badge: "MODDING & CODEX",
        title: "ScenarioModV1 SDK & One-Way Rashtreeya Codex",
        detail: "Validate custom federations with Innvt.MosScenarioMod.v1 and browse 16 trilingual constitutional articles with read-only rashtreeya:// deep links.",
    },
];

/// Resolves the portable OS-standard local preferences file path (returns `None` on WASM).
pub fn default_preferences_path() -> Option<PathBuf> {
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Ok(override_path) = std::env::var("MOS_PREFERENCES_PATH") {
            let trimmed = override_path.trim();
            if !trimmed.is_empty() {
                return Some(PathBuf::from(trimmed));
            }
        }
        #[cfg(target_os = "macos")]
        {
            std::env::var_os("HOME").map(|home| {
                PathBuf::from(home)
                    .join("Library")
                    .join("Application Support")
                    .join("MinistersOfState")
                    .join("preferences.json")
            })
        }
        #[cfg(target_os = "windows")]
        {
            std::env::var_os("APPDATA").map(|appdata| {
                PathBuf::from(appdata)
                    .join("MinistersOfState")
                    .join("preferences.json")
            })
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
                return Some(
                    PathBuf::from(xdg)
                        .join("MinistersOfState")
                        .join("preferences.json"),
                );
            }
            std::env::var_os("HOME").map(|home| {
                PathBuf::from(home)
                    .join(".config")
                    .join("MinistersOfState")
                    .join("preferences.json")
            })
        }
    }
}
