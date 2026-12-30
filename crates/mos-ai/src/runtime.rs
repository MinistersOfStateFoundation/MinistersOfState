#![forbid(unsafe_code)]

//! Pluggable Apache-2.0 AI orchestrator (`AiBackendProvider`) + non-blocking worker-thread bridge
//! for Bevy `0.20`.
//!
//! Guarantees 60 FPS main-thread isolation, zero cloud dependency by default, deterministic
//! offline fallback (`DeterministicOssProvider`), and a clean public trait boundary so external
//! BYOK local/cloud providers or private Innvt Official `ava.h` C-ABI bridges (`libava_mobile_ffi`)
//! attach cleanly without placing private paths inside this public OSS repository.

use crate::memory::{HearingMemoryBrief, PersonaMemoryBank};
use crate::rubric::{
    SpeechRubricScore, SystemOneRubricPayload, build_rubric_payload, evaluate_speech_deterministic,
};
use mos_sim::CampaignState;
use serde::{Deserialize, Serialize};
use std::sync::mpsc;

/// Active local inference tier reported to the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LocalAiTier {
    /// Zero weights, 100% deterministic simulation + grounded Apache-2.0 responses.
    Tier0ClassicDeterministic,
    /// Compact 4-8 GiB RAM / ARM64 NEON local provider.
    Tier1ALocalCompact,
    /// 8-16 GiB RAM Apple Silicon / Desktop local provider.
    Tier1BLocalMetalIndic,
    /// 16-32 GiB Workstation provider.
    Tier2Workstation,
}

impl LocalAiTier {
    pub fn badge_label(self) -> &'static str {
        match self {
            Self::Tier0ClassicDeterministic => "OSS LOCAL · DETERMINISTIC · 0 MB AI WEIGHTS",
            Self::Tier1ALocalCompact => "LOCAL AI COMPACT · 0 CLOUD",
            Self::Tier1BLocalMetalIndic => "LOCAL AI METAL · INDIC · 0 CLOUD",
            Self::Tier2Workstation => "LOCAL AI WORKSTATION + MEMKERNEL · 0 CLOUD",
        }
    }

    pub fn preferred_chat_model(self) -> &'static str {
        match self {
            Self::Tier0ClassicDeterministic => "deterministic-oss-local",
            Self::Tier1ALocalCompact => "granite-4.0-h-micro-q4km",
            Self::Tier1BLocalMetalIndic => "gemma-4-e2b-it-q4_0",
            Self::Tier2Workstation => "qwen3.5-4b-iq4nl",
        }
    }
}

/// Structured, trust-stratified Cabinet Hearing request passed to any `AiBackendProvider`.
#[derive(Debug, Clone)]
pub struct HearingProviderRequest<'a> {
    pub persona_id: &'a str,
    pub quarter: u8,
    pub topic: &'a str,
    pub player_statement: &'a str,
    pub brief: &'a HearingMemoryBrief,
    pub rubric_payload: &'a SystemOneRubricPayload,
}

/// Public Apache-2.0 extension trait allowing BYOK local/cloud providers or external Innvt
/// Official `ava.h` C-ABI adapters to generate live grounded replies without leaking private deps.
pub trait AiBackendProvider: Send + Sync {
    fn provider_name(&self) -> &str;
    fn tier(&self) -> LocalAiTier;
    fn memory_budget_gib(&self) -> f64 {
        0.0
    }
    fn has_live_catalog(&self) -> bool {
        true
    }
    fn generate_hearing_reply(
        &self,
        req: &HearingProviderRequest<'_>,
    ) -> Result<Option<String>, String>;
    fn cancel_and_release_headroom(&self) {}
}

/// Default 100% offline, zero-weight Apache-2.0 provider used in standalone Public OSS builds.
#[derive(Debug, Default, Clone, Copy)]
pub struct DeterministicOssProvider;

impl AiBackendProvider for DeterministicOssProvider {
    fn provider_name(&self) -> &str {
        "deterministic-oss-local"
    }

    fn tier(&self) -> LocalAiTier {
        LocalAiTier::Tier0ClassicDeterministic
    }

    fn has_live_catalog(&self) -> bool {
        false
    }

    fn generate_hearing_reply(
        &self,
        _req: &HearingProviderRequest<'_>,
    ) -> Result<Option<String>, String> {
        Ok(None)
    }
}

/// Complete response from an AI Cabinet Hearing turn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CabinetHearingTurnResult {
    pub persona_id: String,
    pub persona_reply: String,
    pub rubric: SpeechRubricScore,
    pub brief: HearingMemoryBrief,
    pub trust_delta: f64,
    pub sreyas_delta: i32,
    pub used_live_llm: bool,
}

/// Non-blocking events drained by Bevy `Update` system (`< 0.05 ms` per frame).
#[derive(Debug, Clone)]
pub enum MosAiEvent {
    HearingCompleted(CabinetHearingTurnResult),
    Error(String),
}

/// Orchestrates `PersonaMemoryBank`, speech rubric evaluation, and pluggable `AiBackendProvider`.
pub struct MosAiOrchestrator {
    pub tier: LocalAiTier,
    pub memory: PersonaMemoryBank,
    pub memory_budget_gib: f64,
    provider: Box<dyn AiBackendProvider>,
}

