#![forbid(unsafe_code)]

//! Domain data definitions for **Ministers of State** (`Republic of Samyukta` scenario pack v1,
//! declarative `Innvt.MosScenarioMod.v1` modding loader, 16 canonical `Innvt.CivicConcepts.v1`
//! entries, and complete `EN`/`ML`/`HI` trilingual 20-quarter localization tables).

pub mod campaign;
pub mod civic_concepts;
pub mod factions;
pub mod modding;
pub mod personas;
pub mod states;

pub use campaign::{
    ALL_UI_LABEL_KEYS, BillTemplate, QuarterDossier, campaign_bills, campaign_dossiers_20q,
    ui_label,
};
pub use civic_concepts::civic_concepts_v1;
pub use factions::{FactionDefinition, IdeologyVector, samyukta_factions};
pub use modding::{FcWeightsOverride, SCENARIO_MOD_SCHEMA_V1, ScenarioModError, ScenarioModV1};
pub use personas::{PersonaDefinition, samyukta_personas};
pub use states::{StateDefinition, samyukta_states};

#[cfg(test)]
mod tests {
    use super::*;
    use mos_core::Locale;

    fn has_malayalam(s: &str) -> bool {
        s.chars().any(|c| ('\u{0D00}'..='\u{0D7F}').contains(&c))
    }

    fn has_devanagari(s: &str) -> bool {
        s.chars().any(|c| ('\u{0900}'..='\u{097F}').contains(&c))
    }

    #[test]
    fn parliament_seat_totals_are_exact() {
        let states = samyukta_states();
        let factions = samyukta_factions();
        assert_eq!(states.len(), 9, "8 archetype states + 1 NCT");
        assert_eq!(factions.len(), 5, "5 symmetrical factions");

        let state_js: u16 = states.iter().map(|s| s.jan_sabha_seats).sum();
        let state_rp: u16 = states.iter().map(|s| s.rajya_parishad_seats).sum();
        let fac_js: u16 = factions.iter().map(|f| f.jan_sabha_seats).sum();
        let fac_rp: u16 = factions.iter().map(|f| f.rajya_parishad_seats).sum();

        assert_eq!(state_js, 540);
        assert_eq!(fac_js, 540);
        assert_eq!(state_rp, 240);
        assert_eq!(fac_rp, 240);
    }

    #[test]
    fn horizontal_devolution_weights_sum_to_one() {
        let states: Vec<_> = samyukta_states()
            .into_iter()
            .filter(|s| !s.is_union_territory)
            .collect();
        assert_eq!(states.len(), 8);
        let sum_pop: f64 = states.iter().map(|s| s.population_weight).sum();
        let sum_area: f64 = states.iter().map(|s| s.area_weight).sum();
        let sum_eco: f64 = states.iter().map(|s| s.forest_ecology_weight).sum();
        let sum_dem: f64 = states.iter().map(|s| s.demographic_perf_weight).sum();
        let sum_tax: f64 = states.iter().map(|s| s.tax_effort_weight).sum();
        for (name, v) in [
            ("pop", sum_pop),
            ("area", sum_area),
            ("eco", sum_eco),
            ("dem", sum_dem),
            ("tax", sum_tax),
        ] {
            assert!((v - 1.0).abs() < 1e-6, "weight `{name}` summed to {v}");
        }
    }

    #[test]
    fn sixteen_trilingual_civic_concepts_and_twelve_personas_and_twenty_trilingual_quarters() {
        let concepts = civic_concepts_v1();
        assert_eq!(concepts.len(), 16);
        for c in &concepts {
            assert!(!c.slug.is_empty());
            assert!(!c.titles.get(Locale::En).is_empty());
            assert!(has_malayalam(c.titles.get(Locale::Ml)));
            assert!(has_devanagari(c.titles.get(Locale::Hi)));
            assert!(c.rashtreeya_uri(Locale::En).starts_with("rashtreeya://concept/"));
        }
        assert_eq!(samyukta_personas().len(), 12);

        let dossiers = campaign_dossiers_20q();
        assert_eq!(dossiers.len(), 20);
        for (idx, d) in dossiers.iter().enumerate() {
            assert_eq!(d.quarter, (idx + 1) as u8);
            for (field, loc) in [
                ("title", &d.title),
                ("briefing", &d.briefing),
                ("sreyas", &d.sreyas_label),
                ("preyas", &d.preyas_label),
            ] {
                assert_ne!(
                    loc.ml, loc.en,
                    "Q{} {} Malayalam must not be English placeholder",
                    d.quarter, field
                );
                assert_ne!(
                    loc.hi, loc.en,
                    "Q{} {} Hindi must not be English placeholder",
                    d.quarter, field
                );
                assert!(
                    has_malayalam(&loc.ml),
                    "Q{} {} missing Malayalam script",
                    d.quarter, field
                );
                assert!(
                    has_devanagari(&loc.hi),
                    "Q{} {} missing Devanagari script",
                    d.quarter, field
                );
            }
        }
    }

