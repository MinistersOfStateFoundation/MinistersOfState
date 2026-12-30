#![forbid(unsafe_code)]

//! Pure-Rust deterministic simulation core for **Ministers of State** (`mos-sim`).
//! Zero unsafe code, zero Bevy/GPU dependency, zero AI RAM required (Tier-0 playable).

pub mod engine;
pub mod fiscal;
pub mod media;
pub mod onboarding;
pub mod parliament;
pub mod party;

pub use engine::{
    CampaignEnding, CampaignState, PlayerAction, SaveArchive, StateRuntime, VerifiedSimReceipt,
};
pub use fiscal::{
    FcWeightAxis, FinanceCommissionWeights, UnionFiscalState, compute_horizontal_devolution,
};
pub use media::{GazetteHeadline, IndicatorTriplet, synthesize_morning_gazette};
pub use onboarding::{
    AppPreferences, BackupConfigError, CURRENT_APP_VERSION, CUSTOM_BACKUP_FOLDER_PRESETS,
    CharterSection, DEFAULT_CUSTOM_BACKUP_FOLDER, FirstRunStep, MosBackupPayloadV1,
    PQC_BACKUP_BUNDLE_VERSION, PQC_BACKUP_CIPHER_LABEL, PREFERENCES_SCHEMA_VERSION,
    PqcBackupKeyring, PqcBackupReceipt, PqcSaveBackupBundle, SaveBackupDestination, SettingsModal,
    StartupGateState, TERMS_PRIVACY_CHARTER, WELCOME_HIGHLIGHTS, WHATS_NEW_V0_2_0,
    WelcomeHighlight, WhatsNewItem, default_preferences_path,
};
pub use parliament::{
    BillRoute, FactionRuntime, VoteOutcome, check_dual_key_concurrence, coalition_jan_sabha_seats,
    simulate_bill_vote, simulate_bill_vote_with_thresholds,
};
pub use party::{DdfPillar, MeritScorecardInput, MeritZone, PartyDdfState};

#[cfg(test)]
mod tests {
    use super::*;
    use mos_core::CareerAct;
    use mos_data::{campaign_bills, samyukta_states};

    #[test]
    fn full_campaign_is_bit_for_bit_deterministic_for_same_seed() {
        let run = |seed| {
            let mut st = CampaignState::new(seed, CareerAct::Act1WardConstituency);
            while st.ending.is_none() {
                let _ = st.apply_action(PlayerAction::ResolveQuarterlyDossier {
                    choose_sreyas: st.quarter.is_multiple_of(2),
                });
                let _ = st.apply_action(PlayerAction::AdvanceDdfPillar {
                    pillar: DdfPillar::ALL[(st.quarter as usize) % 6],
                });
                let _ = st.apply_action(PlayerAction::EndQuarter);
            }
            st
        };
        let a = run(402_819);
        let b = run(402_819);
        assert_eq!(a, b);
        assert!(a.ending.is_some());
    }

    #[test]
    fn high_hdi_devolution_paradox_and_demographic_rebalance() {
        let states = samyukta_states();
        let default_w = FinanceCommissionWeights::default();
        let base_shares = compute_horizontal_devolution(&states, &default_w);
        let total: f64 = base_shares.values().sum();
        assert!((total - 1.0).abs() < 1e-6);

        // Under 15th-FC default (45% income distance), high-HDI Theeradesham gets much less than heartland Madhyavarta
        let base_theera = base_shares["ST-01"];
        let base_madhya = base_shares["ST-03"];
        assert!(base_theera < 0.06 && base_madhya > 0.30);

        let mut rebalanced = default_w;
        rebalanced.rebalance_demographic_vs_income(0.10);
        let new_shares = compute_horizontal_devolution(&states, &rebalanced);
        assert!(new_shares["ST-01"] > base_theera);
        assert!(new_shares["ST-03"] < base_madhya);
    }

    #[test]
    fn money_bill_bypass_raises_court_risk_and_lowers_institutional_trust() {
        let mut st = CampaignState::new(99, CareerAct::Act2MinisterOfStateAttached);
        let trust_before = st.institutional_trust;
        let risk_before = st.court_challenge_risk;
        let bill_id = campaign_bills()[0].id.clone();

        let res = st
            .apply_action(PlayerAction::VoteBill {
                bill_id,
                route: BillRoute::MoneyBillBypass,
            })
            .expect("money bill vote");
        assert!(res.contains("MoneyBillBypass"));
        assert!(st.court_challenge_risk >= risk_before + 12.0);
        assert!(st.institutional_trust < trust_before + 1.0);
    }