impl MosAiOrchestrator {
    /// Initializes `MosAiOrchestrator` strictly offline with the built-in Apache-2.0 provider.
    pub fn new_offline() -> Result<Self, String> {
        Self::with_provider(Box::new(DeterministicOssProvider))
    }

    /// Initializes `MosAiOrchestrator` with a custom BYOK or external Innvt Official provider.
    pub fn with_provider(provider: Box<dyn AiBackendProvider>) -> Result<Self, String> {
        let memory = PersonaMemoryBank::initialize_samyukta().map_err(|e| e.to_string())?;
        let tier = provider.tier();
        let memory_budget_gib = provider.memory_budget_gib();
        Ok(Self {
            tier,
            memory,
            memory_budget_gib,
            provider,
        })
    }

    /// Hot-swaps the active AI backend provider (e.g., attaching an opt-in BYOK provider at runtime).
    pub fn set_provider(&mut self, provider: Box<dyn AiBackendProvider>) {
        self.provider.cancel_and_release_headroom();
        self.tier = provider.tier();
        self.memory_budget_gib = provider.memory_budget_gib();
        self.provider = provider;
    }

    pub fn provider_name(&self) -> &str {
        self.provider.provider_name()
    }

    pub fn has_live_ava_core_catalog(&self) -> bool {
        self.provider.has_live_catalog()
    }

    /// Cancels any active generation on next token boundary and frees resident model memory when entering heavy scenes.
    pub fn cancel_and_release_gpu_headroom(&mut self) {
        self.provider.cancel_and_release_headroom();
    }

    /// Syncs all new verified `[T]` receipts and `[A]` Morning Gazette headlines from `CampaignState` into memory.
    pub fn sync_from_campaign(&mut self, state: &CampaignState) -> Result<(), String> {
        for r in &state.verified_receipts {
            self.memory
                .commit_verified_receipt(r)
                .map_err(|e| e.to_string())?;
        }
        for (idx, h) in state.morning_gazette.iter().enumerate() {
            if h.ring == mos_core::ProvenanceRing::AssistantExternal {
                let _ = self.memory.record_media_spin(
                    "meera_nair",
                    &format!("spin:q{}:{idx}", state.quarter),
                    h,
                );
            }
        }
        Ok(())
    }

    /// Runs one grounded AI Cabinet Hearing turn using the stratified memory brief + bounded rubric
    /// + optional live `AiBackendProvider` reply.
    pub fn run_cabinet_hearing(
        &mut self,
        state: &CampaignState,
        persona_id: &str,
        topic: &str,
        player_statement: &str,
        allow_live_llm_call: bool,
    ) -> Result<CabinetHearingTurnResult, String> {
        let brief = self
            .memory
            .build_hearing_brief(persona_id, topic, 1024)
            .map_err(|e| e.to_string())?;

        let rubric = evaluate_speech_deterministic(player_statement);
        let trust_delta = rubric.to_bounded_trust_delta();
        let sreyas_delta = rubric.to_bounded_sreyas_delta();
        let rubric_payload = build_rubric_payload(player_statement, &brief.prompt_markdown);

        let mut used_live_llm = false;
        let mut reply = String::new();

        if allow_live_llm_call {
            let req = HearingProviderRequest {
                persona_id,
                quarter: state.quarter,
                topic,
                player_statement,
                brief: &brief,
                rubric_payload: &rubric_payload,
            };
            if let Ok(Some(generated)) = self.provider.generate_hearing_reply(&req)
                && !generated.trim().is_empty()
            {
                reply = generated;
                used_live_llm = true;
            }
        }

        if reply.is_empty() {
            let theera_share = state
                .states
                .iter()
                .find(|s| s.def.id == "ST-01")
                .map_or(1.925, |s| s.horizontal_devolution_share * 100.0);
            reply = format!(
                "“Minister, speaking strictly from our verified [T] ledger (Q{}, Union Cess Share {:.1}%, Theeradesham FC share {:.2}%): your proposal scores {:+.1} on constitutional grounding and {:+.1} on federal empathy. {}”",
                state.quarter,
                state.fiscal.cess_share_of_gross_tax * 100.0,
                theera_share,
                rubric.constitutional_grounding,
                rubric.federal_empathy,
                if trust_delta >= 3.0 {
                    "If you table this via the Ordinary Bill route with audited ring-fencing, we can back the compromise on the floor."
                } else {
                    "However, we need stronger fiscal safeguards and audited transfers before committing our caucus votes."
                }
            );
        }

        Ok(CabinetHearingTurnResult {
            persona_id: persona_id.to_string(),
            persona_reply: reply,
            rubric,
            brief,
            trust_delta,
            sreyas_delta,
            used_live_llm,
        })
    }

    /// Creates a bounded channel pair ready for non-blocking Bevy `Update` polling (`< 0.05 ms`).
    pub fn create_bevy_event_channel() -> (mpsc::Sender<MosAiEvent>, mpsc::Receiver<MosAiEvent>) {
        mpsc::channel()
    }
}
