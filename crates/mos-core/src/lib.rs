#![forbid(unsafe_code)]

//! Core domain identifiers, design palette tokens (verified 1:1 with Figma `w4jEVERtwwGCdQ8BHdsLks`),
//! deterministic PRNG, IEEE CRC-32 save integrity, and `Innvt.CivicConcepts.v1` schema types.

use serde::{Deserialize, Serialize};

/// Canonical `Innvt.CivicConcepts.v1` schema identifier shared read-only with Rashtreeya.
pub const CIVIC_CONCEPTS_SCHEMA_V1: &str = "Innvt.CivicConcepts.v1";

/// Supported v1 launch languages (`MOS-Q5`: English, Malayalam, Hindi).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Locale {
    #[default]
    En,
    Ml,
    Hi,
}

impl Locale {
    pub const ALL: [Locale; 3] = [Locale::En, Locale::Ml, Locale::Hi];

    pub fn bcp47(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ml => "ml",
            Self::Hi => "hi",
        }
    }

    pub fn native_label(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Ml => "മലയാളം",
            Self::Hi => "हिन्दी",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::En => Self::Ml,
            Self::Ml => Self::Hi,
            Self::Hi => Self::En,
        }
    }
}

/// Active visual theme mode matching Figma `Semantic Color` (`Dark` Cabinet Obsidian vs `Light` Gazette Parchment).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

impl ThemeMode {
    pub fn toggle(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }

    pub fn badge_label(self) -> &'static str {
        match self {
            Self::Dark => "DARK · OBSIDIAN",
            Self::Light => "LIGHT · PARCHMENT",
        }
    }
}

/// RGBA color triplet (`0.0..=1.0`) matching Figma `MinisterOfState` (`w4jEVERtwwGCdQ8BHdsLks`) WCAG AA/AAA tokens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RgbaColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl RgbaColor {
    pub const fn from_hex(rgb: u32, a: f32) -> Self {
        Self {
            r: ((rgb >> 16) & 0xFF) as f32 / 255.0,
            g: ((rgb >> 8) & 0xFF) as f32 / 255.0,
            b: (rgb & 0xFF) as f32 / 255.0,
            a,
        }
    }

    /// W3C WCAG 2.1 relative luminance `L` in `[0.0, 1.0]` for sRGB color channels.
    pub fn relative_luminance(self) -> f64 {
        let lin = |c: f32| -> f64 {
            let v = f64::from(c.clamp(0.0, 1.0));
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(self.r) + 0.7152 * lin(self.g) + 0.0722 * lin(self.b)
    }

    /// W3C WCAG 2.1 contrast ratio `(L1 + 0.05) / (L2 + 0.05)` in `[1.0, 21.0]`.
    pub fn contrast_ratio(self, other: Self) -> f64 {
        let l1 = self.relative_luminance();
        let l2 = other.relative_luminance();
        let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
        (hi + 0.05) / (lo + 0.05)
    }
}

/// Resolved semantic color palette for `Dark` (Cabinet Obsidian) and `Light` (Constitutional Gazette Parchment).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SemanticPalette {
    pub bg_canvas: RgbaColor,
    pub bg_surface_solid: RgbaColor,
    pub bg_surface_elevated: RgbaColor,
    pub border_hairline: RgbaColor,
    pub border_strong: RgbaColor,
    pub text_primary: RgbaColor,
    pub text_secondary: RgbaColor,
    pub text_on_accent: RgbaColor,
    pub chamber_emerald: RgbaColor,
    pub seal_bronze: RgbaColor,
    pub rajya_crimson: RgbaColor,
    pub judiciary_slate: RgbaColor,
    pub trust_ring_a: RgbaColor,
    pub tint_emerald: RgbaColor,
    pub tint_bronze: RgbaColor,
    pub tint_crimson: RgbaColor,
    pub tint_judiciary: RgbaColor,
    pub tint_ring_a: RgbaColor,
}

