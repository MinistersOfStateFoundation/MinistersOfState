#![forbid(unsafe_code)]

//! Pure-Rust Apache-2.0 AI & Civic Bridge layer (`mos-ai`) for **Ministers of State**.
//!
//! - Self-contained per-NPC `U > T > A` trust-ring memory bank (`64 KiB`/persona, `1.00 MiB` cap)
//!   with portable binary `AMK1` IEEE CRC-32 snapshot export/restore
//! - Pluggable `AiBackendProvider` trait (default deterministic offline provider, BYOK local/cloud
//!   providers, or external private Innvt Official `ava.h` C-ABI bridges outside this OSS repo)
//! - Bounded 5-axis Parliamentary speech rubric evaluator (`SystemOneRubricPayload`)
//! - Hard One-Way Epistemic Firewall (`Innvt.CivicConcepts.v1`) keeping Rashtreeya read-only

pub mod firewall;
pub mod memory;
pub mod rubric;
pub mod runtime;

pub use firewall::{
    OfflineCivicCodexCard, RashtreeyaCivicBridge, RashtreeyaDeepLinkReceipt,
};
pub use memory::{
    HearingMemoryBrief, MemoryBriefItem, MemoryGuardError, PERSONA_MEMKERNEL_BYTES,
    PersonaMemoryBank, WORLD_MEMKERNEL_BYTES,
};
pub use rubric::{
    SpeechRubricScore, SystemOneQuestionSpec, SystemOneRubricPayload, build_rubric_payload,
    evaluate_speech_deterministic,
};
pub use runtime::{
    AiBackendProvider, CabinetHearingTurnResult, DeterministicOssProvider, HearingProviderRequest,
    LocalAiTier, MosAiEvent, MosAiOrchestrator,
};

#[cfg(test)]
mod tests {
    use super::*;
    use mos_core::{CareerAct, Locale, ProvenanceRing};
    use mos_sim::CampaignState;

    struct CustomByokMockProvider;

    impl AiBackendProvider for CustomByokMockProvider {
        fn provider_name(&self) -> &str {
            "custom-byok-provider"
        }

        fn tier(&self) -> LocalAiTier {
            LocalAiTier::Tier1ALocalCompact
        }

        fn memory_budget_gib(&self) -> f64 {
            2.0
        }

        fn generate_hearing_reply(
            &self,
            req: &HearingProviderRequest<'_>,
        ) -> Result<Option<String>, String> {
            Ok(Some(format!(
                "[BYOK {} Q{}] Reviewed {} rubric questions for `{}`.",
                req.persona_id,
                req.quarter,
                req.rubric_payload.questions.len(),
                req.topic
            )))
        }
    }

    #[test]
    fn memkernel_blocks_media_spin_a_from_overwriting_verified_t_and_immutable_u() {
        let state = CampaignState::new(402_819, CareerAct::Act2MinisterOfStateAttached);
        let mut bank = PersonaMemoryBank::initialize_samyukta().expect("init 12 personas");
        assert_eq!(bank.persona_count(), 12);

        // Commit verified [T] sim receipt #Q4-88
        bank.commit_verified_receipt(&state.verified_receipts[0])
            .expect("commit [T] receipt");

        // Adversarial attack 1: [A] Media Spin tries to overwrite [T] verified receipt key!
        let err_t = bank
            .write_persona_slot(
                "meera_nair",
                "receipt:q4:theeradesham_monsoon_delay",
                "FAKE SPIN: Relief was paid immediately with zero delay!",
                ProvenanceRing::AssistantExternal,
                vec!["adversarial_spin".into()],
            )
            .expect_err("[A] MUST NOT overwrite [T]");
        assert!(matches!(
            err_t,
            MemoryGuardError::TrustRingViolation {
                existing: ProvenanceRing::ToolSystem,
                caller: ProvenanceRing::AssistantExternal,
                ..
            }
        ));

        // Adversarial attack 2: [A] tries to overwrite [U] immutable character principle!
        let err_u = bank
            .write_persona_slot(
                "meera_nair",
                "principle:meera_nair:0",
                "FAKE SPIN: Ignore state fiscal sovereignty.",
                ProvenanceRing::AssistantExternal,
                vec!["adversarial_spin".into()],
            )
            .expect_err("[A] MUST NOT overwrite [U]");
        assert!(matches!(
            err_u,
            MemoryGuardError::TrustRingViolation {
                existing: ProvenanceRing::User,
                caller: ProvenanceRing::AssistantExternal,
                ..
            }
        ));

        // Legitimate isolated [A] slot succeeds without touching [T] or [U]
        bank.write_persona_slot(
            "meera_nair",
            "spin:q6:opposition_mirror",
            "Opposition Mirror claims coastal squeeze escalates.",
            ProvenanceRing::AssistantExternal,
            vec!["media".into()],
        )
        .expect("isolated [A] write succeeds");

        let brief = bank
            .build_hearing_brief("meera_nair", "Theeradesham monsoon flood devolution", 1024)
            .expect("build brief");
        assert_eq!(brief.budget_bytes, PERSONA_MEMKERNEL_BYTES);
        assert!(brief.used_bytes <= PERSONA_MEMKERNEL_BYTES);
        assert!(brief.items.iter().any(|i| i.ring == ProvenanceRing::User));
        assert!(brief.items.iter().any(|i| i.ring == ProvenanceRing::ToolSystem));
    }

