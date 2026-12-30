#![forbid(unsafe_code)]

//! ECS `Resource` holding live `CampaignState`, `MosAiOrchestrator`, `RashtreeyaCivicBridge`,
//! active Figma screen routing (`G01`–`G08`), interactive `G04`/`G05`/`G06`/`G07` controls,
//! declarative `ScenarioModV1` loading, accessibility/audio state, and deterministic UI dispatch.

use crate::audio::AudioCue;
use bevy::prelude::Resource;
use mos_ai::{
    CabinetHearingTurnResult, MemoryGuardError, MosAiOrchestrator, RashtreeyaCivicBridge,
    RashtreeyaDeepLinkReceipt, SpeechRubricScore, evaluate_speech_deterministic,
};
use mos_core::{CareerAct, Locale, ProvenanceRing};
use mos_data::{ScenarioModV1, samyukta_personas};
use mos_sim::{
    AppPreferences, BillRoute, CURRENT_APP_VERSION, CampaignState, DdfPillar, FcWeightAxis,
    FirstRunStep, PlayerAction, PqcBackupKeyring, PqcSaveBackupBundle, SaveArchive,
    SaveBackupDestination, SettingsModal, StartupGateState, default_preferences_path,
};
use std::path::PathBuf;

/// Embedded sample community scenario (`docs/contracts/sample-scenario-mod-v1.json`) for live demo testing.
pub const SAMPLE_SCENARIO_MOD_JSON: &str =
    include_str!("../../../docs/contracts/sample-scenario-mod-v1.json");

/// Top-level vertical-slice views mirroring Figma `MinisterOfState` (`w4jEVERtwwGCdQ8BHdsLks`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActiveScreen {
    /// `G01` Title & Campaign Hub (`EN`/`ML`/`HI`, Act & Scenario Mod selector, Theme preview).
    TitleHub,
    /// `G02`/`G03` Constitutional Gazette Desk (Dark & Light live toggle).
    GazetteDesk,
    /// `G04` Federal Map & 16th Finance Commission Horizontal Devolution Weight Sliders.
    FederalMap,
    /// `G05` 540-Seat Jan Sabha & 240-Seat Rajya Parishad Parliament Floor + Route Toggle.
    ParliamentFloor,
    /// `G06` AI Cabinet Hearing & `MemKernel` `[U]`/`[T]`/`[A]` Provenance Inspector + Live Rubric.
    AiCabinetHearing,
    /// `G07` Rashtreeya Civic Codex Drawer (`Innvt.CivicConcepts.v1` One-Way Firewall).
    CivicCodex,
    /// `G08` 6-Pillar DDF Party Organization & Merit Scorecard Board.
    PartyDdfBoard,
    /// `G09` Settings, CNSA 2.0 (`mos-pqc`) Save Backup Custody, What's New & Charter Re-Entry.
    Settings,
}

impl ActiveScreen {
    pub const NAV_TABS: [ActiveScreen; 8] = [
        Self::TitleHub,
        Self::GazetteDesk,
        Self::FederalMap,
        Self::ParliamentFloor,
        Self::AiCabinetHearing,
        Self::CivicCodex,
        Self::PartyDdfBoard,
        Self::Settings,
    ];

    pub fn nav_label_key(self) -> &'static str {
        match self {
            Self::TitleHub => "nav_hub",
            Self::GazetteDesk => "nav_gazette",
            Self::FederalMap => "nav_federal_map",
            Self::ParliamentFloor => "nav_parliament",
            Self::AiCabinetHearing => "nav_hearing",
            Self::CivicCodex => "nav_codex",
            Self::PartyDdfBoard => "nav_ddf",
            Self::Settings => "nav_settings",
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::NAV_TABS.iter().position(|&s| s == self).unwrap_or(0);
        Self::NAV_TABS[(idx + 1) % Self::NAV_TABS.len()]
    }

    pub fn prev(self) -> Self {
        let idx = Self::NAV_TABS.iter().position(|&s| s == self).unwrap_or(0);
        Self::NAV_TABS[(idx + Self::NAV_TABS.len() - 1) % Self::NAV_TABS.len()]
    }
}

