#![forbid(unsafe_code)]

use mos_core::ProvenanceRing;
use serde::{Deserialize, Serialize};

/// Tracks the gap between Ground Truth (`[T]`), Official Publication, and Media Perception (`[A]`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct IndicatorTriplet {
    pub ground_truth: f64,
    pub official_published: f64,
    pub media_perceived: f64,
}

impl IndicatorTriplet {
    pub fn aligned(value: f64) -> Self {
        Self {
            ground_truth: value,
            official_published: value,
            media_perceived: value,
        }
    }

    pub fn opacity_gap(&self) -> f64 {
        (self.ground_truth - self.official_published).abs()
    }

    /// Computes nonlinear credibility shock when suppressed/distorted official data leaks via audit.
    pub fn audit_leak_credibility_shock(&self) -> f64 {
        let gap = self.opacity_gap();
        if gap <= 0.5 {
            0.0
        } else {
            ((gap - 0.5) * (gap - 0.5) * 2.2).min(24.0)
        }
    }
}

/// One front-page Morning Gazette item explicitly tagged with `MemKernel` provenance (`[T]` vs `[A]`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GazetteHeadline {
    pub outlet: String,
    pub ring: ProvenanceRing,
    pub headline: String,
    pub footnote: String,
}

/// Synthesizes the 3 competing Morning Gazette stories directly from live simulation indicators.
pub fn synthesize_morning_gazette(
    quarter: u8,
    cess_share_pct: f64,
    gdp_growth_pct: f64,
    federal_friction: f64,
    data_credibility: f64,
) -> Vec<GazetteHeadline> {
    vec![
        GazetteHeadline {
            outlet: "OFFICIAL BULLETIN".into(),
            ring: ProvenanceRing::AssistantExternal,
            headline: format!(
                "“Q{quarter} Union tax momentum holds at {gdp_growth_pct:.1}% GDP as flagship highway capex accelerates.”"
            ),
            footnote: "Press Spin · Omits Cess Share & State Debt".into(),
        },
        GazetteHeadline {
            outlet: "INDEPENDENT CHRONICLE".into(),
            ring: ProvenanceRing::ToolSystem,
            headline: format!(
                "“CSA Audit Q{quarter}: Non-shareable Union cesses stand at {cess_share_pct:.1}%; data credibility index at {data_credibility:.0}/100.”"
            ),
            footnote: "Verified Audit Receipt [T]".into(),
        },
        GazetteHeadline {
            outlet: "OPPOSITION MIRROR".into(),
            ring: ProvenanceRing::AssistantExternal,
            headline: if federal_friction >= 55.0 {
                format!(
                    "“Federal friction hits {federal_friction:.0}/100 — high-HDI states warn of devolution squeeze.”"
                )
            } else {
                format!(
                    "“Opposition demands Question Hour scrutiny on Q{quarter} household fuel & youth job trends.”"
                )
            },
            footnote: "Partisan Framing · Isolated in [A]".into(),
        },
    ]
}
