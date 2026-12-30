#![forbid(unsafe_code)]

//! Declarative JSON Scenario & Federation Modding Loader (`Innvt.MosScenarioMod.v1`).
//!
//! Validates community/educational federation scenarios fail-closed with zero executable
//! scripts and strict parliamentary seat + horizontal devolution invariant checks.

use crate::factions::{FactionDefinition, samyukta_factions};
use crate::states::{StateDefinition, samyukta_states};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Canonical schema version string matching `docs/contracts/scenario-mod-v1.schema.json`.
pub const SCENARIO_MOD_SCHEMA_V1: &str = "Innvt.MosScenarioMod.v1";

/// Optional Finance Commission horizontal devolution weight override in a scenario mod.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FcWeightsOverride {
    pub income_distance: f64,
    pub population: f64,
    pub area: f64,
    pub forest_ecology: f64,
    pub demographic_perf: f64,
    pub tax_effort: f64,
}

impl FcWeightsOverride {
    pub fn sum(self) -> f64 {
        self.income_distance
            + self.population
            + self.area
            + self.forest_ecology
            + self.demographic_perf
            + self.tax_effort
    }
}

/// Complete declarative JSON scenario pack (`Innvt.MosScenarioMod.v1`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScenarioModV1 {
    pub schema: String,
    pub mod_id: String,
    pub version: String,
    #[serde(default)]
    pub author: String,
    pub federation_name: String,
    pub summary: String,
    pub jan_sabha_majority: u16,
    pub rajya_parishad_majority: u16,
    #[serde(default)]
    pub fc_weights: Option<FcWeightsOverride>,
    pub states: Vec<StateDefinition>,
    pub factions: Vec<FactionDefinition>,
}

/// Typed fail-closed validation error for scenario mod loading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScenarioModError {
    Parse(String),
    InvalidSchema { expected: String, found: String },
    Validation(String),
}

impl fmt::Display for ScenarioModError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(msg) => write!(f, "scenario JSON parse error: {msg}"),
            Self::InvalidSchema { expected, found } => {
                write!(f, "unsupported scenario schema `{found}` (expected `{expected}`)")
            }
            Self::Validation(msg) => write!(f, "scenario validation failed: {msg}"),
        }
    }
}

impl std::error::Error for ScenarioModError {}

impl ScenarioModV1 {
    /// Exports the built-in **Republic of Samyukta** baseline as a valid `Innvt.MosScenarioMod.v1` pack.
    pub fn samyukta_default() -> Self {
        Self {
            schema: SCENARIO_MOD_SCHEMA_V1.into(),
            mod_id: "republic-of-samyukta-core".into(),
            version: "1.0.0".into(),
            author: "Innvt Ecosystem — Ministers of State".into(),
            federation_name: "Republic of Samyukta".into(),
            summary: "Canonical 8 archetype States + Indraprastha NCT (540 Jan Sabha / 240 Rajya Parishad) parliamentary federation.".into(),
            jan_sabha_majority: 271,
            rajya_parishad_majority: 121,
            fc_weights: Some(FcWeightsOverride {
                income_distance: 0.45,
                population: 0.15,
                area: 0.15,
                forest_ecology: 0.10,
                demographic_perf: 0.125,
                tax_effort: 0.025,
            }),
            states: samyukta_states(),
            factions: samyukta_factions(),
        }
    }

    /// Parses and strictly validates a declarative scenario JSON document.
    pub fn from_json_str(json: &str) -> Result<Self, ScenarioModError> {
        let parsed: Self =
            serde_json::from_str(json).map_err(|e| ScenarioModError::Parse(e.to_string()))?;
        parsed.validate()?;
        Ok(parsed)
    }

    /// Serializes a validated scenario mod to pretty JSON.
    pub fn to_json_pretty(&self) -> Result<String, ScenarioModError> {
        self.validate()?;
        serde_json::to_string_pretty(self).map_err(|e| ScenarioModError::Parse(e.to_string()))
    }