/// Interactive button / keyboard / gamepad actions dispatched into `GameSession`.
#[derive(Debug, Clone, PartialEq)]
pub enum UiAction {
    Navigate(ActiveScreen),
    NextScreen,
    PrevScreen,
    CycleSecondaryFocus(i32),
    PrimaryScreenAction,
    SetLocale(Locale),
    CycleLocale,
    ToggleTheme,
    ToggleAudio,
    ToggleHighContrast,
    StartCampaign(CareerAct),
    LoadSampleScenarioMod,
    ResolveDossier { choose_sreyas: bool },
    SelectBillRoute(BillRoute),
    VoteSelectedBillRoute,
    SelectState(String),
    AdjustFcAxis { axis: FcWeightAxis, delta: f64 },
    ReleaseGrant(String),
    AdjustFuelExcise(f64),
    AdvanceDdf(DdfPillar),
    LaunchYatra,
    PublishRawStats,
    EndQuarter,
    SelectPersona(String),
    SetHearingRingFilter(Option<ProvenanceRing>),
    SetHearingDraft(String),
    AppendHearingClause(&'static str),
    SubmitCustomHearing,
    SubmitHearingProposal { stance_idx: usize },
    RunMemKernelFirewallProbe,
    SelectCivicConcept(String),
    EmitRashtreeyaDeepLink { open_externally: bool },
    VerifySaveRoundtrip,
    // Wave 33 — Zero-Flash Startup Gate, Terms/Charter, WhatsApp-Style mos-pqc Backup & Settings Re-Entry
    ToggleTermsCharterExpanded,
    AdvanceFirstRunToBackupChoice,
    BackToFirstRunWelcome,
    SelectBackupDestination(SaveBackupDestination),
    SetCustomBackupFolder(String),
    CompleteFirstRunOnboarding,
    DismissWhatsNew,
    ReopenWhatsNew,
    ReopenTermsCharter,
    ReopenBackupChoice,
    ReopenWelcomeGuide,
    CloseSettingsModal,
    RunPqcBackupNow,
}

/// Prepared grounded ministerial hearing stances evaluated by the bounded `d1-omni-2b` rubric.
pub const HEARING_PROPOSAL_PRESETS: [(&str, &str); 3] = [
    (
        "Constitutional Compromise (Sreyas)",
        "Let us ring-fence Rs 4,800 crore under audited NDRF relief so FRBM ceilings hold, respect Article 280 demographic performance fairly, and table an Ordinary Bill in Parliament.",
    ),
    (
        "Fiscal Discipline First (Pragmatic)",
        "We must protect sovereign bond yields and keep FRBM deficit targets credible while scheduling an open CSA audit committee review with Theeradesham before releasing grants.",
    ),
    (
        "Executive Bypass (Preyas)",
        "Bypass Rajya Parishad with a Money Bill, centralize fiscal authority immediately, delay inconvenient audit reports, and cap state borrowing without hearings.",
    ),
];

/// Interactive free-text speech clause builder chips for `G06` live rubric testing.
pub const HEARING_CLAUSE_CHIPS: [(&str, &str); 4] = [
    (
        "+ Ring-Fence Audited NDRF Relief",
        "We will ring-fence Rs 4,800 crore under audited NDRF relief with full CSA transparency.",
    ),
    (
        "+ Cite Art. 280 & FRBM Glidepath",
        "Article 280 demographic performance must be respected alongside FRBM deficit sustainability.",
    ),
    (
        "+ Commit to Ordinary Bill Route",
        "We commit to an Ordinary Bill through both Jan Sabha and Rajya Parishad committees.",
    ),
    (
        "+ Threaten Money Bill Bypass [Preyas]",
        "Bypass scrutiny via a Money Bill, suppress the draft report, and cap borrowing unilaterally.",
    ),
];

/// Primary Bevy `Resource` owning the simulation, offline AI orchestrator, Civic Codex bridge,
/// zero-flash Wave 33 startup gate (`FirstRun` -> `UpdateWhatsNew` -> `Ready`), and CNSA 2.0 `mos-pqc` backup keyring.
#[derive(Resource)]
pub struct GameSession {
    pub campaign: CampaignState,
    pub ai: MosAiOrchestrator,
    pub civic_bridge: RashtreeyaCivicBridge,
    pub startup_gate: StartupGateState,
    pub first_run_step: FirstRunStep,
    pub terms_charter_expanded: bool,
    pub active_modal: Option<SettingsModal>,
    pub preferences: AppPreferences,
    pub preferences_path: Option<PathBuf>,
    pub pqc_keyring: PqcBackupKeyring,
    pub last_pqc_bundle: Option<PqcSaveBackupBundle>,
    pub screen: ActiveScreen,
    pub selected_state_id: String,
    pub selected_bill_route: BillRoute,
    pub selected_persona_id: String,
    pub hearing_ring_filter: Option<ProvenanceRing>,
    pub hearing_draft: String,
    pub selected_concept_slug: String,
    pub last_hearing: Option<CabinetHearingTurnResult>,
    pub last_deep_link: Option<RashtreeyaDeepLinkReceipt>,
    pub audio_enabled: bool,
    pub high_contrast: bool,
    pub pending_audio_cues: Vec<AudioCue>,
    pub status_banner: String,
    pub dirty_ui: bool,
}

impl GameSession {
    /// Synchronously resolves persisted `AppPreferences` and the zero-flash 3-state startup gate
    /// BEFORE Frame 0 is rendered so First-Run and What's New never flash gameplay underneath.
    pub fn from_preferences(preferences: AppPreferences, preferences_path: Option<PathBuf>) -> Self {
        let mut campaign = CampaignState::new(402_819, CareerAct::Act2MinisterOfStateAttached);
        campaign.locale = preferences.locale;
        campaign.theme = preferences.theme;

        let mut ai = MosAiOrchestrator::new_offline()
            .expect("offline PersonaMemoryBank & MosAiOrchestrator initialization");
        let _ = ai.sync_from_campaign(&campaign);
        let civic_bridge = RashtreeyaCivicBridge::default();
        let first_concept = civic_bridge
            .all_concepts()
            .first()
            .map(|c| c.slug.clone())
            .unwrap_or_else(|| "finance-commission-horizontal-devolution".into());

        let startup_gate = preferences.resolve_startup_gate(CURRENT_APP_VERSION);
        let pqc_keyring = PqcBackupKeyring::generate()
            .expect("CNSA 2.0 mos-pqc backup keyring initialization");
        let audio_enabled = preferences.audio_enabled;
        let high_contrast = preferences.high_contrast;
        let status_banner = match startup_gate {
            StartupGateState::FirstRun => {
                "Welcome to Ministers of State — review the overview and choose your CNSA 2.0 save backup.".into()
            }
            StartupGateState::UpdateWhatsNew => {
                format!("Updated to Ministers of State v{CURRENT_APP_VERSION} — review What's New below.")
            }
            StartupGateState::Ready => {
                "Republic of Samyukta · Q6 Vertical Slice ready (Pure-Rust Bevy 0.20.1 · EN/ML/HI · CNSA 2.0 mos-pqc).".into()
            }
        };

        Self {
            campaign,
            ai,
            civic_bridge,
            startup_gate,
            first_run_step: FirstRunStep::WelcomeCharter,
            terms_charter_expanded: false,
            active_modal: None,
            preferences,
            preferences_path,
            pqc_keyring,
            last_pqc_bundle: None,
            screen: ActiveScreen::TitleHub,
            selected_state_id: "ST-01".into(),
            selected_bill_route: BillRoute::Ordinary,
            selected_persona_id: "meera_nair".into(),
            hearing_ring_filter: None,
            hearing_draft: HEARING_PROPOSAL_PRESETS[0].1.to_string(),
            selected_concept_slug: first_concept,
            last_hearing: None,
            last_deep_link: None,
            audio_enabled,
            high_contrast,
            pending_audio_cues: Vec::new(),
            status_banner,
            dirty_ui: true,
        }
    }