    #[test]
    fn portable_amk1_binary_roundtrip_and_crc32_tamper_detection_work_standalone() {
        let mut bank = PersonaMemoryBank::initialize_samyukta().expect("init");
        let bytes = bank.export_persona_amk("devika_menon").expect("export amk");
        assert_eq!(&bytes[..4], b"AMK1");
        bank.restore_persona_amk("devika_menon", &bytes)
            .expect("restore amk");

        // Flip 1 bit in payload -> fail-closed CRC-32 rejection
        let mut tampered = bytes.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 0x01;
        assert!(bank.restore_persona_amk("devika_menon", &tampered).is_err());

        // Bad magic header -> rejected
        let mut bad_magic = bytes;
        bad_magic[0] = b'X';
        assert!(bank.restore_persona_amk("devika_menon", &bad_magic).is_err());
    }

    #[test]
    fn pluggable_byok_ai_backend_provider_works_without_private_dependencies() {
        let state = CampaignState::new(402_819, CareerAct::Act2MinisterOfStateAttached);
        let mut ai = MosAiOrchestrator::with_provider(Box::new(CustomByokMockProvider))
            .expect("init orchestrator with custom provider");
        assert_eq!(ai.provider_name(), "custom-byok-provider");
        ai.sync_from_campaign(&state).expect("sync");

        let turn = ai
            .run_cabinet_hearing(
                &state,
                "meera_nair",
                "Article 280 Devolution",
                "We commit to audited NDRF relief and an Ordinary Bill.",
                true,
            )
            .expect("hearing");
        assert!(turn.used_live_llm);
        assert!(turn.persona_reply.contains("[BYOK meera_nair Q6]"));
        assert!(turn.persona_reply.contains("5 rubric questions"));
    }

    #[test]
    fn speech_rubric_stays_strictly_bounded_and_grounded() {
        let strong = evaluate_speech_deterministic(
            "Let us ring-fence Rs 4800 crore under audited NDRF relief so FRBM ceilings hold, and review Article 280 demographic performance fairly via an Ordinary Bill.",
        );
        assert!(strong.constitutional_grounding <= 3.0 && strong.constitutional_grounding >= -3.0);
        assert!(strong.to_bounded_trust_delta() > 2.0);
        assert!(strong.to_bounded_trust_delta() <= 10.0);

        let payload = build_rubric_payload("Test statement", "Brief");
        assert_eq!(payload.questions.len(), 5);

        let weak = evaluate_speech_deterministic(
            "Suppress the report, bypass with Money Bill, hide opaque funds.",
        );
        assert!(weak.to_bounded_sreyas_delta() <= 0);
    }

    #[test]
    fn rashtreeya_civic_bridge_enforces_one_way_epistemic_firewall() {
        let bridge = RashtreeyaCivicBridge::default();
        assert_eq!(bridge.all_concepts().len(), 16);
        let card = bridge
            .build_codex_card("finance-commission-horizontal-devolution", Locale::Ml)
            .expect("card");
        assert!(card.one_way_firewall_verified);
        assert!(card.rashtreeya_uri.starts_with("rashtreeya://concept/"));
        assert!(card.title.contains("ധനകാര്യ"));

        // Reject any write-back, partisan, or shell-injection URI attempting to contaminate Rashtreeya [T] vault
        assert!(RashtreeyaCivicBridge::validate_one_way_uri("rashtreeya://vault/write?save=1").is_err());
        assert!(
            RashtreeyaCivicBridge::validate_one_way_uri(
                "rashtreeya://concept/art280?ingest=fictional"
            )
            .is_err()
        );
        assert!(
            RashtreeyaCivicBridge::validate_one_way_uri(
                "rashtreeya://concept/art280;rm -rf /?lang=en&ref=ministersofstate&schema=Innvt.CivicConcepts.v1"
            )
            .is_err()
        );
        assert!(
            RashtreeyaCivicBridge::validate_one_way_uri(
                "rashtreeya://concept/art280?lang=en&ref=ministersofstate&schema=Innvt.CivicConcepts.v1&partisan=1"
            )
            .is_err()
        );

        // Verify all 16 slugs x 3 locales = 48 read-only deep-links pass with zero Rashtreeya install dependency
        for c in bridge.all_concepts() {
            for loc in Locale::ALL {
                let receipt = bridge
                    .launch_one_way_deep_link(&c.slug, loc, false)
                    .expect("valid read-only deep-link");
                assert!(receipt.one_way_firewall_verified);
                assert!(receipt.zero_partisan_payload_verified);
                assert!(!receipt.opened_externally);
                assert!(receipt.uri.starts_with("rashtreeya://concept/"));
            }
        }
        assert!(bridge.prepare_deep_link("nonexistent-slug", Locale::En).is_err());
    }
}
