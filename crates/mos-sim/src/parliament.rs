#![forbid(unsafe_code)]

use mos_data::{BillTemplate, FactionDefinition};
use serde::{Deserialize, Serialize};

/// Legislative chamber certification route.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BillRoute {
    /// Ordinary Bill: requires both Jan Sabha (>= 271) and Rajya Parishad (>= 121).
    Ordinary,
    /// Contested Money Bill (Article 110): bypasses Rajya Parishad, adding Court challenge risk & trust penalty.
    MoneyBillBypass,
}

/// Live parliamentary faction runtime state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FactionRuntime {
    pub def: FactionDefinition,
    pub loyalty: f64,
    pub whip_defiance: f64,
    pub in_coalition: bool,
}

impl FactionRuntime {
    pub fn from_def(def: FactionDefinition) -> Self {
        let loyalty = def.initial_loyalty;
        let in_coalition = def.in_ruling_coalition;
        Self {
            def,
            loyalty,
            whip_defiance: 0.08,
            in_coalition,
        }
    }
}

/// Detailed result of a Jan Sabha + Rajya Parishad division vote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoteOutcome {
    pub bill_id: String,
    pub route: BillRoute,
    pub jan_sabha_ayes: u16,
    pub jan_sabha_noes: u16,
    pub jan_sabha_abstain: u16,
    pub rajya_parishad_ayes: u16,
    pub rajya_parishad_noes: u16,
    pub passed: bool,
    pub court_challenge_risk_delta: f64,
    pub institutional_trust_delta: f64,
    pub faction_breakdown: Vec<(String, u16, u16, u16)>,
}

/// Attached Minister of State Dual-Key concurrence gate (`Act II`).
pub fn check_dual_key_concurrence(
    senior_minister_trust: f64,
    public_mandate: f64,
    pm_backing: f64,
) -> bool {
    senior_minister_trust >= 55.0 || (public_mandate >= 72.0 && pm_backing >= 60.0)
}

/// Simulates a deterministic parliamentary division vote respecting 10th Schedule whip mechanics
/// using Republic of Samyukta defaults (`271` Jan Sabha / `121` Rajya Parishad majority).
pub fn simulate_bill_vote(
    bill: &BillTemplate,
    route: BillRoute,
    factions: &[FactionRuntime],
    federal_friction: f64,
) -> VoteOutcome {
    simulate_bill_vote_with_thresholds(bill, route, factions, federal_friction, 271, 121)
}

/// Simulates a deterministic parliamentary division vote with scenario-defined chamber majorities.
pub fn simulate_bill_vote_with_thresholds(
    bill: &BillTemplate,
    route: BillRoute,
    factions: &[FactionRuntime],
    federal_friction: f64,
    js_majority: u16,
    rp_majority: u16,
) -> VoteOutcome {
    let mut js_ayes: u16 = 0;
    let mut js_noes: u16 = 0;
    let mut js_abs: u16 = 0;
    let mut rp_ayes: u16 = 0;
    let mut rp_noes: u16 = 0;
    let mut breakdown = Vec::with_capacity(factions.len());

    let friction_penalty = ((federal_friction - 50.0).max(0.0) / 100.0) * 0.25;

    for f in factions {
        let base_align = f.def.ideology.alignment(&bill.ideology);
        let loyalty_term = (f.loyalty / 100.0) * 0.35;
        let coalition_boost = if f.in_coalition { 0.18 } else { -0.18 };
        let money_bill_penalty = if route == BillRoute::MoneyBillBypass && !f.in_coalition {
            0.15
        } else {
            0.0
        };
        let support = (base_align * 0.55 + loyalty_term + coalition_boost
            - f.whip_defiance * 0.40
            - friction_penalty
            - money_bill_penalty)
            .clamp(0.0, 1.0);

        let js_total = f.def.jan_sabha_seats;
        let rp_total = f.def.rajya_parishad_seats;

        // 10th Schedule Anti-Defection Whip: party votes mostly as a bloc unless internal split/abstain risk fires
        let (f_ayes, f_abs, f_noes) = if f.in_coalition && support >= 0.48 {
            let swing = if f.loyalty < 65.0 {
                ((js_total as f64) * ((65.0 - f.loyalty) / 150.0)).round() as u16
            } else {
                0
            };
            (js_total.saturating_sub(swing), swing, 0)
        } else if !f.in_coalition && support >= 0.66 {
            let ayes = ((js_total as f64) * support).round() as u16;
            let rem = js_total.saturating_sub(ayes);
            (ayes, rem / 3, rem - rem / 3)
        } else if support >= 0.42 {
            let abs = ((js_total as f64) * 0.15).round() as u16;
            (0, abs, js_total.saturating_sub(abs))
        } else {
            (0, 0, js_total)
        };

        let r_ayes = if f_ayes > f_noes {
            ((rp_total as f64) * (f_ayes as f64 / js_total.max(1) as f64)).round() as u16
        } else {
            0
        };
        let r_noes = rp_total.saturating_sub(r_ayes);

        js_ayes += f_ayes;
        js_abs += f_abs;
        js_noes += f_noes;
        rp_ayes += r_ayes;
        rp_noes += r_noes;
        breakdown.push((f.def.id.clone(), f_ayes, f_abs, f_noes));
    }

    let js_pass = js_ayes >= js_majority;
    let rp_pass = rp_ayes >= rp_majority;
    let (passed, court_risk, trust_delta) = match route {
        BillRoute::Ordinary => (js_pass && rp_pass, 0.0, if js_pass && rp_pass { 4.0 } else { 0.0 }),
        BillRoute::MoneyBillBypass => (js_pass, 12.0, -6.0),
    };

    VoteOutcome {
        bill_id: bill.id.clone(),
        route,
        jan_sabha_ayes: js_ayes,
        jan_sabha_noes: js_noes,
        jan_sabha_abstain: js_abs,
        rajya_parishad_ayes: rp_ayes,
        rajya_parishad_noes: rp_noes,
        passed,
        court_challenge_risk_delta: court_risk,
        institutional_trust_delta: trust_delta,
        faction_breakdown: breakdown,
    }
}

/// Evaluates whether the ruling coalition survives a Jan Sabha Floor Test (`>= 271` seats).
pub fn coalition_jan_sabha_seats(factions: &[FactionRuntime]) -> u16 {
    factions
        .iter()
        .filter(|f| f.in_coalition && f.loyalty >= 30.0)
        .map(|f| f.def.jan_sabha_seats)
        .sum()
}