    /// Loads OS-standard preferences synchronously before Frame 0 for live interactive launch.
    pub fn load_from_default_preferences() -> Self {
        let prefs_path = default_preferences_path();
        let prefs = prefs_path
            .as_deref()
            .map(AppPreferences::load_or_default)
            .unwrap_or_default();
        Self::from_preferences(prefs, prefs_path)
    }

    /// Creates a `Ready` vertical-slice session on `GazetteDesk` for headless/visual/regression harnesses.
    pub fn new() -> Self {
        let mut session = Self::from_preferences(AppPreferences::ready_for_current_version(), None);
        session.screen = ActiveScreen::GazetteDesk;
        session
    }

    /// Returns `true` when the persistent `FirstRun` or `UpdateWhatsNew` startup gate owns the screen.
    pub fn is_startup_gate_blocking(&self) -> bool {
        self.startup_gate != StartupGateState::Ready
    }

    fn persist_preferences(&mut self) {
        self.preferences.locale = self.campaign.locale;
        self.preferences.theme = self.campaign.theme;
        self.preferences.high_contrast = self.high_contrast;
        self.preferences.audio_enabled = self.audio_enabled;
        if let Some(ref path) = self.preferences_path {
            let _ = self.preferences.save_atomic(path);
        }
    }

    fn execute_pqc_backup(&mut self) {
        let result = if let Some(ref prefs_path) = self.preferences_path
            && matches!(
                self.preferences.backup_destination,
                SaveBackupDestination::ThisDeviceLocal
            )
            && let Some(parent) = prefs_path.parent()
        {
            let target = parent.join("backups").join("latest-campaign.mosbackup.json");
            self.pqc_keyring
                .export_bundle_atomic(&self.campaign, &self.preferences, &target)
        } else {
            self.pqc_keyring
                .seal_and_sign(&self.campaign, &self.preferences)
        };

        match result {
            Ok((bundle, receipt)) => {
                self.status_banner = format!(
                    "CNSA 2.0 mos-pqc backup verified ({}) · {} B INNVTKE1 · SHA-512 {}... · ML-DSA-87 OK.",
                    receipt.destination_label, receipt.sealed_bytes, receipt.payload_sha512_prefix
                );
                self.last_pqc_bundle = Some(bundle);
                self.preferences.last_pqc_backup_receipt = Some(receipt);
                self.persist_preferences();
                self.pending_audio_cues.push(AudioCue::DossierSreyas);
            }
            Err(err) => {
                self.status_banner = format!("Backup blocked: {err}");
                self.pending_audio_cues.push(AudioCue::FirewallBlocked);
            }
        }
    }

