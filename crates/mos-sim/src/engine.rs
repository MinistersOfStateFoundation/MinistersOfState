#![forbid(unsafe_code)]

use crate::fiscal::{
    FcWeightAxis, FinanceCommissionWeights, UnionFiscalState, compute_horizontal_devolution,
};
use crate::media::{GazetteHeadline, IndicatorTriplet, synthesize_morning_gazette};
use crate::parliament::{
    BillRoute, FactionRuntime, VoteOutcome, check_dual_key_concurrence, coalition_jan_sabha_seats,
    simulate_bill_vote_with_thresholds,
};
use crate::party::{DdfPillar, PartyDdfState};
use mos_core::{
    CareerAct, DeterministicRng, EthicalCompass, Locale, ThemeMode, crc32_ieee,
};
use mos_data::{
    BillTemplate, QuarterDossier, ScenarioModV1, StateDefinition, campaign_bills,
    campaign_dossiers_20q, samyukta_factions, samyukta_personas, samyukta_states,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Verified deterministic receipt emitted by `mos-sim` for commit into `MemKernel` `[T]` ring.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VerifiedSimReceipt {
    pub receipt_id: String,
    pub quarter: u8,
    pub key: String,
    pub summary: String,
    pub related_persona_ids: Vec<String>,
    pub tags: Vec<String>,
}

/// Six canonical campaign endings (`Docs/GDD-AND-SIMULATION-MATH.md` Section 3.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CampaignEnding {
    ConstitutionalStatesperson,
    ReformerOfTheRepublic,
    IronCentralizer,
    CoalitionCaretaker,
    FallOfTheHouse,
    ConstitutionalCrisis,
}

impl CampaignEnding {
    pub fn title(self) -> &'static str {
        match self {
            Self::ConstitutionalStatesperson => "Constitutional Statesperson (Sreyas Victory)",
            Self::ReformerOfTheRepublic => "Reformer of the Republic (DDF Victory)",
            Self::IronCentralizer => "Iron Centralizer (Preyas Survival)",
            Self::CoalitionCaretaker => "Coalition Caretaker (Hung Mandate)",
            Self::FallOfTheHouse => "Fall of the House (Floor Defeat / Recall)",
            Self::ConstitutionalCrisis => "Constitutional Crisis (Fiscal / Apex Court Freeze)",
        }
    }
}

/// Runtime state of each federal State / UT.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StateRuntime {
    pub def: StateDefinition,
    pub hdi: f64,
    pub debt_to_gsdp_pct: f64,
    pub social_cohesion: f64,
    pub horizontal_devolution_share: f64,
    pub youth_unemployment_pct: f64,
}

/// Player executive actions executed inside a quarterly legislative cycle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PlayerAction {
    ResolveQuarterlyDossier {
        choose_sreyas: bool,
    },
    VoteBill {
        bill_id: String,
        route: BillRoute,
    },
    RebalanceFcWeights {
        delta_demographic_perf: f64,
    },
    AdjustFcWeightAxis {
        axis: FcWeightAxis,
        delta: f64,
    },
    AdjustFuelExcise {
        delta_rs_per_litre: f64,
    },
    AdvanceDdfPillar {
        pillar: DdfPillar,
    },
    ReleaseSpecialStateGrant {
        state_id: String,
        amount_crore: f64,
    },
    LaunchGrassrootsYatra,
    PublishRawStatistics,
    ApplyAiHearingOutcome {
        persona_id: String,
        trust_delta: f64,
        sreyas_delta: i32,
        summary: String,
    },
    EndQuarter,
}

/// Complete deterministic campaign state (`mos-sim`, zero engine/AI dependencies).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CampaignState {
    pub federation_name: String,
    pub jan_sabha_majority: u16,
    pub rajya_parishad_majority: u16,
    pub seed: u64,
    pub rng: DeterministicRng,
    pub quarter: u8,
    pub max_quarters: u8,
    pub action_points: u8,
    pub max_action_points: u8,
    pub act: CareerAct,
    pub locale: Locale,
    pub theme: ThemeMode,
    pub compass: EthicalCompass,
    pub fiscal: UnionFiscalState,
    pub party: PartyDdfState,
    pub institutional_trust: f64,
    pub central_bank_trust: f64,
    pub press_pluralism: f64,
    pub data_credibility: f64,
    pub federal_friction: f64,
    pub public_mandate: f64,
    pub pm_backing: f64,
    pub court_challenge_risk: f64,
    pub youth_unemployment_triplet: IndicatorTriplet,
    pub states: Vec<StateRuntime>,
    pub factions: Vec<FactionRuntime>,
    pub persona_trust: BTreeMap<String, f64>,
    pub enacted_bills: Vec<String>,
    pub resolved_dossier_quarters: Vec<u8>,
    pub verified_receipts: Vec<VerifiedSimReceipt>,
    pub morning_gazette: Vec<GazetteHeadline>,
    pub last_vote: Option<VoteOutcome>,
    pub ending: Option<CampaignEnding>,
}

