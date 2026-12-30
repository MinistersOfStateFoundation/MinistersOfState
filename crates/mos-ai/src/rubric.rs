#![forbid(unsafe_code)]

//! Bounded 5-axis Parliamentary Speech & Policy Proposal Rubric (`SystemOneRubricPayload`
//! contract with deterministic Apache-2.0 offline evaluator).
//!
//! **Hard Invariant:** AI rubric output NEVER directly mutates treasury balances or seat counts —
//! it produces strictly bounded scores (`[-3.0, +3.0]` per axis) converted into safe `mos-sim`
//! trust & Sreyas/Preyas persuasion deltas.

use serde::{Deserialize, Serialize};

/// One structured scoring criterion passed to pluggable local/BYOK or Innvt Official AI backends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemOneQuestionSpec {
    pub id: String,
    pub instructions: String,
    pub criterion_description: String,
}

/// Public Apache-2.0 rubric payload contract consumed by `AiBackendProvider` implementations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemOneRubricPayload {
    pub model: String,
    pub state: String,
    pub questions: Vec<SystemOneQuestionSpec>,
}

/// 5-axis rubric score returned for player free-text statements in AI Cabinet Hearings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeechRubricScore {
    pub constitutional_grounding: f64,
    pub federal_empathy: f64,
    pub fiscal_realism: f64,
    pub democratic_accountability: f64,
    pub rhetorical_clarity: f64,
    pub backend_used: String,
}

impl SpeechRubricScore {
    pub fn clamp_bounded(mut self) -> Self {
        self.constitutional_grounding = self.constitutional_grounding.clamp(-3.0, 3.0);
        self.federal_empathy = self.federal_empathy.clamp(-3.0, 3.0);
        self.fiscal_realism = self.fiscal_realism.clamp(-3.0, 3.0);
        self.democratic_accountability = self.democratic_accountability.clamp(-3.0, 3.0);
        self.rhetorical_clarity = self.rhetorical_clarity.clamp(-3.0, 3.0);
        self
    }

    /// Converts the 5 bounded rubric axes into a deterministic `mos-sim` persona trust delta in `[-10.0, +10.0]`.
    pub fn to_bounded_trust_delta(&self) -> f64 {
        let avg = (self.constitutional_grounding
            + self.federal_empathy
            + self.fiscal_realism
            + self.democratic_accountability
            + self.rhetorical_clarity)
            / 5.0;
        (avg * 3.2).clamp(-10.0, 10.0)
    }

    /// Converts constitutional & accountability scores into a bounded Sreyas/Preyas compass step in `[-4, +4]`.
    pub fn to_bounded_sreyas_delta(&self) -> i32 {
        let raw = (self.constitutional_grounding + self.democratic_accountability) * 0.75;
        (raw.round() as i32).clamp(-4, 4)
    }
}

/// Builds a canonical 5-axis `SystemOneRubricPayload` usable by any `AiBackendProvider`
/// (BYOK local model or external Innvt Official `ava.h` C-ABI bridge).
pub fn build_rubric_payload(statement: &str, context_brief: &str) -> SystemOneRubricPayload {
    let q = |id: &str, instructions: &str, desc: &str| SystemOneQuestionSpec {
        id: id.to_string(),
        instructions: instructions.to_string(),
        criterion_description: desc.to_string(),
    };
    SystemOneRubricPayload {
        model: "d1-omni-2b-q4km".to_string(),
        state: format!(
            "Parliamentary Cabinet Hearing Context:\n{context_brief}\n\nMinister Statement:\n{statement}"
        ),
        questions: vec![
            q(
                "constitutional_grounding",
                "Rate constitutional and statutory grounding of this ministerial proposal.",
                "Alignment with Articles 110, 270, 280, and FRBM rules",
            ),
            q(
                "federal_empathy",
                "Rate fairness and empathy toward State fiscal autonomy and federal equity.",
                "Respect for high-HDI & lagging state fiscal balance",
            ),
            q(
                "fiscal_realism",
                "Rate fiscal realism with respect to FRBM debt, deficits, and audited funding.",
                "Deficit discipline and audited ring-fenced transfers",
            ),
            q(
                "democratic_accountability",
                "Rate institutional transparency, auditability, and parliamentary accountability.",
                "RTI, CSA audit independence, and floor scrutiny",
            ),
            q(
                "rhetorical_clarity",
                "Rate clarity and constructiveness of the parliamentary statement.",
                "Clear, constructive, evidence-grounded parliamentary speech",
            ),
        ],
    }
}

/// Deterministic offline rubric evaluator (default Apache-2.0 zero-weight evaluator).
pub fn evaluate_speech_deterministic(statement: &str) -> SpeechRubricScore {
    let lower = statement.to_lowercase();
    let score_terms = |pos: &[&str], neg: &[&str]| -> f64 {
        let p = pos.iter().filter(|k| lower.contains(**k)).count() as f64;
        let n = neg.iter().filter(|k| lower.contains(**k)).count() as f64;
        (0.6 + p * 0.75 - n * 0.9).clamp(-3.0, 3.0)
    };

    let clarity = match statement.split_whitespace().count() {
        0..=4 => -0.5,
        5..=14 => 1.1,
        15..=65 => 2.2,
        _ => 1.7,
    };

    SpeechRubricScore {
        constitutional_grounding: score_terms(
            &["article", "constitution", "parliament", "ordinary bill", "federal", "audit", "ndrf"],
            &["bypass", "ignore court", "suppress", "money bill"],
        ),
        federal_empathy: score_terms(
            &["state", "devolution", "theeradesham", "hdi", "demographic", "relief", "flood", "fair"],
            &["centralize", "punish", "freeze", "cap only"],
        ),
        fiscal_realism: score_terms(
            &["frbm", "audited", "ring-fence", "budget", "fiscal", "yield", "deficit", "crore"],
            &["unlimited", "print money", "unfunded"],
        ),
        democratic_accountability: score_terms(
            &["transparent", "rti", "csa", "cag", "omov", "committee", "public", "publish"],
            &["hide", "delay report", "opaque", "secret"],
        ),
        rhetorical_clarity: clarity,
        backend_used: "deterministic-bounded-rubric (oss-local)".into(),
    }
    .clamp_bounded()
}