impl SemanticPalette {
    pub const DARK: Self = Self {
        bg_canvas: RgbaColor::from_hex(0x0B0F0E, 1.0),
        bg_surface_solid: RgbaColor::from_hex(0x131A18, 1.0),
        bg_surface_elevated: RgbaColor::from_hex(0x1A2421, 1.0),
        border_hairline: RgbaColor::from_hex(0xE0A458, 0.24),
        border_strong: RgbaColor::from_hex(0x2E3D38, 1.0),
        text_primary: RgbaColor::from_hex(0xF2EFE6, 1.0),
        text_secondary: RgbaColor::from_hex(0xB4B0A4, 1.0),
        text_on_accent: RgbaColor::from_hex(0x071610, 1.0),
        chamber_emerald: RgbaColor::from_hex(0x2ECC8F, 1.0),
        seal_bronze: RgbaColor::from_hex(0xE0A458, 1.0),
        rajya_crimson: RgbaColor::from_hex(0xF06A78, 1.0),
        judiciary_slate: RgbaColor::from_hex(0x7AA6E8, 1.0),
        trust_ring_a: RgbaColor::from_hex(0xC78BF0, 1.0),
        tint_emerald: RgbaColor::from_hex(0x2ECC8F, 0.16),
        tint_bronze: RgbaColor::from_hex(0xE0A458, 0.16),
        tint_crimson: RgbaColor::from_hex(0xF06A78, 0.16),
        tint_judiciary: RgbaColor::from_hex(0x7AA6E8, 0.16),
        tint_ring_a: RgbaColor::from_hex(0xC78BF0, 0.16),
    };

    pub const LIGHT: Self = Self {
        bg_canvas: RgbaColor::from_hex(0xF6F2E8, 1.0),
        bg_surface_solid: RgbaColor::from_hex(0xFCF9F2, 1.0),
        bg_surface_elevated: RgbaColor::from_hex(0xEFE9DC, 1.0),
        border_hairline: RgbaColor::from_hex(0x7C460F, 0.22),
        border_strong: RgbaColor::from_hex(0xC9BEA8, 1.0),
        text_primary: RgbaColor::from_hex(0x171B19, 1.0),
        text_secondary: RgbaColor::from_hex(0x4A4F4B, 1.0),
        text_on_accent: RgbaColor::from_hex(0xFAF7F0, 1.0),
        chamber_emerald: RgbaColor::from_hex(0x0E6244, 1.0),
        seal_bronze: RgbaColor::from_hex(0x7C460F, 1.0),
        rajya_crimson: RgbaColor::from_hex(0x9E2231, 1.0),
        judiciary_slate: RgbaColor::from_hex(0x22467A, 1.0),
        trust_ring_a: RgbaColor::from_hex(0x6D3494, 1.0),
        tint_emerald: RgbaColor::from_hex(0x0E6244, 0.14),
        tint_bronze: RgbaColor::from_hex(0x7C460F, 0.14),
        tint_crimson: RgbaColor::from_hex(0x9E2231, 0.14),
        tint_judiciary: RgbaColor::from_hex(0x22467A, 0.14),
        tint_ring_a: RgbaColor::from_hex(0x6D3494, 0.14),
    };

    pub const DARK_HIGH_CONTRAST: Self = Self {
        bg_canvas: RgbaColor::from_hex(0x050807, 1.0),
        bg_surface_solid: RgbaColor::from_hex(0x0D1311, 1.0),
        bg_surface_elevated: RgbaColor::from_hex(0x141E1B, 1.0),
        border_hairline: RgbaColor::from_hex(0xF0BE78, 0.55),
        border_strong: RgbaColor::from_hex(0x526E65, 1.0),
        text_primary: RgbaColor::from_hex(0xFFFFFF, 1.0),
        text_secondary: RgbaColor::from_hex(0xD8D4C8, 1.0),
        text_on_accent: RgbaColor::from_hex(0x040D09, 1.0),
        chamber_emerald: RgbaColor::from_hex(0x4AE0A7, 1.0),
        seal_bronze: RgbaColor::from_hex(0xF3BE74, 1.0),
        rajya_crimson: RgbaColor::from_hex(0xFF8491, 1.0),
        judiciary_slate: RgbaColor::from_hex(0x98BEFA, 1.0),
        trust_ring_a: RgbaColor::from_hex(0xDCA8FF, 1.0),
        tint_emerald: RgbaColor::from_hex(0x2ECC8F, 0.22),
        tint_bronze: RgbaColor::from_hex(0xE0A458, 0.22),
        tint_crimson: RgbaColor::from_hex(0xF06A78, 0.22),
        tint_judiciary: RgbaColor::from_hex(0x7AA6E8, 0.22),
        tint_ring_a: RgbaColor::from_hex(0xC78BF0, 0.22),
    };