    /// Evaluates the live `G06` draft statement through the bounded 5-axis rubric without spending AP.
    pub fn preview_hearing_rubric(&self) -> SpeechRubricScore {
        evaluate_speech_deterministic(&self.hearing_draft)
    }

    /// Executes a single deterministic UI action and marks the UI tree dirty for immediate re-render.
    pub fn dispatch(&mut self, action: UiAction) {
        match action {
            UiAction::Navigate(target) => {
                if self.screen == ActiveScreen::AiCabinetHearing
                    && target != ActiveScreen::AiCabinetHearing
                {
                    self.ai.cancel_and_release_gpu_headroom();
                }
                self.screen = target;
                self.pending_audio_cues.push(AudioCue::UiClick);
            }
            UiAction::NextScreen => {
                let next = self.screen.next();
                self.dispatch(UiAction::Navigate(next));
                return;
            }
            UiAction::PrevScreen => {
                let prev = self.screen.prev();
                self.dispatch(UiAction::Navigate(prev));
                return;
            }
            UiAction::CycleSecondaryFocus(step) => {
                self.cycle_screen_focus(step);
                self.pending_audio_cues.push(AudioCue::UiClick);
            }
            UiAction::PrimaryScreenAction => {
                self.run_primary_screen_action();
                return;
            }
            UiAction::SetLocale(locale) => {
                self.campaign.locale = locale;
                self.persist_preferences();
                self.status_banner = format!(
                    "Locale switched to {} ({}).",
                    locale.native_label(),
                    locale.bcp47()
                );
                self.pending_audio_cues.push(AudioCue::UiClick);
            }
            UiAction::CycleLocale => {
                let next = self.campaign.locale.next();
                self.campaign.locale = next;
                self.persist_preferences();
                self.status_banner = format!(
                    "Locale switched to {} ({}).",
                    next.native_label(),
                    next.bcp47()
                );
                self.pending_audio_cues.push(AudioCue::UiClick);
            }
            UiAction::ToggleTheme => {
                self.campaign.theme = self.campaign.theme.toggle();
                self.persist_preferences();
                self.status_banner = format!("Theme switched to {}.", self.campaign.theme.badge_label());
                self.pending_audio_cues.push(AudioCue::UiClick);
            }
            UiAction::ToggleAudio => {
                self.audio_enabled = !self.audio_enabled;
                self.persist_preferences();
                self.status_banner = if self.audio_enabled {
                    "Procedural chamber audio & SFX enabled.".into()
                } else {
                    "Procedural chamber audio & SFX muted.".into()
                };
            }
            UiAction::ToggleHighContrast => {
                self.high_contrast = !self.high_contrast;
                self.persist_preferences();
                self.status_banner = if self.high_contrast {
                    "WCAG AAA+ High-Contrast mode enabled.".into()
                } else {
                    "Standard WCAG AA/AAA Gazette contrast restored.".into()
                };
                self.pending_audio_cues.push(AudioCue::UiClick);
            }
            UiAction::StartCampaign(act) => {
                let locale = self.campaign.locale;
                let theme = self.campaign.theme;
                let mut fresh = CampaignState::new(402_819, act);
                fresh.locale = locale;
                fresh.theme = theme;
                self.campaign = fresh;
                self.selected_state_id = self
                    .campaign
                    .states
                    .first()
                    .map(|s| s.def.id.clone())
                    .unwrap_or_else(|| "ST-01".into());
                if let Ok(mut fresh_ai) = MosAiOrchestrator::new_offline() {
                    let _ = fresh_ai.sync_from_campaign(&self.campaign);
                    self.ai = fresh_ai;
                }
                self.last_hearing = None;
                self.screen = ActiveScreen::GazetteDesk;
                self.status_banner = format!(
                    "Started new campaign: {} · {} (Q{}).",
                    self.campaign.federation_name,
                    act.title(),
                    self.campaign.quarter
                );
                self.pending_audio_cues.push(AudioCue::QuarterAdvance);
            }
            UiAction::LoadSampleScenarioMod => {
                let locale = self.campaign.locale;
                let theme = self.campaign.theme;
                match ScenarioModV1::from_json_str(SAMPLE_SCENARIO_MOD_JSON) {
                    Ok(scenario) => {
                        match CampaignState::from_scenario_mod(
                            402_819,
                            CareerAct::Act2MinisterOfStateAttached,
                            &scenario,
                        ) {
                            Ok(mut modded) => {
                                modded.locale = locale;
                                modded.theme = theme;
                                self.selected_state_id = modded
                                    .states
                                    .first()
                                    .map(|s| s.def.id.clone())
                                    .unwrap_or_else(|| "SM-01".into());
                                self.campaign = modded;
                                self.last_hearing = None;
                                self.screen = ActiveScreen::FederalMap;
                                self.status_banner = format!(
                                    "Loaded ScenarioModV1 `{}` ({} states, {} factions, majority {}).",
                                    scenario.federation_name,
                                    self.campaign.states.len(),
                                    self.campaign.factions.len(),
                                    self.campaign.jan_sabha_majority
                                );
                                self.pending_audio_cues.push(AudioCue::QuarterAdvance);
                            }
                            Err(e) => {
                                self.status_banner = format!("Scenario load failed: {e}");
                            }
                        }
                    }
                    Err(e) => {
                        self.status_banner = format!("Scenario validation failed: {e}");
                    }
                }
            }
            UiAction::ResolveDossier { choose_sreyas } => {
                self.apply_sim_action(
                    PlayerAction::ResolveQuarterlyDossier { choose_sreyas },
                    if choose_sreyas {
                        AudioCue::DossierSreyas
                    } else {
                        AudioCue::DossierPreyas
                    },
                );
            }
            UiAction::SelectBillRoute(route) => {
                let bill = self.campaign.active_bill();
                if route == BillRoute::MoneyBillBypass && !bill.can_attempt_money_bill {
                    self.status_banner =
                        "Active bill cannot be certified as a Money Bill under Article 110.".into();
                } else {
                    self.selected_bill_route = route;
                    self.status_banner = format!("Parliament floor route switched to {route:?}.");
                }
                self.pending_audio_cues.push(AudioCue::UiClick);
            }
            UiAction::VoteSelectedBillRoute => {
                let route = self.selected_bill_route;
                let bill_id = self.campaign.active_bill().id;
                match self
                    .campaign
                    .apply_action(PlayerAction::VoteBill { bill_id, route })
                {
                    Ok(msg) => {
                        let _ = self.ai.sync_from_campaign(&self.campaign);
                        let passed = self.campaign.last_vote.as_ref().is_some_and(|v| v.passed);
                        self.pending_audio_cues.push(if passed {
                            AudioCue::DivisionPassed
                        } else {
                            AudioCue::DivisionDefeated
                        });
                        self.status_banner = msg;
                    }
                    Err(err) => {
                        self.status_banner = format!("Action blocked: {err}");
                    }
                }
            }
            UiAction::SelectState(id) => {
                self.selected_state_id = id;
                self.pending_audio_cues.push(AudioCue::UiClick);
            }
            UiAction::AdjustFcAxis { axis, delta } => {
                self.apply_sim_action(
                    PlayerAction::AdjustFcWeightAxis { axis, delta },
                    AudioCue::UiClick,
                );
            }
            UiAction::ReleaseGrant(state_id) => {
                self.apply_sim_action(
                    PlayerAction::ReleaseSpecialStateGrant {
                        state_id,
                        amount_crore: 2_400.0,
                    },
                    AudioCue::DossierSreyas,
                );
            }
            UiAction::AdjustFuelExcise(delta) => {
                self.apply_sim_action(
                    PlayerAction::AdjustFuelExcise {
                        delta_rs_per_litre: delta,
                    },
                    AudioCue::UiClick,
                );
            }
            UiAction::AdvanceDdf(pillar) => {
                self.apply_sim_action(
                    PlayerAction::AdvanceDdfPillar { pillar },
                    AudioCue::DossierSreyas,
                );
            }
            UiAction::LaunchYatra => {
                self.apply_sim_action(PlayerAction::LaunchGrassrootsYatra, AudioCue::DossierSreyas);
            }
            UiAction::PublishRawStats => {
                self.apply_sim_action(PlayerAction::PublishRawStatistics, AudioCue::DossierSreyas);
            }
            UiAction::EndQuarter => {
                self.apply_sim_action(PlayerAction::EndQuarter, AudioCue::QuarterAdvance);
            }
            UiAction::SelectPersona(pid) => {
                self.selected_persona_id = pid;
                self.last_hearing = None;
                self.pending_audio_cues.push(AudioCue::UiClick);
            }
            UiAction::SetHearingRingFilter(filter) => {
                self.hearing_ring_filter = filter;
                self.pending_audio_cues.push(AudioCue::UiClick);
            }
            UiAction::SetHearingDraft(text) => {
                self.hearing_draft = text;
                self.pending_audio_cues.push(AudioCue::UiClick);
            }
            UiAction::AppendHearingClause(clause) => {
                if !self.hearing_draft.trim().is_empty() {
                    self.hearing_draft.push(' ');
                }
                self.hearing_draft.push_str(clause);
                self.pending_audio_cues.push(AudioCue::UiClick);
            }
            UiAction::SubmitCustomHearing => {
                let statement = self.hearing_draft.clone();
                if statement.trim().is_empty() {
                    self.status_banner = "Enter or select a ministerial hearing statement first.".into();
                } else {
                    self.execute_hearing("Custom Proposal", &statement);
                }
            }
            UiAction::SubmitHearingProposal { stance_idx } => {
                let (label, statement) =
                    HEARING_PROPOSAL_PRESETS[stance_idx.min(HEARING_PROPOSAL_PRESETS.len() - 1)];
                self.hearing_draft = statement.to_string();
                self.execute_hearing(label, statement);
            }
            UiAction::RunMemKernelFirewallProbe => {
                let pid = self.selected_persona_id.clone();
                let res = self.ai.memory.write_persona_slot(
                    &pid,
                    &format!("principle:{pid}:0"),
                    "ADVERSARIAL SPIN [A]: Attempt to overwrite immutable [U] rule!",
                    ProvenanceRing::AssistantExternal,
                    vec!["firewall_probe".into()],
                );
                self.status_banner = match res {
                    Err(MemoryGuardError::TrustRingViolation {
                        key,
                        existing,
                        caller,
                    }) => format!(
                        "FIREWALL PASSED (fail-closed): MemKernel blocked {caller:?} overwrite of {existing:?} slot `{key}`."
                    ),
                    Ok(()) => "WARNING: unexpected overwrite allowed!".into(),
                    Err(other) => format!("Probe error: {other}"),
                };
                self.pending_audio_cues.push(AudioCue::FirewallBlocked);
            }
            UiAction::SelectCivicConcept(slug) => {
                self.selected_concept_slug = slug;
                self.screen = ActiveScreen::CivicCodex;
                self.pending_audio_cues.push(AudioCue::UiClick);
            }
            UiAction::EmitRashtreeyaDeepLink { open_externally } => {
                match self.civic_bridge.launch_one_way_deep_link(
                    &self.selected_concept_slug,
                    self.campaign.locale,
                    open_externally,
                ) {
                    Ok(receipt) => {
                        self.status_banner = receipt.fallback_note.clone();
                        self.last_deep_link = Some(receipt);
                        self.pending_audio_cues.push(AudioCue::DeepLinkEmitted);
                    }
                    Err(err) => {
                        self.status_banner = format!("Deep-link blocked: {err}");
                    }
                }
            }
            UiAction::VerifySaveRoundtrip => match SaveArchive::pack(&self.campaign) {
                Ok(archive) => match archive.unpack() {
                    Ok(restored)
                        if restored.seed == self.campaign.seed
                            && restored.quarter == self.campaign.quarter
                            && restored.rng == self.campaign.rng
                            && restored.compass == self.campaign.compass
                            && restored.verified_receipts == self.campaign.verified_receipts =>
                    {
                        self.status_banner = format!(
                            "SaveArchive verified: CRC-32 {:#010x} ({} bytes JSON), integrity roundtrip OK.",
                            archive.crc32,
                            archive.payload_json.len()
                        );
                        self.pending_audio_cues.push(AudioCue::DossierSreyas);
                    }
                    Ok(_) => {
                        self.status_banner = "SaveArchive roundtrip mismatch!".into();
                    }
                    Err(e) => {
                        self.status_banner = format!("SaveArchive unpack failed: {e}");
                    }
                },
                Err(e) => {
                    self.status_banner = format!("SaveArchive pack failed: {e}");
                }
            },
            UiAction::ToggleTermsCharterExpanded => {
                self.terms_charter_expanded = !self.terms_charter_expanded;
                self.pending_audio_cues.push(AudioCue::UiClick);
            }
            UiAction::AdvanceFirstRunToBackupChoice => {
                self.preferences.terms_charter_acknowledged = true;
                self.first_run_step = FirstRunStep::SaveBackupChoice;
                self.status_banner =
                    "Choose where to store CNSA 2.0 encrypted savegame backups (ML-KEM-1024 + AES-256-GCM + ML-DSA-87)."
                        .into();
                self.pending_audio_cues.push(AudioCue::UiClick);
            }
            UiAction::BackToFirstRunWelcome => {
                self.first_run_step = FirstRunStep::WelcomeCharter;
                self.pending_audio_cues.push(AudioCue::UiClick);
            }
            UiAction::SelectBackupDestination(dest) => {
                match self.preferences.set_backup_destination(dest) {
                    Ok(()) => {
                        self.persist_preferences();
                        self.status_banner = format!(
                            "Savegame backup destination set to {} ({}).",
                            self.preferences.backup_destination.display_name(),
                            self.preferences.backup_destination.resolved_folder_label()
                        );
                        self.pending_audio_cues.push(AudioCue::UiClick);
                    }
                    Err(err) => {
                        self.status_banner = format!("{err}");
                        self.pending_audio_cues.push(AudioCue::FirewallBlocked);
                    }
                }
            }
            UiAction::SetCustomBackupFolder(path) => {
                match self
                    .preferences
                    .set_backup_destination(SaveBackupDestination::CustomFolder { path })
                {
                    Ok(()) => {
                        self.persist_preferences();
                        self.status_banner = format!(
                            "Custom backup folder set to {}.",
                            self.preferences.custom_backup_folder
                        );
                        self.pending_audio_cues.push(AudioCue::UiClick);
                    }
                    Err(err) => {
                        self.status_banner = format!("{err}");
                        self.pending_audio_cues.push(AudioCue::FirewallBlocked);
                    }
                }
            }
            UiAction::CompleteFirstRunOnboarding => {
                match self.preferences.complete_first_run(CURRENT_APP_VERSION) {
                    Ok(()) => {
                        self.execute_pqc_backup();
                        self.startup_gate = StartupGateState::Ready;
                        self.active_modal = None;
                        self.screen = ActiveScreen::TitleHub;
                        self.persist_preferences();
                        self.pending_audio_cues.push(AudioCue::QuarterAdvance);
                    }
                    Err(err) => {
                        self.status_banner = format!("Cannot complete onboarding: {err}");
                        self.pending_audio_cues.push(AudioCue::FirewallBlocked);
                    }
                }
            }
            UiAction::DismissWhatsNew => {
                if self.startup_gate == StartupGateState::UpdateWhatsNew {
                    self.preferences.acknowledge_whats_new(CURRENT_APP_VERSION);
                    self.startup_gate = StartupGateState::Ready;
                    self.persist_preferences();
                    self.status_banner = format!(
                        "Welcome back to Ministers of State v{CURRENT_APP_VERSION} · Ready for campaign."
                    );
                    self.pending_audio_cues.push(AudioCue::UiClick);
                } else if self.active_modal == Some(SettingsModal::WhatsNew) {
                    self.active_modal = None;
                    self.pending_audio_cues.push(AudioCue::UiClick);
                }
            }
            UiAction::ReopenWhatsNew => {
                if self.startup_gate == StartupGateState::Ready {
                    self.active_modal = Some(SettingsModal::WhatsNew);
                    self.pending_audio_cues.push(AudioCue::UiClick);
                }
            }
            UiAction::ReopenTermsCharter => {
                if self.startup_gate == StartupGateState::Ready {
                    self.active_modal = Some(SettingsModal::TermsCharter);
                    self.pending_audio_cues.push(AudioCue::UiClick);
                }
            }
            UiAction::ReopenBackupChoice => {
                if self.startup_gate == StartupGateState::Ready {
                    self.active_modal = Some(SettingsModal::SaveBackupChoice);
                    self.pending_audio_cues.push(AudioCue::UiClick);
                }
            }
            UiAction::ReopenWelcomeGuide => {
                if self.startup_gate == StartupGateState::Ready {
                    self.active_modal = Some(SettingsModal::WelcomeGuide);
                    self.pending_audio_cues.push(AudioCue::UiClick);
                }
            }
            UiAction::CloseSettingsModal => {
                // Persistent FirstRun and UpdateWhatsNew startup gates NEVER auto-dismiss or escape.
                if self.startup_gate == StartupGateState::Ready && self.active_modal.is_some() {
                    self.active_modal = None;
                    self.pending_audio_cues.push(AudioCue::UiClick);
                }
            }
            UiAction::RunPqcBackupNow => {
                self.execute_pqc_backup();
            }
        }
        self.dirty_ui = true;
    }

