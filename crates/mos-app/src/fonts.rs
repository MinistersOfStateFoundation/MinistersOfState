#![forbid(unsafe_code)]

//! Cross-platform Latin + Indic (`Malayalam` + `Devanagari` Hindi) font stack for Bevy `0.20.1`
//! (`parley` + `harfrust` + `swash`).
//!
//! Checks bundled `assets/fonts/` first, then standard OS font paths across macOS, Windows, and
//! Linux/Omega OS, and builds an ordered `FontSource::List` fallback stack so English, Malayalam
//! (`മലയാളം`, OpenType `mlm2`), and Hindi (`हिन्दी`, OpenType `dev2`) render with zero tofu boxes.
//! Falls back cleanly to Bevy's built-in font in minimal headless environments with zero panics.

use crate::state::GameSession;
use bevy::prelude::*;
use bevy::text::{FontSource, LineHeight};
use mos_core::Locale;
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;

/// Ordered cross-platform `FontSource` stack shared across all Bevy `0.20.1` text widgets.
#[derive(Resource, Debug, Clone)]
pub struct UiFontStack {
    pub font_source: FontSource,
    pub loaded_scripts: Vec<String>,
}

impl Default for UiFontStack {
    fn default() -> Self {
        Self {
            font_source: FontSource::default(),
            loaded_scripts: vec!["default-fallback".into()],
        }
    }
}

/// Returns generous line-height headroom for Indic vowel signs / matras / chillu clusters.
pub fn line_height_for_locale(locale: Locale) -> LineHeight {
    match locale {
        Locale::En => LineHeight::RelativeToFont(1.22),
        Locale::Ml | Locale::Hi => LineHeight::RelativeToFont(1.40),
    }
}

#[cfg(not(target_arch = "wasm32"))]
const LATIN_CANDIDATES: &[&str] = &[
    "assets/fonts/NotoSans-Regular.ttf",
    "/System/Library/Fonts/Supplemental/PTSans.ttc",
    "/System/Library/Fonts/Helvetica.ttc",
    "/System/Library/Fonts/Supplemental/Arial.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "C:\\Windows\\Fonts\\segoeui.ttf",
    "C:\\Windows\\Fonts\\arial.ttf",
];

#[cfg(not(target_arch = "wasm32"))]
const MALAYALAM_CANDIDATES: &[&str] = &[
    "assets/fonts/NotoSansMalayalam-Regular.ttf",
    "/System/Library/Fonts/Supplemental/Malayalam Sangam MN.ttc",
    "/System/Library/Fonts/Supplemental/Malayalam MN.ttc",
    "/usr/share/fonts/truetype/noto/NotoSansMalayalam-Regular.ttf",
    "/usr/share/fonts/noto/NotoSansMalayalam-Regular.ttf",
    "/usr/share/fonts/truetype/malayalam/Manjari-Regular.ttf",
    "C:\\Windows\\Fonts\\Nirmala.ttf",
    "C:\\Windows\\Fonts\\NirmalaUI.ttf",
];

#[cfg(not(target_arch = "wasm32"))]
const DEVANAGARI_CANDIDATES: &[&str] = &[
    "assets/fonts/NotoSansDevanagari-Regular.ttf",
    "/System/Library/Fonts/Kohinoor.ttc",
    "/System/Library/Fonts/Supplemental/Devanagari Sangam MN.ttc",
    "/System/Library/Fonts/Supplemental/DevanagariMT.ttc",
    "/usr/share/fonts/truetype/noto/NotoSansDevanagari-Regular.ttf",
    "/usr/share/fonts/noto/NotoSansDevanagari-Regular.ttf",
    "/usr/share/fonts/truetype/lohit-devanagari/Lohit-Devanagari.ttf",
    "C:\\Windows\\Fonts\\Nirmala.ttf",
    "C:\\Windows\\Fonts\\NirmalaUI.ttf",
];

#[cfg(not(target_arch = "wasm32"))]
const SYMBOLS_CANDIDATES: &[&str] = &[
    "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
    "/System/Library/Fonts/Apple Symbols.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "C:\\Windows\\Fonts\\seguisym.ttf",
];

/// Probes which script font files exist on the current host (portable read-only probe for tests & diagnostics).
pub fn discover_available_script_fonts() -> Vec<(String, String)> {
    #[cfg(target_arch = "wasm32")]
    {
        Vec::new()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut found = Vec::new();
        for (script, list) in [
            ("latin", LATIN_CANDIDATES),
            ("malayalam", MALAYALAM_CANDIDATES),
            ("devanagari", DEVANAGARI_CANDIDATES),
            ("symbols", SYMBOLS_CANDIDATES),
        ] {
            if let Some(path) = list.iter().find(|p| Path::new(p).is_file()) {
                found.push((script.to_string(), (*path).to_string()));
            }
        }
        found
    }
}

impl UiFontStack {
    /// Loads discovered Latin + Malayalam + Devanagari fonts into Bevy `Assets<Font>` and builds
    /// a unified `FontSource::List` fallback chain for `parley`/`harfrust`/`swash`.
    pub fn load_into_assets(fonts: &mut Assets<Font>) -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            let _ = fonts;
            Self {
                font_source: FontSource::default(),
                loaded_scripts: vec!["wasm-builtin-fallback".into()],
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut sources: Vec<FontSource> = Vec::new();
            let mut loaded_scripts: Vec<String> = Vec::new();

            for (script, path) in discover_available_script_fonts() {
                if let Ok(bytes) = std::fs::read(&path)
                    && !bytes.is_empty()
                {
                    let handle = fonts.add(Font::from_bytes(bytes));
                    sources.push(FontSource::Handle(handle));
                    loaded_scripts.push(format!("{script}:{path}"));
                }
            }

            // Always keep built-in Bevy font as final safety net (never panics even in fontless CI)
            sources.push(FontSource::default());
            let font_source = if sources.len() == 1 {
                FontSource::default()
            } else {
                FontSource::List(sources)
            };

            Self {
                font_source,
                loaded_scripts,
            }
        }
    }
}

/// Startup system registering cross-platform Latin + Indic fonts before the initial UI build.
pub fn setup_indic_font_stack(
    mut fonts: ResMut<Assets<Font>>,
    mut stack: ResMut<UiFontStack>,
    mut session: ResMut<GameSession>,
) {
    *stack = UiFontStack::load_into_assets(&mut fonts);
    session.dirty_ui = true;
}