    pub const LIGHT_HIGH_CONTRAST: Self = Self {
        bg_canvas: RgbaColor::from_hex(0xFBF8F1, 1.0),
        bg_surface_solid: RgbaColor::from_hex(0xFFFFFF, 1.0),
        bg_surface_elevated: RgbaColor::from_hex(0xF3EDE0, 1.0),
        border_hairline: RgbaColor::from_hex(0x5C3208, 0.50),
        border_strong: RgbaColor::from_hex(0x7A705E, 1.0),
        text_primary: RgbaColor::from_hex(0x0A0D0C, 1.0),
        text_secondary: RgbaColor::from_hex(0x2D3330, 1.0),
        text_on_accent: RgbaColor::from_hex(0xFFFFFF, 1.0),
        chamber_emerald: RgbaColor::from_hex(0x094A33, 1.0),
        seal_bronze: RgbaColor::from_hex(0x5E3307, 1.0),
        rajya_crimson: RgbaColor::from_hex(0x7E1522, 1.0),
        judiciary_slate: RgbaColor::from_hex(0x163461, 1.0),
        trust_ring_a: RgbaColor::from_hex(0x522175, 1.0),
        tint_emerald: RgbaColor::from_hex(0x0E6244, 0.16),
        tint_bronze: RgbaColor::from_hex(0x7C460F, 0.16),
        tint_crimson: RgbaColor::from_hex(0x9E2231, 0.16),
        tint_judiciary: RgbaColor::from_hex(0x22467A, 0.16),
        tint_ring_a: RgbaColor::from_hex(0x6D3494, 0.16),
    };

    pub const fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::DARK,
            ThemeMode::Light => Self::LIGHT,
        }
    }

    pub const fn for_mode_with_contrast(mode: ThemeMode, high_contrast: bool) -> Self {
        match (mode, high_contrast) {
            (ThemeMode::Dark, false) => Self::DARK,
            (ThemeMode::Light, false) => Self::LIGHT,
            (ThemeMode::Dark, true) => Self::DARK_HIGH_CONTRAST,
            (ThemeMode::Light, true) => Self::LIGHT_HIGH_CONTRAST,
        }
    }
}

/// Career progression acts mirroring *The Spectrum of Involvement* → Union Cabinet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CareerAct {
    Act1WardConstituency,
    Act2MinisterOfStateAttached,
    Act2MinisterOfStateIndependent,
    Act3UnionCabinetOrCm,
}

impl CareerAct {
    pub fn title(self) -> &'static str {
        match self {
            Self::Act1WardConstituency => "Act I · Ward & Constituency Organizer",
            Self::Act2MinisterOfStateAttached => "Act II · Minister of State (Attached)",
            Self::Act2MinisterOfStateIndependent => "Act II · Minister of State (Independent Charge)",
            Self::Act3UnionCabinetOrCm => "Act III · Union Cabinet / Chief Minister",
        }
    }
}

/// Secular ethical-duty leadership compass (*Sreyas* constitutional stewardship vs *Preyas* tactical expediency).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct EthicalCompass {
    /// Positive = *Sreyas* (long-term constitutional stewardship); Negative = *Preyas* (short-term expediency).
    pub net_sreyas: i32,
    pub sreyas_choices: u32,
    pub preyas_choices: u32,
}

impl EthicalCompass {
    pub fn record_sreyas(&mut self, weight: i32) {
        self.net_sreyas += weight.abs();
        self.sreyas_choices += 1;
    }

    pub fn record_preyas(&mut self, weight: i32) {
        self.net_sreyas -= weight.abs();
        self.preyas_choices += 1;
    }

    pub fn label(&self) -> String {
        if self.net_sreyas >= 0 {
            format!("SREYAS +{}", self.net_sreyas)
        } else {
            format!("PREYAS {}", self.net_sreyas)
        }
    }
}

/// Hardware-style provenance trust ring (`U > T > A`) preventing low-trust spin from mutating verified state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum ProvenanceRing {
    /// `[A]` Media spin, opposition smears, rumors, external unverified claims.
    AssistantExternal = 1,
    /// `[T]` Verified deterministic `mos-sim` receipts, CSA audits, statutory records.
    ToolSystem = 2,
    /// `[U]` Immutable Constitution, non-negotiable character identity, sworn manifesto rules.
    User = 3,
}

impl ProvenanceRing {
    pub fn tag(self) -> &'static str {
        match self {
            Self::User => "[U] CONSTITUTION / RULE",
            Self::ToolSystem => "[T] VERIFIED SIM RECEIPT",
            Self::AssistantExternal => "[A] MEDIA SPIN / RUMOR",
        }
    }
}

/// Trilingual localized text bundle (`EN`, `ML`, `HI`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalizedText {
    pub en: String,
    pub ml: String,
    pub hi: String,
}

impl LocalizedText {
    pub fn new(en: impl Into<String>, ml: impl Into<String>, hi: impl Into<String>) -> Self {
        Self {
            en: en.into(),
            ml: ml.into(),
            hi: hi.into(),
        }
    }

    pub fn get(&self, locale: Locale) -> &str {
        match locale {
            Locale::En => &self.en,
            Locale::Ml => &self.ml,
            Locale::Hi => &self.hi,
        }
    }
}