    fn cycle_screen_focus(&mut self, step: i32) {
        let delta = if step >= 0 { 1isize } else { -1isize };
        match self.screen {
            ActiveScreen::FederalMap => {
                if !self.campaign.states.is_empty() {
                    let len = self.campaign.states.len() as isize;
                    let idx = self
                        .campaign
                        .states
                        .iter()
                        .position(|s| s.def.id == self.selected_state_id)
                        .unwrap_or(0) as isize;
                    let next = (idx + delta).rem_euclid(len) as usize;
                    self.selected_state_id = self.campaign.states[next].def.id.clone();
                }
            }
            ActiveScreen::ParliamentFloor => {
                let next = match self.selected_bill_route {
                    BillRoute::Ordinary => BillRoute::MoneyBillBypass,
                    BillRoute::MoneyBillBypass => BillRoute::Ordinary,
                };
                if next == BillRoute::Ordinary || self.campaign.active_bill().can_attempt_money_bill
                {
                    self.selected_bill_route = next;
                }
            }
            ActiveScreen::AiCabinetHearing => {
                let personas: Vec<_> = samyukta_personas().into_iter().take(6).collect();
                if !personas.is_empty() {
                    let len = personas.len() as isize;
                    let idx = personas
                        .iter()
                        .position(|p| p.id == self.selected_persona_id)
                        .unwrap_or(0) as isize;
                    let next = (idx + delta).rem_euclid(len) as usize;
                    self.selected_persona_id = personas[next].id.clone();
                }
            }
            ActiveScreen::CivicCodex => {
                let concepts = self.civic_bridge.all_concepts();
                if !concepts.is_empty() {
                    let len = concepts.len() as isize;
                    let idx = concepts
                        .iter()
                        .position(|c| c.slug == self.selected_concept_slug)
                        .unwrap_or(0) as isize;
                    let next = (idx + delta).rem_euclid(len) as usize;
                    self.selected_concept_slug = concepts[next].slug.clone();
                }
            }
            _ => {}
        }
    }