/// Checksummed save envelope verifying zero corruption/tampering via IEEE CRC-32.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveArchive {
    pub format_version: u32,
    pub crc32: u32,
    pub payload_json: String,
}

impl SaveArchive {
    /// Current supported SaveArchive schema version.
    pub const FORMAT_VERSION: u32 = 1;

    pub fn pack(state: &CampaignState) -> Result<Self, String> {
        let payload_json = serde_json::to_string(state).map_err(|e| e.to_string())?;
        let crc32 = crc32_ieee(payload_json.as_bytes());
        Ok(Self {
            format_version: Self::FORMAT_VERSION,
            crc32,
            payload_json,
        })
    }

    pub fn unpack(&self) -> Result<CampaignState, String> {
        if self.format_version != Self::FORMAT_VERSION {
            return Err(format!(
                "unsupported save format_version {} (expected {})",
                self.format_version,
                Self::FORMAT_VERSION
            ));
        }
        let actual = crc32_ieee(self.payload_json.as_bytes());
        if actual != self.crc32 {
            return Err(format!(
                "save CRC-32 mismatch: expected {:#010x}, got {:#010x}",
                self.crc32, actual
            ));
        }
        serde_json::from_str(&self.payload_json).map_err(|e| e.to_string())
    }

    /// Persists a checksummed `SaveArchive` atomically to `path` via temp file + rename.
    pub fn save_to_path(state: &CampaignState, path: &std::path::Path) -> Result<Self, String> {
        let archive = Self::pack(state)?;
        let encoded = serde_json::to_string_pretty(&archive).map_err(|e| e.to_string())?;
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let tmp_path = path.with_extension("mos.tmp");
        std::fs::write(&tmp_path, encoded.as_bytes()).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp_path, path).map_err(|e| e.to_string())?;
        Ok(archive)
    }

    /// Loads and verifies an IEEE CRC-32 `SaveArchive` from `path`, rejecting any corruption fail-closed.
    pub fn load_from_path(path: &std::path::Path) -> Result<CampaignState, String> {
        let raw = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let archive: Self = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
        archive.unpack()
    }
}