    /// Enforces all structural, constitutional, and numerical invariants fail-closed.
    pub fn validate(&self) -> Result<(), ScenarioModError> {
        if self.schema != SCENARIO_MOD_SCHEMA_V1 {
            return Err(ScenarioModError::InvalidSchema {
                expected: SCENARIO_MOD_SCHEMA_V1.into(),
                found: self.schema.clone(),
            });
        }
        if self.mod_id.trim().len() < 3 || self.federation_name.trim().len() < 3 {
            return Err(ScenarioModError::Validation(
                "mod_id and federation_name must each be at least 3 characters".into(),
            ));
        }
        if !is_valid_mod_id(&self.mod_id) {
            return Err(ScenarioModError::Validation(format!(
                "mod_id `{}` must match ^[a-z0-9][a-z0-9-]{{2,63}}$",
                self.mod_id
            )));
        }
        if !is_valid_semver(&self.version) {
            return Err(ScenarioModError::Validation(format!(
                "version `{}` must match semantic X.Y.Z format",
                self.version
            )));
        }
        if self.summary.trim().len() < 10 {
            return Err(ScenarioModError::Validation(
                "summary must be at least 10 characters".into(),
            ));
        }
        let non_ut: Vec<&StateDefinition> = self
            .states
            .iter()
            .filter(|s| !s.is_union_territory)
            .collect();
        if non_ut.len() < 2 {
            return Err(ScenarioModError::Validation(
                "scenario must define at least 2 non-UT federal states".into(),
            ));
        }
        if self.factions.len() < 2 {
            return Err(ScenarioModError::Validation(
                "scenario must define at least 2 parliamentary factions".into(),
            ));
        }

        // Enforce unique state IDs, unique faction IDs, and finite bounded field ranges
        let mut seen_states = std::collections::BTreeSet::new();
        for st in &self.states {
            if !seen_states.insert(st.id.as_str()) {
                return Err(ScenarioModError::Validation(format!(
                    "duplicate state id `{}`",
                    st.id
                )));
            }
            if !st.gsdp_per_capita_index.is_finite() || st.gsdp_per_capita_index <= 0.0 {
                return Err(ScenarioModError::Validation(format!(
                    "state `{}` gsdp_per_capita_index must be finite and > 0",
                    st.id
                )));
            }
            for (wname, wval) in [
                ("population_weight", st.population_weight),
                ("area_weight", st.area_weight),
                ("forest_ecology_weight", st.forest_ecology_weight),
                ("demographic_perf_weight", st.demographic_perf_weight),
                ("tax_effort_weight", st.tax_effort_weight),
            ] {
                if !wval.is_finite() || !(0.0..=1.0).contains(&wval) {
                    return Err(ScenarioModError::Validation(format!(
                        "state `{}` `{wname}` must be within [0.0, 1.0] (got {wval})",
                        st.id
                    )));
                }
            }
        }
        let mut seen_factions = std::collections::BTreeSet::new();
        for fac in &self.factions {
            if !seen_factions.insert(fac.id.as_str()) {
                return Err(ScenarioModError::Validation(format!(
                    "duplicate faction id `{}`",
                    fac.id
                )));
            }
            for (iname, ival) in [
                ("fiscal_welfare", fac.ideology.fiscal_welfare),
                ("federal_autonomy", fac.ideology.federal_autonomy),
                ("market_openness", fac.ideology.market_openness),
                ("institutional_checks", fac.ideology.institutional_checks),
            ] {
                if !ival.is_finite() || !(-1.0..=1.0).contains(&ival) {
                    return Err(ScenarioModError::Validation(format!(
                        "faction `{}` ideology `{iname}` must be within [-1.0, 1.0] (got {ival})",
                        fac.id
                    )));
                }
            }
        }

        let state_js: u16 = self.states.iter().map(|s| s.jan_sabha_seats).sum();
        let state_rp: u16 = self.states.iter().map(|s| s.rajya_parishad_seats).sum();
        let fac_js: u16 = self.factions.iter().map(|f| f.jan_sabha_seats).sum();
        let fac_rp: u16 = self.factions.iter().map(|f| f.rajya_parishad_seats).sum();

        if state_js == 0 || state_js != fac_js {
            return Err(ScenarioModError::Validation(format!(
                "Lower House (Jan Sabha) seat mismatch: states={state_js}, factions={fac_js}"
            )));
        }
        if state_rp == 0 || state_rp != fac_rp {
            return Err(ScenarioModError::Validation(format!(
                "Upper House (Rajya Parishad) seat mismatch: states={state_rp}, factions={fac_rp}"
            )));
        }
        if self.jan_sabha_majority <= state_js / 2 || self.jan_sabha_majority > state_js {
            return Err(ScenarioModError::Validation(format!(
                "jan_sabha_majority ({}) must be in ({}, {}]",
                self.jan_sabha_majority,
                state_js / 2,
                state_js
            )));
        }
        if self.rajya_parishad_majority <= state_rp / 2 || self.rajya_parishad_majority > state_rp {
            return Err(ScenarioModError::Validation(format!(
                "rajya_parishad_majority ({}) must be in ({}, {}]",
                self.rajya_parishad_majority,
                state_rp / 2,
                state_rp
            )));
        }

        let check_sum = |name: &str, sum: f64| -> Result<(), ScenarioModError> {
            if !sum.is_finite() || (sum - 1.0).abs() > 1e-3 {
                return Err(ScenarioModError::Validation(format!(
                    "non-UT state weight `{name}` must sum to 1.0 (got {sum:.4})"
                )));
            }
            Ok(())
        };
        check_sum("population_weight", non_ut.iter().map(|s| s.population_weight).sum())?;
        check_sum("area_weight", non_ut.iter().map(|s| s.area_weight).sum())?;
        check_sum("forest_ecology_weight", non_ut.iter().map(|s| s.forest_ecology_weight).sum())?;
        check_sum("demographic_perf_weight", non_ut.iter().map(|s| s.demographic_perf_weight).sum())?;
        check_sum("tax_effort_weight", non_ut.iter().map(|s| s.tax_effort_weight).sum())?;

        if let Some(fc) = self.fc_weights {
            for (fname, fval) in [
                ("income_distance", fc.income_distance),
                ("population", fc.population),
                ("area", fc.area),
                ("forest_ecology", fc.forest_ecology),
                ("demographic_perf", fc.demographic_perf),
                ("tax_effort", fc.tax_effort),
            ] {
                if !fval.is_finite() || !(0.0..=1.0).contains(&fval) {
                    return Err(ScenarioModError::Validation(format!(
                        "fc_weights `{fname}` must be within [0.0, 1.0] (got {fval})"
                    )));
                }
            }
            let s = fc.sum();
            if !s.is_finite() || (s - 1.0).abs() > 1e-3 {
                return Err(ScenarioModError::Validation(format!(
                    "fc_weights override must sum to 1.0 (got {s:.4})"
                )));
            }
        }

        // Verify every state references a defined faction ID
        for st in &self.states {
            if !self.factions.iter().any(|f| f.id == st.governing_faction_id) {
                return Err(ScenarioModError::Validation(format!(
                    "state `{}` references unknown governing_faction_id `{}`",
                    st.id, st.governing_faction_id
                )));
            }
        }
        Ok(())
    }
}

fn is_valid_mod_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    if !(3..=64).contains(&bytes.len()) {
        return false;
    }
    if !(bytes[0].is_ascii_lowercase() || bytes[0].is_ascii_digit()) {
        return false;
    }
    bytes
        .iter()
        .all(|&b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn is_valid_semver(v: &str) -> bool {
    let mut parts = v.split('.');
    let (Some(a), Some(b), Some(c), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    !a.is_empty()
        && !b.is_empty()
        && !c.is_empty()
        && a.bytes().all(|x| x.is_ascii_digit())
        && b.bytes().all(|x| x.is_ascii_digit())
        && c.bytes().all(|x| x.is_ascii_digit())
}