    #[test]
    fn scenario_mod_v1_validates_default_custom_and_rejects_broken_mods() {
        // 1. Built-in Republic of Samyukta exports & reloads cleanly
        let default_mod = ScenarioModV1::samyukta_default();
        let json = default_mod.to_json_pretty().expect("serialize default mod");
        let reloaded = ScenarioModV1::from_json_str(&json).expect("reload default mod");
        assert_eq!(reloaded.states.len(), 9);
        assert_eq!(reloaded.factions.len(), 5);

        // 2. Sample 4-state community mod JSON validates cleanly
        let sample_json = include_str!("../../../docs/contracts/sample-scenario-mod-v1.json");
        let sample = ScenarioModV1::from_json_str(sample_json).expect("valid sample mod");
        assert_eq!(sample.mod_id, "southern-maritime-confederation");
        assert_eq!(sample.jan_sabha_majority, 101);
        assert_eq!(sample.states.len(), 4);

        // 3. Reject seat mismatch fail-closed
        let mut bad_seats = sample.clone();
        bad_seats.factions[0].jan_sabha_seats += 5;
        assert!(bad_seats.validate().is_err());

        // 4. Reject invalid schema version fail-closed
        let mut bad_schema = sample.clone();
        bad_schema.schema = "Innvt.MosScenarioMod.v999".into();
        assert!(matches!(
            bad_schema.validate(),
            Err(ScenarioModError::InvalidSchema { .. })
        ));

        // 5. Reject broken horizontal devolution weight sum fail-closed
        let mut bad_weights = sample.clone();
        bad_weights.states[0].population_weight = 0.90;
        assert!(bad_weights.validate().is_err());

        // 6. Reject invalid mod_id, invalid semver, duplicate state ID, and out-of-range ideology
        let mut bad_id = sample.clone();
        bad_id.mod_id = "Bad Mod ID!".into();
        assert!(bad_id.validate().is_err());

        let mut bad_ver = sample.clone();
        bad_ver.version = "v1.0".into();
        assert!(bad_ver.validate().is_err());

        let mut dup_state = sample.clone();
        dup_state.states[1].id = dup_state.states[0].id.clone();
        assert!(dup_state.validate().is_err());

        let mut bad_ideo = sample;
        bad_ideo.factions[0].ideology.federal_autonomy = 1.75;
        assert!(bad_ideo.validate().is_err());
    }

    #[test]
    fn all_ui_labels_have_zero_missing_keys_zero_mojibake_and_authentic_indic_scripts() {
        assert!(ALL_UI_LABEL_KEYS.len() >= 55);
        for &key in ALL_UI_LABEL_KEYS {
            let en = ui_label(key, Locale::En);
            let ml = ui_label(key, Locale::Ml);
            let hi = ui_label(key, Locale::Hi);
            assert_ne!(en, "Ministers of State", "missing EN key `{key}`");
            assert_ne!(ml, "Ministers of State", "missing ML key `{key}`");
            assert_ne!(hi, "Ministers of State", "missing HI key `{key}`");
            assert_ne!(ml, en, "ML key `{key}` fell back to EN");
            assert_ne!(hi, en, "HI key `{key}` fell back to EN");
            for s in [en, ml, hi] {
                assert!(!s.contains('\u{FFFD}'), "mojibake U+FFFD found in `{key}`");
                assert!(
                    !s.contains('→') && !s.contains('←') && !s.contains('↗'),
                    "unsupported arrow symbol found in `{key}` (`{s}`)"
                );
            }
            assert!(
                has_malayalam(ml),
                "ML key `{key}` (`{ml}`) missing Malayalam script"
            );
            assert!(
                has_devanagari(hi),
                "HI key `{key}` (`{hi}`) missing Devanagari script"
            );
        }
    }
}