impl CampaignState {
    /// Creates a new deterministic campaign starting at `starting_act` (`Act II MoS` defaults to Q6 vertical slice or Q1 full term).
    pub fn new(seed: u64, starting_act: CareerAct) -> Self {
        let state_defs = samyukta_states();
        let fiscal = UnionFiscalState::default();
        let shares = compute_horizontal_devolution(&state_defs, &fiscal.fc_weights);
        let states: Vec<StateRuntime> = state_defs
            .into_iter()
            .map(|def| {
                let share = shares.get(&def.id).copied().unwrap_or(0.0);
                StateRuntime {
                    hdi: def.initial_hdi,
                    debt_to_gsdp_pct: def.initial_debt_to_gsdp_pct,
                    social_cohesion: def.initial_social_cohesion,
                    youth_unemployment_pct: def.initial_youth_unemployment_pct,
                    horizontal_devolution_share: share,
                    def,
                }
            })
            .collect();

        let factions = samyukta_factions()
            .into_iter()
            .map(FactionRuntime::from_def)
            .collect();

        let mut persona_trust = BTreeMap::new();
        for p in samyukta_personas() {
            persona_trust.insert(p.id, p.initial_trust);
        }

        let start_q = match starting_act {
            CareerAct::Act1WardConstituency => 1,
            CareerAct::Act2MinisterOfStateAttached => 6,
            CareerAct::Act2MinisterOfStateIndependent => 10,
            CareerAct::Act3UnionCabinetOrCm => 11,
        };

        let mut state = Self {
            federation_name: "Republic of Samyukta".into(),
            jan_sabha_majority: 271,
            rajya_parishad_majority: 121,
            seed,
            rng: DeterministicRng::from_seed(seed),
            quarter: start_q,
            max_quarters: 20,
            action_points: 4,
            max_action_points: 4,
            act: starting_act,
            locale: Locale::En,
            theme: ThemeMode::Dark,
            compass: EthicalCompass {
                net_sreyas: 14,
                sreyas_choices: 3,
                preyas_choices: 1,
            },
            fiscal,
            party: PartyDdfState::default(),
            institutional_trust: 72.0,
            central_bank_trust: 74.0,
            press_pluralism: 68.0,
            data_credibility: 78.0,
            federal_friction: 54.0,
            public_mandate: 64.0,
            pm_backing: 62.0,
            court_challenge_risk: 14.0,
            youth_unemployment_triplet: IndicatorTriplet {
                ground_truth: 16.2,
                official_published: 16.2,
                media_perceived: 16.8,
            },
            states,
            factions,
            persona_trust,
            enacted_bills: Vec::new(),
            resolved_dossier_quarters: Vec::new(),
            verified_receipts: vec![
                VerifiedSimReceipt {
                    receipt_id: "Q4-88".into(),
                    quarter: 4,
                    key: "receipt:q4:theeradesham_monsoon_delay".into(),
                    summary: "Union delayed Rs 2,400 Cr monsoon flood relief transfer to Theeradesham by 90 days pending audit.".into(),
                    related_persona_ids: vec!["meera_nair".into(), "devika_menon".into()],
                    tags: vec!["fiscal".into(), "federalism".into(), "ST-01".into()],
                },
                VerifiedSimReceipt {
                    receipt_id: "Q5-14".into(),
                    quarter: 5,
                    key: "receipt:q5:union_cess_share".into(),
                    summary: "Non-shareable Union Cess Share rose to 18.3% of gross tax revenue, shrinking Article 270 divisible pool.".into(),
                    related_persona_ids: vec!["meera_nair".into(), "ananya_chatterjee".into(), "priya_krishnan".into()],
                    tags: vec!["cess".into(), "devolution".into()],
                },
            ],
            morning_gazette: Vec::new(),
            last_vote: None,
            ending: None,
        };
        state.refresh_gazette();
        state
    }

    /// Instantiates a deterministic campaign from a validated declarative `Innvt.MosScenarioMod.v1` pack.
    pub fn from_scenario_mod(
        seed: u64,
        starting_act: CareerAct,
        scenario: &ScenarioModV1,
    ) -> Result<Self, String> {
        scenario.validate().map_err(|e| e.to_string())?;
        let mut state = Self::new(seed, starting_act);
        state.federation_name = scenario.federation_name.clone();
        state.jan_sabha_majority = scenario.jan_sabha_majority;
        state.rajya_parishad_majority = scenario.rajya_parishad_majority;

        if let Some(fc) = scenario.fc_weights {
            state.fiscal.fc_weights = FinanceCommissionWeights {
                income_distance: fc.income_distance,
                population: fc.population,
                area: fc.area,
                forest_ecology: fc.forest_ecology,
                demographic_perf: fc.demographic_perf,
                tax_effort: fc.tax_effort,
            }
            .normalized();
        }

        let shares = compute_horizontal_devolution(&scenario.states, &state.fiscal.fc_weights);
        state.states = scenario
            .states
            .iter()
            .cloned()
            .map(|def| {
                let share = shares.get(&def.id).copied().unwrap_or(0.0);
                StateRuntime {
                    hdi: def.initial_hdi,
                    debt_to_gsdp_pct: def.initial_debt_to_gsdp_pct,
                    social_cohesion: def.initial_social_cohesion,
                    youth_unemployment_pct: def.initial_youth_unemployment_pct,
                    horizontal_devolution_share: share,
                    def,
                }
            })
            .collect();
        state.factions = scenario
            .factions
            .iter()
            .cloned()
            .map(FactionRuntime::from_def)
            .collect();
        state.refresh_gazette();
        Ok(state)
    }

