#![forbid(unsafe_code)]

//! Exact Figma `MinisterOfState` (`w4jEVERtwwGCdQ8BHdsLks`) Dark (Cabinet Obsidian) &
//! Light (Constitutional Gazette Parchment) semantic palette + High-Contrast WCAG AAA+ mode
//! mapped to Bevy `0.20.1` `Color`.

use bevy::prelude::Color;
use mos_core::{ProvenanceRing, RgbaColor, SemanticPalette, ThemeMode};
use mos_sim::MeritZone;

/// Resolved Bevy `Color` bundle strictly derived from `mos_core::SemanticPalette`.
#[derive(Debug, Clone, Copy)]
pub struct ThemeColors {
    pub bg_canvas: Color,
    pub bg_surface_solid: Color,
    pub bg_surface_elevated: Color,
    pub border_hairline: Color,
    pub border_strong: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_on_accent: Color,
    pub chamber_emerald: Color,
    pub seal_bronze: Color,
    pub rajya_crimson: Color,
    pub judiciary_slate: Color,
    pub trust_ring_a: Color,
    pub tint_emerald: Color,
    pub tint_bronze: Color,
    pub tint_crimson: Color,
    pub tint_judiciary: Color,
    pub tint_ring_a: Color,
}

fn to_bevy(c: RgbaColor) -> Color {
    Color::srgba(c.r, c.g, c.b, c.a)
}

impl ThemeColors {
    #[cfg(test)]
    pub fn from_mode(mode: ThemeMode) -> Self {
        Self::from_mode_with_contrast(mode, false)
    }

    pub fn from_mode_with_contrast(mode: ThemeMode, high_contrast: bool) -> Self {
        let p = SemanticPalette::for_mode_with_contrast(mode, high_contrast);
        Self {
            bg_canvas: to_bevy(p.bg_canvas),
            bg_surface_solid: to_bevy(p.bg_surface_solid),
            bg_surface_elevated: to_bevy(p.bg_surface_elevated),
            border_hairline: to_bevy(p.border_hairline),
            border_strong: to_bevy(p.border_strong),
            text_primary: to_bevy(p.text_primary),
            text_secondary: to_bevy(p.text_secondary),
            text_on_accent: to_bevy(p.text_on_accent),
            chamber_emerald: to_bevy(p.chamber_emerald),
            seal_bronze: to_bevy(p.seal_bronze),
            rajya_crimson: to_bevy(p.rajya_crimson),
            judiciary_slate: to_bevy(p.judiciary_slate),
            trust_ring_a: to_bevy(p.trust_ring_a),
            tint_emerald: to_bevy(p.tint_emerald),
            tint_bronze: to_bevy(p.tint_bronze),
            tint_crimson: to_bevy(p.tint_crimson),
            tint_judiciary: to_bevy(p.tint_judiciary),
            tint_ring_a: to_bevy(p.tint_ring_a),
        }
    }

    /// Returns `(foreground_text, translucent_tint_background)` for a `MemKernel` provenance ring.
    pub fn ring_colors(&self, ring: ProvenanceRing) -> (Color, Color) {
        match ring {
            ProvenanceRing::User => (self.chamber_emerald, self.tint_emerald),
            ProvenanceRing::ToolSystem => (self.seal_bronze, self.tint_bronze),
            ProvenanceRing::AssistantExternal => (self.trust_ring_a, self.tint_ring_a),
        }
    }

    /// Returns `(foreground_text, translucent_tint_background)` for a DDF Pillar 3 merit zone.
    pub fn merit_zone_colors(&self, zone: MeritZone) -> (Color, Color) {
        match zone {
            MeritZone::Green => (self.chamber_emerald, self.tint_emerald),
            MeritZone::Yellow => (self.seal_bronze, self.tint_bronze),
            MeritZone::Red => (self.rajya_crimson, self.tint_crimson),
        }
    }
}