/// One canonical concept entry under `Innvt.CivicConcepts.v1` linking a fictional mechanic
/// strictly ONE-WAY to Rashtreeya's real-world non-partisan constitutional reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CivicConceptEntry {
    pub slug: String,
    pub game_system: String,
    pub constitutional_anchor: String,
    pub titles: LocalizedText,
    pub plain_summary: LocalizedText,
    pub primary_source_urls: Vec<String>,
}

impl CivicConceptEntry {
    /// Builds a strict read-only `rashtreeya://concept/<slug>` URI for launching Rashtreeya.
    pub fn rashtreeya_uri(&self, locale: Locale) -> String {
        format!(
            "rashtreeya://concept/{}?lang={}&ref=ministersofstate&schema={}",
            self.slug,
            locale.bcp47(),
            CIVIC_CONCEPTS_SCHEMA_V1
        )
    }
}

/// Deterministic, zero-dependency `SplitMix64` PRNG ensuring bit-identical simulation runs
/// across macOS, Linux/Omega OS, Windows, and Web WASM.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeterministicRng {
    state: u64,
}

impl DeterministicRng {
    pub fn from_seed(seed: u64) -> Self {
        Self {
            state: seed ^ 0x9E37_79B9_7F4A_7C15,
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Returns a deterministic float in `[0.0, 1.0)`.
    pub fn next_f64(&mut self) -> f64 {
        let bits = self.next_u64() >> 11;
        (bits as f64) * (1.0 / ((1u64 << 53) as f64))
    }

    /// Returns a deterministic float in `[min, max]`.
    pub fn range_f64(&mut self, min: f64, max: f64) -> f64 {
        min + (max - min) * self.next_f64()
    }
}

/// Standard IEEE 802.3 CRC-32 checksum used for tamper/corruption detection on saves.
pub fn crc32_ieee(bytes: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_matches_standard_vector() {
        assert_eq!(crc32_ieee(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn rng_is_bit_deterministic() {
        let mut a = DeterministicRng::from_seed(402_819);
        let mut b = DeterministicRng::from_seed(402_819);
        for _ in 0..32 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn civic_concept_uri_preserves_locale_and_schema() {
        let c = CivicConceptEntry {
            slug: "finance-commission-horizontal-devolution".into(),
            game_system: "mos_sim::fiscal::horizontal_devolution".into(),
            constitutional_anchor: "Articles 270 & 280".into(),
            titles: LocalizedText::new("FC", "ധനകാര്യ കമ്മീഷൻ", "वित्त आयोग"),
            plain_summary: LocalizedText::new("Summary", "സംഗ്രഹം", "सारांश"),
            primary_source_urls: vec!["https://fincomindia.nic.in/".into()],
        };
        assert_eq!(
            c.rashtreeya_uri(Locale::Ml),
            "rashtreeya://concept/finance-commission-horizontal-devolution?lang=ml&ref=ministersofstate&schema=Innvt.CivicConcepts.v1"
        );
    }

    #[test]
    fn wcag_aa_and_aaa_contrast_ratios_pass_across_all_palettes() {
        for (name, p) in [
            ("DARK", SemanticPalette::DARK),
            ("LIGHT", SemanticPalette::LIGHT),
            ("DARK_HC", SemanticPalette::DARK_HIGH_CONTRAST),
            ("LIGHT_HC", SemanticPalette::LIGHT_HIGH_CONTRAST),
        ] {
            // Primary ink on canvas, surface, elevated must pass WCAG AAA (>= 7.0:1)
            for bg in [p.bg_canvas, p.bg_surface_solid, p.bg_surface_elevated] {
                let c_prim = p.text_primary.contrast_ratio(bg);
                assert!(c_prim >= 7.0, "{name} text_primary contrast {c_prim:.2} < 7.0");
                let c_sec = p.text_secondary.contrast_ratio(bg);
                assert!(c_sec >= 4.5, "{name} text_secondary contrast {c_sec:.2} < 4.5");
            }
            // All semantic accents on solid surface must pass WCAG AA (>= 4.5:1)
            for (label, fg) in [
                ("chamber_emerald", p.chamber_emerald),
                ("seal_bronze", p.seal_bronze),
                ("rajya_crimson", p.rajya_crimson),
                ("judiciary_slate", p.judiciary_slate),
                ("trust_ring_a", p.trust_ring_a),
            ] {
                let ratio = fg.contrast_ratio(p.bg_surface_solid);
                assert!(ratio >= 4.5, "{name} {label} contrast {ratio:.2} < 4.5");
            }
            // Text on primary CTA accent button must pass WCAG AA (>= 4.5:1)
            let on_btn = p.text_on_accent.contrast_ratio(p.chamber_emerald);
            assert!(on_btn >= 4.5, "{name} text_on_accent on emerald {on_btn:.2} < 4.5");
        }
    }
}