    /// Previews a bill vote outcome deterministically without spending AP or mutating state.
    pub fn preview_bill_vote(&self, bill: &BillTemplate, route: BillRoute) -> VoteOutcome {
        simulate_bill_vote_with_thresholds(
            bill,
            route,
            &self.factions,
            self.federal_friction,
            self.jan_sabha_majority,
            self.rajya_parishad_majority,
        )
    }

    pub fn current_dossier(&self) -> Option<QuarterDossier> {
        campaign_dossiers_20q()
            .into_iter()
            .find(|d| d.quarter == self.quarter)
    }

    pub fn active_bill(&self) -> BillTemplate {
        let bills = campaign_bills();
        bills
            .iter()
            .find(|b| !self.enacted_bills.contains(&b.id))
            .cloned()
            .unwrap_or_else(|| bills[0].clone())
    }

    pub fn dual_key_unlocked(&self) -> bool {
        let devika = self
            .persona_trust
            .get("devika_menon")
            .copied()
            .unwrap_or(50.0);
        check_dual_key_concurrence(devika, self.public_mandate, self.pm_backing)
    }

    pub fn avg_social_cohesion(&self) -> f64 {
        let sum: f64 = self.states.iter().map(|s| s.social_cohesion).sum();
        sum / self.states.len().max(1) as f64
    }

    pub fn coalition_seats(&self) -> u16 {
        coalition_jan_sabha_seats(&self.factions)
    }

    pub fn refresh_gazette(&mut self) {
        self.morning_gazette = synthesize_morning_gazette(
            self.quarter,
            self.fiscal.cess_share_of_gross_tax * 100.0,
            self.fiscal.gdp_growth_pct,
            self.federal_friction,
            self.data_credibility,
        );
    }

    fn push_receipt(&mut self, key: &str, summary: String, personas: Vec<&str>, tags: Vec<&str>) {
        let id = format!("Q{}-{}", self.quarter, self.verified_receipts.len() + 1);
        self.verified_receipts.push(VerifiedSimReceipt {
            receipt_id: id,
            quarter: self.quarter,
            key: key.to_string(),
            summary,
            related_persona_ids: personas.into_iter().map(String::from).collect(),
            tags: tags.into_iter().map(String::from).collect(),
        });
    }

    fn spend_ap(&mut self, cost: u8) -> Result<(), String> {
        if self.ending.is_some() {
            return Err("campaign has already concluded".into());
        }
        if self.action_points < cost {
            return Err(format!(
                "insufficient Action Points: need {cost}, have {}",
                self.action_points
            ));
        }
        self.action_points -= cost;
        Ok(())
    }

    fn adjust_persona_trust(&mut self, id: &str, delta: f64) {
        if let Some(t) = self.persona_trust.get_mut(id) {
            *t = (*t + delta).clamp(0.0, 100.0);
        }
    }