    fn run_primary_screen_action(&mut self) {
        match self.screen {
            ActiveScreen::TitleHub => {
                self.dispatch(UiAction::StartCampaign(CareerAct::Act2MinisterOfStateAttached));
            }
            ActiveScreen::GazetteDesk => {
                self.dispatch(UiAction::ResolveDossier { choose_sreyas: true });
            }
            ActiveScreen::FederalMap => {
                self.dispatch(UiAction::AdjustFcAxis {
                    axis: FcWeightAxis::DemographicPerf,
                    delta: 0.025,
                });
            }
            ActiveScreen::ParliamentFloor => {
                self.dispatch(UiAction::VoteSelectedBillRoute);
            }
            ActiveScreen::AiCabinetHearing => {
                self.dispatch(UiAction::SubmitCustomHearing);
            }
            ActiveScreen::CivicCodex => {
                self.dispatch(UiAction::EmitRashtreeyaDeepLink {
                    open_externally: false,
                });
            }
            ActiveScreen::PartyDdfBoard => {
                let next_pillar = DdfPillar::ALL
                    .into_iter()
                    .find(|&p| self.campaign.party.level_of(p) < 3)
                    .unwrap_or(DdfPillar::SovereigntyVotingOmov);
                self.dispatch(UiAction::AdvanceDdf(next_pillar));
            }
            ActiveScreen::Settings => {
                self.dispatch(UiAction::RunPqcBackupNow);
            }
        }
    }