    #[test]
    fn attached_mos_dual_key_gate_blocks_when_senior_trust_and_override_fail() {
        assert!(check_dual_key_concurrence(64.0, 50.0, 50.0));
        assert!(!check_dual_key_concurrence(42.0, 60.0, 50.0));
        assert!(check_dual_key_concurrence(42.0, 75.0, 62.0));
    }

    #[test]
    fn ddf_merit_scorecard_classifies_green_yellow_red_zones() {
        let green = MeritScorecardInput {
            mobilisation: 88.0,
            engagement: 84.0,
            outreach: 90.0,
            small_donors: 80.0,
            mentorship: 85.0,
        };
        let yellow = MeritScorecardInput {
            mobilisation: 60.0,
            engagement: 55.0,
            outreach: 58.0,
            small_donors: 52.0,
            mentorship: 50.0,
        };
        let red = MeritScorecardInput {
            mobilisation: 25.0,
            engagement: 30.0,
            outreach: 28.0,
            small_donors: 20.0,
            mentorship: 25.0,
        };
        assert_eq!(green.classify_zone(), MeritZone::Green);
        assert_eq!(yellow.classify_zone(), MeritZone::Yellow);
        assert_eq!(red.classify_zone(), MeritZone::Red);
    }

    #[test]
    fn nonlinear_data_suppression_triggers_credibility_shock() {
        let honest = IndicatorTriplet::aligned(16.2);
        assert_eq!(honest.audit_leak_credibility_shock(), 0.0);

        let suppressed = IndicatorTriplet {
            ground_truth: 18.4,
            official_published: 14.0,
            media_perceived: 15.0,
        };
        assert!(suppressed.audit_leak_credibility_shock() > 15.0);
    }

    #[test]
    fn save_archive_crc32_detects_tampering() {
        let st = CampaignState::new(777, CareerAct::Act2MinisterOfStateAttached);
        let mut archive = SaveArchive::pack(&st).expect("pack");
        let restored = archive.unpack().expect("unpack");
        assert_eq!(restored.seed, st.seed);
        assert_eq!(restored.quarter, st.quarter);
        assert_eq!(restored.rng, st.rng);
        assert_eq!(restored.compass, st.compass);
        assert_eq!(restored.verified_receipts, st.verified_receipts);
        assert_eq!(restored.states.len(), st.states.len());
        for (a, b) in restored.states.iter().zip(st.states.iter()) {
            assert_eq!(a.def.id, b.def.id);
            assert!(
                (a.horizontal_devolution_share - b.horizontal_devolution_share).abs() < 1e-12
            );
        }
        assert!(
            (restored.fiscal.union_debt_to_gdp_pct() - st.fiscal.union_debt_to_gdp_pct()).abs()
                < 1e-12
        );

        archive.payload_json.push(' ');
        assert!(archive.unpack().is_err());
    }

    #[test]
    fn custom_scenario_mod_simulates_deterministically_through_devolution_and_votes() {
        let sample_json = include_str!("../../../docs/contracts/sample-scenario-mod-v1.json");
        let scenario = mos_data::ScenarioModV1::from_json_str(sample_json).expect("valid mod");
        let mut st = CampaignState::from_scenario_mod(
            12_345,
            CareerAct::Act2MinisterOfStateAttached,
            &scenario,
        )
        .expect("init from mod");

        assert_eq!(st.federation_name, "Southern Maritime Confederation");
        assert_eq!(st.states.len(), 4);
        assert_eq!(st.factions.len(), 3);
        assert_eq!(st.jan_sabha_majority, 101);
        assert_eq!(st.coalition_seats(), 126);

        let before_malabarica = st.states[0].horizontal_devolution_share;
        st.apply_action(PlayerAction::AdjustFcWeightAxis {
            axis: FcWeightAxis::ForestEcology,
            delta: 0.05,
        })
        .expect("ecology adjust");
        assert!(st.states[0].horizontal_devolution_share > before_malabarica);

        let bill_id = campaign_bills()[0].id.clone();
        st.apply_action(PlayerAction::VoteBill {
            bill_id,
            route: BillRoute::Ordinary,
        })
        .expect("vote in custom federation");
        assert!(st.last_vote.is_some());
        st.apply_action(PlayerAction::EndQuarter).expect("end quarter");
        assert_eq!(st.quarter, 7);
    }

