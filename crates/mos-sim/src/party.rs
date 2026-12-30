#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

/// The 6 Pillars of the Democratic Decentralisation Framework (`DDF v1.0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DdfPillar {
    SovereigntyVotingOmov,
    ConvergenceCoPresidency,
    ImpactMeritScorecard,
    PolisDialogueListening,
    FiscalTransparencyLocalDao,
    SelfCorrectionAndEnterprises,
}

impl DdfPillar {
    pub const ALL: [DdfPillar; 6] = [
        Self::SovereigntyVotingOmov,
        Self::ConvergenceCoPresidency,
        Self::ImpactMeritScorecard,
        Self::PolisDialogueListening,
        Self::FiscalTransparencyLocalDao,
        Self::SelfCorrectionAndEnterprises,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::SovereigntyVotingOmov => "Pillar 01 · Sovereignty Voting Stack (OMOV)",
            Self::ConvergenceCoPresidency => "Pillar 02 · Convergence Co-Presidency & Senate",
            Self::ImpactMeritScorecard => "Pillar 03 · Impact Merit Scorecard",
            Self::PolisDialogueListening => "Pillar 04 · Polis Dialogue Listening",
            Self::FiscalTransparencyLocalDao => "Pillar 05 · Fiscal Transparency & Local-DAO 70/30",
            Self::SelfCorrectionAndEnterprises => "Pillar 06 · Self-Correction & Social Enterprises",
        }
    }
}

/// Automatic Performance-Linked Tenure zones under DDF Pillar 3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MeritZone {
    /// Top 20% (`>= 80.0`): automatic +2 year extension & ticket priority.
    Green,
    /// Middle 60% (`40.0..80.0`): contested re-election if 20% cadre petition.
    Yellow,
    /// Bottom 20% (`< 40.0`): automatic Recall vote scheduled by Independent Election Authority.
    Red,
}

/// Weighted Impact Merit Scorecard (`25% + 20% + 25% + 15% + 15% = 100%`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MeritScorecardInput {
    pub mobilisation: f64,
    pub engagement: f64,
    pub outreach: f64,
    pub small_donors: f64,
    pub mentorship: f64,
}

impl MeritScorecardInput {
    pub fn composite_score(&self) -> f64 {
        (0.25 * self.mobilisation
            + 0.20 * self.engagement
            + 0.25 * self.outreach
            + 0.15 * self.small_donors
            + 0.15 * self.mentorship)
            .clamp(0.0, 100.0)
    }

    pub fn classify_zone(&self) -> MeritZone {
        let s = self.composite_score();
        if s >= 80.0 {
            MeritZone::Green
        } else if s >= 40.0 {
            MeritZone::Yellow
        } else {
            MeritZone::Red
        }
    }
}

/// Live party organization & internal democratization state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PartyDdfState {
    pub omov_level: u8,
    pub convergence_level: u8,
    pub merit_level: u8,
    pub polis_level: u8,
    pub local_dao_level: u8,
    pub self_correction_level: u8,
    pub verified_active_cadre_millions: f64,
    pub donor_independence_ratio_pct: f64,
    pub youth_participation_pct: f64,
    pub senior_boss_resistance: f64,
    pub player_merit_score: f64,
    pub active_recalls: u16,
}

impl Default for PartyDdfState {
    fn default() -> Self {
        Self {
            omov_level: 1,
            convergence_level: 2,
            merit_level: 1,
            polis_level: 1,
            local_dao_level: 1,
            self_correction_level: 1,
            verified_active_cadre_millions: 1.42,
            donor_independence_ratio_pct: 64.0,
            youth_participation_pct: 48.0,
            senior_boss_resistance: 34.0,
            player_merit_score: 82.5,
            active_recalls: 2,
        }
    }
}

impl PartyDdfState {
    pub fn level_of(&self, pillar: DdfPillar) -> u8 {
        match pillar {
            DdfPillar::SovereigntyVotingOmov => self.omov_level,
            DdfPillar::ConvergenceCoPresidency => self.convergence_level,
            DdfPillar::ImpactMeritScorecard => self.merit_level,
            DdfPillar::PolisDialogueListening => self.polis_level,
            DdfPillar::FiscalTransparencyLocalDao => self.local_dao_level,
            DdfPillar::SelfCorrectionAndEnterprises => self.self_correction_level,
        }
    }

    pub fn constitutionalized_pillars(&self) -> usize {
        DdfPillar::ALL
            .iter()
            .filter(|&&p| self.level_of(p) >= 3)
            .count()
    }

    pub fn player_zone(&self) -> MeritZone {
        if self.player_merit_score >= 80.0 {
            MeritZone::Green
        } else if self.player_merit_score >= 40.0 {
            MeritZone::Yellow
        } else {
            MeritZone::Red
        }
    }

    /// Advances a DDF pillar by +1 stage (`max 3`), returning `true` if upgraded.
    pub fn advance_pillar(&mut self, pillar: DdfPillar) -> bool {
        let slot = match pillar {
            DdfPillar::SovereigntyVotingOmov => &mut self.omov_level,
            DdfPillar::ConvergenceCoPresidency => &mut self.convergence_level,
            DdfPillar::ImpactMeritScorecard => &mut self.merit_level,
            DdfPillar::PolisDialogueListening => &mut self.polis_level,
            DdfPillar::FiscalTransparencyLocalDao => &mut self.local_dao_level,
            DdfPillar::SelfCorrectionAndEnterprises => &mut self.self_correction_level,
        };
        if *slot >= 3 {
            return false;
        }
        *slot += 1;
        match pillar {
            DdfPillar::SovereigntyVotingOmov => {
                self.verified_active_cadre_millions += 0.35;
                self.senior_boss_resistance = (self.senior_boss_resistance + 8.0).min(100.0);
            }
            DdfPillar::ConvergenceCoPresidency => {
                self.youth_participation_pct = (self.youth_participation_pct + 7.5).min(95.0);
                self.senior_boss_resistance = (self.senior_boss_resistance - 6.0).max(0.0);
            }
            DdfPillar::ImpactMeritScorecard => {
                self.player_merit_score = (self.player_merit_score + 4.0).min(100.0);
                self.active_recalls += 1;
            }
            DdfPillar::PolisDialogueListening => {
                self.youth_participation_pct = (self.youth_participation_pct + 5.0).min(95.0);
            }
            DdfPillar::FiscalTransparencyLocalDao => {
                self.donor_independence_ratio_pct =
                    (self.donor_independence_ratio_pct + 10.0).min(98.0);
            }
            DdfPillar::SelfCorrectionAndEnterprises => {
                self.verified_active_cadre_millions += 0.25;
                self.donor_independence_ratio_pct =
                    (self.donor_independence_ratio_pct + 5.0).min(98.0);
            }
        }
        true
    }
}