    /// Applies one deterministic player action and returns a human-readable verified status note.
    pub fn apply_action(&mut self, action: PlayerAction) -> Result<String, String> {
        match action {
            PlayerAction::ResolveQuarterlyDossier { choose_sreyas } => {
                self.spend_ap(1)?;
                let dossier = self
                    .current_dossier()
                    .ok_or_else(|| "no dossier scheduled for current quarter".to_string())?;
                if self.resolved_dossier_quarters.contains(&self.quarter) {
                    self.action_points += 1;
                    return Err("current quarter dossier already resolved".into());
                }
                if dossier.requires_dual_key
                    && self.act == CareerAct::Act2MinisterOfStateAttached
                    && !self.dual_key_unlocked()
                {
                    self.action_points += 1;
                    return Err(
                        "Attached MoS Dual-Key blocked: Devika Menon trust < 55 and mandate override unmet".into(),
                    );
                }

                self.resolved_dossier_quarters.push(self.quarter);
                if choose_sreyas {
                    self.compass.record_sreyas(4);
                    self.institutional_trust = (self.institutional_trust + 3.5).min(100.0);
                    self.federal_friction = (self.federal_friction - 5.0).max(0.0);
                    self.data_credibility = (self.data_credibility + 2.5).min(100.0);
                    if let Some(ref sid) = dossier.affected_state_id
                        && let Some(st) = self.states.iter_mut().find(|s| &s.def.id == sid)
                    {
                        st.social_cohesion = (st.social_cohesion + 4.0).min(100.0);
                        st.hdi = (st.hdi + 0.004).min(0.95);
                    }
                    self.adjust_persona_trust(&dossier.lead_persona_id, 7.0);
                    let msg = format!(
                        "Q{} [{}] Sreyas enacted: {}",
                        self.quarter, dossier.code, dossier.sreyas_label.en
                    );
                    self.push_receipt(
                        &format!("receipt:q{}:dossier", self.quarter),
                        msg.clone(),
                        vec![&dossier.lead_persona_id, "kabir_kulkarni"],
                        vec!["dossier", "sreyas"],
                    );
                    Ok(msg)
                } else {
                    self.compass.record_preyas(4);
                    self.public_mandate = (self.public_mandate + 2.5).min(100.0);
                    self.institutional_trust = (self.institutional_trust - 5.0).max(0.0);
                    self.federal_friction = (self.federal_friction + 6.5).min(100.0);
                    self.youth_unemployment_triplet.official_published =
                        (self.youth_unemployment_triplet.official_published - 1.4).max(2.0);
                    self.adjust_persona_trust(&dossier.lead_persona_id, -6.0);
                    let msg = format!(
                        "Q{} [{}] Preyas enacted: {}",
                        self.quarter, dossier.code, dossier.preyas_label.en
                    );
                    self.push_receipt(
                        &format!("receipt:q{}:dossier", self.quarter),
                        msg.clone(),
                        vec![&dossier.lead_persona_id, "priya_krishnan"],
                        vec!["dossier", "preyas"],
                    );
                    Ok(msg)
                }
            }
            PlayerAction::VoteBill { bill_id, route } => {
                self.spend_ap(1)?;
                let bill = campaign_bills()
                    .into_iter()
                    .find(|b| b.id == bill_id)
                    .ok_or_else(|| format!("unknown bill `{bill_id}`"))?;
                if route == BillRoute::MoneyBillBypass && !bill.can_attempt_money_bill {
                    self.action_points += 1;
                    return Err("this constitutional bill cannot be certified as a Money Bill".into());
                }
                let outcome = simulate_bill_vote_with_thresholds(
                    &bill,
                    route,
                    &self.factions,
                    self.federal_friction,
                    self.jan_sabha_majority,
                    self.rajya_parishad_majority,
                );
                self.court_challenge_risk =
                    (self.court_challenge_risk + outcome.court_challenge_risk_delta).clamp(0.0, 100.0);
                self.institutional_trust =
                    (self.institutional_trust + outcome.institutional_trust_delta).clamp(0.0, 100.0);
                if route == BillRoute::MoneyBillBypass {
                    self.compass.record_preyas(5);
                } else {
                    self.compass.record_sreyas(3);
                }
                if outcome.passed {
                    if !self.enacted_bills.contains(&bill.id) {
                        self.enacted_bills.push(bill.id.clone());
                    }
                    self.fiscal.cess_share_of_gross_tax =
                        (self.fiscal.cess_share_of_gross_tax + bill.cess_delta_pct / 100.0).clamp(0.05, 0.30);
                    self.fiscal.quarterly_expenditure_lakh_cr += bill.fiscal_cost_lakh_cr / 4.0;
                    self.fiscal.recompute_derived(self.central_bank_trust);
                    self.institutional_trust =
                        (self.institutional_trust + bill.institutional_trust_delta).clamp(0.0, 100.0);
                    self.federal_friction =
                        (self.federal_friction + bill.federal_friction_delta).clamp(0.0, 100.0);
                    for st in &mut self.states {
                        st.social_cohesion = (st.social_cohesion + bill.cohesion_delta).clamp(0.0, 100.0);
                        st.hdi = (st.hdi + bill.hdi_delta).clamp(0.40, 0.96);
                    }
                }
                let summary = format!(
                    "Bill {} via {:?}: {} (Jan Sabha {} Ayes / {} Noes / {} Abstain; Rajya Parishad {} Ayes)",
                    bill.id,
                    route,
                    if outcome.passed { "PASSED" } else { "DEFEATED" },
                    outcome.jan_sabha_ayes,
                    outcome.jan_sabha_noes,
                    outcome.jan_sabha_abstain,
                    outcome.rajya_parishad_ayes
                );
                self.last_vote = Some(outcome);
                self.push_receipt(
                    &format!("receipt:q{}:bill:{}", self.quarter, bill.id),
                    summary.clone(),
                    vec!["vikramaditya_rao", "ananya_chatterjee", "kabir_kulkarni"],
                    vec!["parliament", "bill"],
                );
                self.refresh_gazette();
                Ok(summary)
            }
            PlayerAction::RebalanceFcWeights { delta_demographic_perf } => {
                self.apply_action(PlayerAction::AdjustFcWeightAxis {
                    axis: FcWeightAxis::DemographicPerf,
                    delta: delta_demographic_perf,
                })
            }
            PlayerAction::AdjustFcWeightAxis { axis, delta } => {
                self.spend_ap(1)?;
                self.fiscal.fc_weights.adjust_axis_vs_income(axis, delta);
                let defs: Vec<_> = self.states.iter().map(|s| s.def.clone()).collect();
                let shares = compute_horizontal_devolution(&defs, &self.fiscal.fc_weights);
                for st in &mut self.states {
                    st.horizontal_devolution_share = shares.get(&st.def.id).copied().unwrap_or(0.0);
                }
                if delta > 0.0 {
                    self.federal_friction = (self.federal_friction - 6.0).max(0.0);
                    self.adjust_persona_trust("meera_nair", 8.0);
                    self.adjust_persona_trust("raghavendra_singh", -4.5);
                    if let Some(fsa) = self.factions.iter_mut().find(|f| f.def.id == "FSA") {
                        fsa.loyalty = (fsa.loyalty + 6.0).min(100.0);
                    }
                } else {
                    self.adjust_persona_trust("meera_nair", -5.5);
                    self.adjust_persona_trust("raghavendra_singh", 6.5);
                }
                let lead_share = self
                    .states
                    .first()
                    .map_or(0.0, |s| s.horizontal_devolution_share * 100.0);
                let lead_name = self
                    .states
                    .first()
                    .map_or("State-1", |s| s.def.name.as_str());
                let msg = format!(
                    "16th FC {} adjusted {:+.1}% (DemPerf={:.1}%, Eco={:.1}%, Tax={:.1}%, IncDist={:.1}%): {} share now {:.2}%.",
                    axis.label(),
                    delta * 100.0,
                    self.fiscal.fc_weights.demographic_perf * 100.0,
                    self.fiscal.fc_weights.forest_ecology * 100.0,
                    self.fiscal.fc_weights.tax_effort * 100.0,
                    self.fiscal.fc_weights.income_distance * 100.0,
                    lead_name,
                    lead_share
                );
                self.push_receipt(
                    &format!("receipt:q{}:fc_rebalance", self.quarter),
                    msg.clone(),
                    vec!["meera_nair", "raghavendra_singh", "devika_menon"],
                    vec!["finance_commission", "devolution"],
                );
                self.refresh_gazette();
                Ok(msg)
            }
            PlayerAction::AdjustFuelExcise { delta_rs_per_litre } => {
                self.spend_ap(1)?;
                let cpi_delta = self.fiscal.adjust_fuel_excise(delta_rs_per_litre);
                self.fiscal.recompute_derived(self.central_bank_trust);
                if delta_rs_per_litre > 0.0 {
                    self.public_mandate = (self.public_mandate - 4.0).max(0.0);
                } else {
                    self.public_mandate = (self.public_mandate + 3.5).min(100.0);
                }
                let msg = format!(
                    "Fuel excise set to Rs {:.2}/L (retail Rs {:.2}/L, CPI delta {:+.2}%).",
                    self.fiscal.fuel_excise_rs_per_litre,
                    self.fiscal.retail_petrol_rs_per_litre(),
                    cpi_delta
                );
                self.push_receipt(
                    &format!("receipt:q{}:fuel_excise", self.quarter),
                    msg.clone(),
                    vec!["devika_menon", "nikhil_mathew"],
                    vec!["fuel", "cpi"],
                );
                Ok(msg)
            }
            PlayerAction::AdvanceDdfPillar { pillar } => {
                self.spend_ap(1)?;
                if !self.party.advance_pillar(pillar) {
                    self.action_points += 1;
                    return Err(format!("{} is already at Stage 3 (Constitutionalized)", pillar.title()));
                }
                self.compass.record_sreyas(3);
                self.institutional_trust = (self.institutional_trust + 2.5).min(100.0);
                self.adjust_persona_trust("zoya_siddiqui", 5.0);
                let msg = format!(
                    "Advanced {} to Stage {}/3 (Donor Independence {:.0}%, Youth {:.0}%).",
                    pillar.title(),
                    self.party.level_of(pillar),
                    self.party.donor_independence_ratio_pct,
                    self.party.youth_participation_pct
                );
                self.push_receipt(
                    &format!("receipt:q{}:ddf:{pillar:?}", self.quarter),
                    msg.clone(),
                    vec!["zoya_siddiqui", "harishchandra_verma", "justice_subramanian"],
                    vec!["party", "ddf"],
                );
                Ok(msg)
            }
            PlayerAction::ReleaseSpecialStateGrant { state_id, amount_crore } => {
                self.spend_ap(1)?;
                let amount_lakh_cr = (amount_crore / 100_000.0).clamp(0.005, 0.50);
                self.fiscal.quarterly_expenditure_lakh_cr += amount_lakh_cr;
                self.fiscal.recompute_derived(self.central_bank_trust);
                if let Some(st) = self.states.iter_mut().find(|s| s.def.id == state_id) {
                    st.debt_to_gsdp_pct = (st.debt_to_gsdp_pct - 1.2).max(5.0);
                    st.social_cohesion = (st.social_cohesion + 5.5).min(100.0);
                }
                self.federal_friction = (self.federal_friction - 6.0).max(0.0);
                self.adjust_persona_trust("meera_nair", 7.0);
                self.adjust_persona_trust("devika_menon", -2.0);
                let msg = format!(
                    "Released audited special grant of Rs {:.0} Cr to {} (Federal Friction {:.0}).",
                    amount_crore, state_id, self.federal_friction
                );
                self.push_receipt(
                    &format!("receipt:q{}:grant:{state_id}", self.quarter),
                    msg.clone(),
                    vec!["meera_nair", "devika_menon"],
                    vec!["grant", "federalism"],
                );
                Ok(msg)
            }
            PlayerAction::LaunchGrassrootsYatra => {
                self.spend_ap(1)?;
                self.public_mandate = (self.public_mandate + 5.5).min(100.0);
                self.youth_unemployment_triplet.media_perceived =
                    self.youth_unemployment_triplet.ground_truth;
                for st in &mut self.states {
                    st.social_cohesion = (st.social_cohesion + 2.5).min(100.0);
                }
                self.adjust_persona_trust("zoya_siddiqui", 5.0);
                self.adjust_persona_trust("nikhil_mathew", 6.0);
                let msg = "Completed cross-state Listening Yatra & Polis townhalls: media distortion narrowed.".to_string();
                self.push_receipt(
                    &format!("receipt:q{}:yatra", self.quarter),
                    msg.clone(),
                    vec!["zoya_siddiqui", "nikhil_mathew", "priya_krishnan"],
                    vec!["yatra", "media"],
                );
                Ok(msg)
            }
            PlayerAction::PublishRawStatistics => {
                self.spend_ap(1)?;
                self.compass.record_sreyas(3);
                self.youth_unemployment_triplet.official_published =
                    self.youth_unemployment_triplet.ground_truth;
                self.data_credibility = (self.data_credibility + 9.0).min(100.0);
                self.institutional_trust = (self.institutional_trust + 4.0).min(100.0);
                self.adjust_persona_trust("priya_krishnan", 8.0);
                let msg = format!(
                    "Published raw unedited labor & fiscal data transparently (Credibility {:.0}/100).",
                    self.data_credibility
                );
                self.push_receipt(
                    &format!("receipt:q{}:open_stats", self.quarter),
                    msg.clone(),
                    vec!["priya_krishnan", "kabir_kulkarni"],
                    vec!["transparency", "statistics"],
                );
                self.refresh_gazette();
                Ok(msg)
            }
            PlayerAction::ApplyAiHearingOutcome {
                persona_id,
                trust_delta,
                sreyas_delta,
                summary,
            } => {
                self.spend_ap(1)?;
                // Hard bounded determinism guard: AI rubric never escapes [-10, +10] trust or [-4, +4] compass
                let safe_trust = trust_delta.clamp(-10.0, 10.0);
                let safe_sreyas = sreyas_delta.clamp(-4, 4);
                self.adjust_persona_trust(&persona_id, safe_trust);
                if safe_sreyas >= 0 {
                    self.compass.record_sreyas(safe_sreyas);
                } else {
                    self.compass.record_preyas(safe_sreyas.abs());
                }
                self.push_receipt(
                    &format!("receipt:q{}:hearing:{persona_id}", self.quarter),
                    summary.clone(),
                    vec![&persona_id],
                    vec!["hearing", "ava_core"],
                );
                Ok(summary)
            }
            PlayerAction::EndQuarter => self.step_quarter(),
        }
    }