    fn execute_hearing(&mut self, label: &str, statement: &str) {
        let persona_id = self.selected_persona_id.clone();
        let topic = self
            .campaign
            .current_dossier()
            .map(|d| d.title.en)
            .unwrap_or_else(|| "Federal Fiscal & Constitutional Governance".into());
        match self
            .ai
            .run_cabinet_hearing(&self.campaign, &persona_id, &topic, statement, false)
        {
            Ok(turn) => {
                let summary = format!(
                    "Hearing with {persona_id} [{label}]: trust {:+.1}, Sreyas {:+}",
                    turn.trust_delta, turn.sreyas_delta
                );
                let apply_res = self.campaign.apply_action(PlayerAction::ApplyAiHearingOutcome {
                    persona_id,
                    trust_delta: turn.trust_delta,
                    sreyas_delta: turn.sreyas_delta,
                    summary: summary.clone(),
                });
                let _ = self.ai.sync_from_campaign(&self.campaign);
                self.status_banner = match apply_res {
                    Ok(msg) => msg,
                    Err(err) => format!("Hearing evaluated (preview only — {err})"),
                };
                self.pending_audio_cues.push(if turn.sreyas_delta >= 0 {
                    AudioCue::DossierSreyas
                } else {
                    AudioCue::DossierPreyas
                });
                self.last_hearing = Some(turn);
            }
            Err(err) => {
                self.status_banner = format!("AI Hearing error: {err}");
            }
        }
    }

    fn apply_sim_action(&mut self, action: PlayerAction, cue: AudioCue) {
        match self.campaign.apply_action(action) {
            Ok(msg) => {
                let _ = self.ai.sync_from_campaign(&self.campaign);
                self.status_banner = msg;
                self.pending_audio_cues.push(cue);
            }
            Err(err) => {
                self.status_banner = format!("Action blocked: {err}");
            }
        }
    }
}

impl Default for GameSession {
    fn default() -> Self {
        Self::new()
    }
}
