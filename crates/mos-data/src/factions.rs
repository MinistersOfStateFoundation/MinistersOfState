#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

/// 4D ideological coordinate vector in `[-1.0, 1.0]^4`:
/// `[fiscal_welfare (+welfare / -austerity), federal_autonomy (+states / -central),
///   market_openness (+private / -public_sector), institutional_checks (+independent / -executive)]`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct IdeologyVector {
    pub fiscal_welfare: f64,
    pub federal_autonomy: f64,
    pub market_openness: f64,
    pub institutional_checks: f64,
}

impl IdeologyVector {
    /// Returns normalized alignment in `[0.0, 1.0]` between two ideological vectors.
    pub fn alignment(&self, other: &Self) -> f64 {
        let d0 = self.fiscal_welfare - other.fiscal_welfare;
        let d1 = self.federal_autonomy - other.federal_autonomy;
        let d2 = self.market_openness - other.market_openness;
        let d3 = self.institutional_checks - other.institutional_checks;
        let dist = (d0 * d0 + d1 * d1 + d2 * d2 + d3 * d3).sqrt();
        // Max Euclidean distance in [-1, 1]^4 is 4.0
        (1.0 - (dist / 4.0)).clamp(0.0, 1.0)
    }
}

/// Symmetrical, steel-manned political faction in the Republic of Samyukta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FactionDefinition {
    pub id: String,
    pub short_name: String,
    pub full_name: String,
    pub ideology: IdeologyVector,
    pub jan_sabha_seats: u16,
    pub rajya_parishad_seats: u16,
    pub in_ruling_coalition: bool,
    pub initial_loyalty: f64,
    pub whip_discipline: f64,
    pub core_strength: String,
    pub systemic_risk: String,
}

/// Returns the 5 symmetrical, steel-manned factions totaling `540` Jan Sabha and `240` Rajya Parishad seats.
pub fn samyukta_factions() -> Vec<FactionDefinition> {
    vec![
        FactionDefinition {
            id: "SCC".into(),
            short_name: "SCC".into(),
            full_name: "Samyukta Civic Congress".into(),
            ideology: IdeologyVector {
                fiscal_welfare: 0.45,
                federal_autonomy: 0.35,
                market_openness: 0.15,
                institutional_checks: 0.65,
            },
            jan_sabha_seats: 182,
            rajya_parishad_seats: 78,
            in_ruling_coalition: true,
            initial_loyalty: 78.0,
            whip_discipline: 0.86,
            core_strength: "Constitutional pluralism, rural safety nets, and broad coalition consensus.".into(),
            systemic_risk: "Vulnerable to patronage oligarchy unless reformed via the 6-pillar DDF.".into(),
        },
        FactionDefinition {
            id: "FSA".into(),
            short_name: "FSA".into(),
            full_name: "Federal States Alliance".into(),
            ideology: IdeologyVector {
                fiscal_welfare: 0.30,
                federal_autonomy: 0.90,
                market_openness: 0.30,
                institutional_checks: 0.45,
            },
            jan_sabha_seats: 138,
            rajya_parishad_seats: 64,
            in_ruling_coalition: true,
            initial_loyalty: 62.0,
            whip_discipline: 0.72,
            core_strength: "Champions state fiscal autonomy, regional equity, and linguistic federalism.".into(),
            systemic_risk: "Coalition bargaining volatility when central cesses squeeze state budgets.".into(),
        },
        FactionDefinition {
            id: "BCF".into(),
            short_name: "BCF".into(),
            full_name: "Bharatiya Cultural Front".into(),
            ideology: IdeologyVector {
                fiscal_welfare: 0.10,
                federal_autonomy: -0.65,
                market_openness: 0.60,
                institutional_checks: -0.25,
            },
            jan_sabha_seats: 164,
            rajya_parishad_seats: 72,
            in_ruling_coalition: false,
            initial_loyalty: 24.0,
            whip_discipline: 0.94,
            core_strength: "Disciplined legislative execution, national infrastructure corridors, and unified welfare.".into(),
            systemic_risk: "Federal centralization friction and social-cohesion strain if institutional checks weaken.".into(),
        },
        FactionDefinition {
            id: "UWPF".into(),
            short_name: "UWPF".into(),
            full_name: "United Workers & Peasants Front".into(),
            ideology: IdeologyVector {
                fiscal_welfare: 0.90,
                federal_autonomy: 0.55,
                market_openness: -0.75,
                institutional_checks: 0.50,
            },
            jan_sabha_seats: 36,
            rajya_parishad_seats: 16,
            in_ruling_coalition: false,
            initial_loyalty: 42.0,
            whip_discipline: 0.91,
            core_strength: "Public healthcare, universal literacy, labor rights, and disciplined grassroots cadre.".into(),
            systemic_risk: "Elevated debt-to-GSDP fiscal drag and cautious private capital inflows.".into(),
        },
        FactionDefinition {
            id: "NYRM".into(),
            short_name: "NYRM".into(),
            full_name: "Nava Yuva Reform Movement".into(),
            ideology: IdeologyVector {
                fiscal_welfare: 0.25,
                federal_autonomy: 0.45,
                market_openness: 0.40,
                institutional_checks: 0.90,
            },
            jan_sabha_seats: 20,
            rajya_parishad_seats: 10,
            in_ruling_coalition: false,
            initial_loyalty: 54.0,
            whip_discipline: 0.68,
            core_strength: "Youth mobilization, RTI transparency, Polis digital deliberation, and anti-corruption focus.".into(),
            systemic_risk: "Limited administrative bench depth and rapid factional splits under pressure.".into(),
        },
    ]
}