    fn step_quarter(&mut self) -> Result<String, String> {
        if self.ending.is_some() {
            return Err("campaign has already concluded".into());
        }

        // 1. Deterministic global crude & state debt/cohesion dynamics
        let crude_shock = self.rng.range_f64(-4.5, 4.5);
        let avg_coh = self.avg_social_cohesion();
        self.fiscal
            .step_quarter(avg_coh, self.central_bank_trust, crude_shock);

        // 2. Nonlinear audit-leak credibility reckoning if official stats diverged from ground truth
        let leak_shock = self.youth_unemployment_triplet.audit_leak_credibility_shock();
        if leak_shock > 0.0 {
            self.data_credibility = (self.data_credibility - leak_shock).max(0.0);
            self.public_mandate = (self.public_mandate - leak_shock * 0.5).max(0.0);
        }

        // 3. Federal friction responds to non-shareable cess share > 12%
        if self.fiscal.cess_share_of_gross_tax > 0.14 {
            self.federal_friction = (self.federal_friction + 2.0).min(100.0);
        } else {
            self.federal_friction = (self.federal_friction - 1.5).max(0.0);
        }

        // 4. Career Act promotion milestone at Q10 -> Independent Charge / Q11 -> Cabinet
        if self.quarter == 9 && self.act == CareerAct::Act2MinisterOfStateAttached && self.dual_key_unlocked() {
            self.act = CareerAct::Act2MinisterOfStateIndependent;
        } else if self.quarter == 10 && self.act == CareerAct::Act2MinisterOfStateIndependent {
            self.act = CareerAct::Act3UnionCabinetOrCm;
        }

        // 5. Check mid-term Floor Test / Crisis termination conditions
        if self.coalition_seats() < self.jan_sabha_majority {
            self.ending = Some(CampaignEnding::FallOfTheHouse);
            return Ok(format!(
                "Campaign ended at Q{}: {}",
                self.quarter,
                CampaignEnding::FallOfTheHouse.title()
            ));
        }
        if self.court_challenge_risk >= 85.0 || self.fiscal.union_debt_to_gdp_pct() >= 92.0 {
            self.ending = Some(CampaignEnding::ConstitutionalCrisis);
            return Ok(format!(
                "Campaign ended at Q{}: {}",
                self.quarter,
                CampaignEnding::ConstitutionalCrisis.title()
            ));
        }

        // 6. Final Term Reckoning after Q20
        if self.quarter >= self.max_quarters {
            let ending = self.evaluate_final_ending();
            self.ending = Some(ending);
            return Ok(format!("Term Complete (Q20): {}", ending.title()));
        }

        self.quarter += 1;
        self.action_points = self.max_action_points;
        self.refresh_gazette();
        Ok(format!(
            "Advanced to Q{} (GDP {:.1}%, Debt/GDP {:.1}%, Federal Friction {:.0})",
            self.quarter,
            self.fiscal.gdp_growth_pct,
            self.fiscal.union_debt_to_gdp_pct(),
            self.federal_friction
        ))
    }

    fn evaluate_final_ending(&self) -> CampaignEnding {
        if self.party.constitutionalized_pillars() >= 5 && self.party.youth_participation_pct >= 65.0
        {
            CampaignEnding::ReformerOfTheRepublic
        } else if self.institutional_trust >= 70.0
            && self.compass.net_sreyas >= 10
            && self.fiscal.union_debt_to_gdp_pct() < 75.0
        {
            CampaignEnding::ConstitutionalStatesperson
        } else if self.institutional_trust < 45.0 && self.public_mandate >= 55.0 {
            CampaignEnding::IronCentralizer
        } else if self.public_mandate < 38.0 {
            CampaignEnding::FallOfTheHouse
        } else {
            CampaignEnding::CoalitionCaretaker
        }
    }
}