    #[test]
    fn save_archive_disk_persistence_detects_bit_flip_truncation_forged_crc_and_bad_version() {
        let mut st = CampaignState::new(90210, CareerAct::Act1WardConstituency);
        let _ = st.apply_action(PlayerAction::ResolveQuarterlyDossier { choose_sreyas: true });

        let dir = std::env::temp_dir().join("mos-sim-save-integrity-test");
        let path = dir.join("campaign-slot-1.mos.json");

        // 1. Atomic save & verified load
        let saved = SaveArchive::save_to_path(&st, &path).expect("atomic save");
        let loaded = SaveArchive::load_from_path(&path).expect("verified load");
        assert_eq!(loaded.seed, st.seed);
        assert_eq!(loaded.compass, st.compass);
        assert_eq!(loaded.verified_receipts, st.verified_receipts);

        // 2. Single-character payload corruption on disk must fail CRC-32 check
        let mut raw = std::fs::read_to_string(&path).expect("read save");
        let mutated = raw.replacen("Republic of Samyukta", "Republic of SamyuktX", 1);
        assert_ne!(mutated, raw);
        std::fs::write(&path, &mutated).expect("write mutated");
        let err = SaveArchive::load_from_path(&path).expect_err("must reject bit-flipped save");
        assert!(err.contains("CRC-32 mismatch"), "unexpected error: {err}");

        // 3. Forged CRC header mismatch must fail
        let mut forged = saved.clone();
        forged.crc32 ^= 0x0000_0001;
        assert!(forged.unpack().is_err());

        // 4. Unsupported future format_version must fail closed
        let mut bad_ver = saved;
        bad_ver.format_version = 999;
        let ver_err = bad_ver.unpack().expect_err("must reject unsupported version");
        assert!(ver_err.contains("unsupported save format_version"));

        // 5. Truncated save file on disk must fail cleanly
        raw.truncate(raw.len() / 2);
        std::fs::write(&path, &raw).expect("write truncated");
        assert!(SaveArchive::load_from_path(&path).is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn wave33_startup_gate_transitions_persistently_across_first_run_update_and_ready() {
        let mut prefs = AppPreferences::default();
        // Persistent FirstRun until explicitly completed
        assert_eq!(prefs.resolve_startup_gate("0.2.0"), StartupGateState::FirstRun);
        assert_eq!(prefs.resolve_startup_gate("0.2.0"), StartupGateState::FirstRun);

        // Selecting Innvt One Cloud Saves fails closed and preserves local destination
        let blocked = prefs.set_backup_destination(SaveBackupDestination::InnvtOneCloudSaves);
        assert_eq!(blocked, Err(BackupConfigError::PaidGatewayComingSoon));
        assert_eq!(prefs.backup_destination, SaveBackupDestination::ThisDeviceLocal);
        assert!(!SaveBackupDestination::InnvtOneCloudSaves.is_selectable());

        // Path traversal / empty custom folders fail closed
        assert!(
            prefs
                .set_backup_destination(SaveBackupDestination::CustomFolder { path: "".into() })
                .is_err()
        );
        assert!(
            prefs
                .set_backup_destination(SaveBackupDestination::CustomFolder {
                    path: "../outside".into()
                })
                .is_err()
        );

        // All 5 user-owned destinations validate cleanly
        for dest in [
            SaveBackupDestination::ThisDeviceLocal,
            SaveBackupDestination::ICloudDrive,
            SaveBackupDestination::GoogleDrive,
            SaveBackupDestination::OneDrive,
            SaveBackupDestination::CustomFolder {
                path: "~/Documents/MinistersOfState-Backups".into(),
            },
        ] {
            assert!(dest.is_selectable());
            prefs.set_backup_destination(dest.clone()).expect("valid dest");
            assert_eq!(prefs.backup_destination, dest);
        }

        // Complete FirstRun -> Ready on 0.2.0; atomic disk save & reload stays Ready (zero flash)
        prefs.complete_first_run("0.2.0").expect("complete first run");
        assert!(prefs.onboarding_completed);
        assert!(prefs.terms_charter_acknowledged);
        assert_eq!(prefs.resolve_startup_gate("0.2.0"), StartupGateState::Ready);

        let dir = std::env::temp_dir().join("mos-sim-wave33-prefs-test");
        let path = dir.join("preferences.json");
        prefs.save_atomic(&path).expect("save prefs");
        let mut reloaded = AppPreferences::load_strict(&path).expect("load prefs");
        assert_eq!(reloaded, prefs);
        assert_eq!(reloaded.resolve_startup_gate("0.2.0"), StartupGateState::Ready);

        // Version bump triggers UpdateWhatsNew exactly once until acknowledged
        assert_eq!(
            reloaded.resolve_startup_gate("0.3.0"),
            StartupGateState::UpdateWhatsNew
        );
        reloaded.acknowledge_whats_new("0.3.0");
        assert_eq!(reloaded.resolve_startup_gate("0.3.0"), StartupGateState::Ready);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn wave33_mos_pqc_savegame_backup_seals_signs_persists_and_rejects_tamper() {
        let mut campaign = CampaignState::new(402_819, CareerAct::Act2MinisterOfStateAttached);
        let _ = campaign.apply_action(PlayerAction::ResolveQuarterlyDossier { choose_sreyas: true });

        let mut prefs = AppPreferences::ready_for_current_version();
        prefs
            .set_backup_destination(SaveBackupDestination::ICloudDrive)
            .expect("icloud choice");

        let keyring = PqcBackupKeyring::generate().expect("pqc keyring");
        let other_keyring = PqcBackupKeyring::generate().expect("other keyring");

        let dir = std::env::temp_dir().join("mos-sim-wave33-pqc-backup-test");
        let bundle_path = dir.join("campaign-q6.mosbackup.json");

        // 1. Seal (ML-KEM-1024 + AES-256-GCM INNVTKE1), sign (Composite Ed25519+ML-DSA-87), persist & restore
        let (bundle, receipt) = keyring
            .export_bundle_atomic(&campaign, &prefs, &bundle_path)
            .expect("export pqc backup");
        assert!(receipt.signature_verified);
        assert!(receipt.roundtrip_verified);
        assert_eq!(receipt.destination_label, "iCloud Drive");
        assert!(receipt.sealed_bytes > 1_604);
        assert_eq!(receipt.payload_sha512_prefix.len(), 16);

        let restored = keyring
            .import_bundle_from_path(&bundle_path)
            .expect("import verified pqc backup");
        let restored_camp = restored.save_archive.unpack().expect("unpack campaign");
        assert_eq!(restored_camp.seed, campaign.seed);
        assert_eq!(restored_camp.compass, campaign.compass);
        assert_eq!(restored.preferences.backup_destination, SaveBackupDestination::ICloudDrive);

        // 2. Wrong recipient keyring must fail decryption fail-closed
        assert!(other_keyring.verify_and_restore(&bundle).is_err());

        // 3. Single hex flip in INNVTKE1 ciphertext must fail Composite signature verification
        let mut bad_ct = bundle.clone();
        let mut bytes = bad_ct.innvtke1_envelope_hex.into_bytes();
        bytes[100] = if bytes[100] == b'0' { b'1' } else { b'0' };
        bad_ct.innvtke1_envelope_hex = String::from_utf8(bytes).expect("utf8");
        assert!(keyring.verify_and_restore(&bad_ct).is_err());

        // 4. Single hex flip in Composite Ed25519+ML-DSA-87 signature must fail verification
        let mut bad_sig = bundle;
        let mut sbytes = bad_sig.signed_manifest.signature_hex.into_bytes();
        sbytes[12] = if sbytes[12] == b'a' { b'b' } else { b'a' };
        bad_sig.signed_manifest.signature_hex = String::from_utf8(sbytes).expect("utf8");
        assert!(keyring.verify_and_restore(&bad_sig).is_err());

        // 5. Blocked InnvtOneCloudSaves destination cannot seal backups
        let mut blocked_prefs = prefs;
        blocked_prefs.backup_destination = SaveBackupDestination::InnvtOneCloudSaves;
        assert_eq!(
            keyring.seal_and_sign(&campaign, &blocked_prefs),
            Err(BackupConfigError::PaidGatewayComingSoon)
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
