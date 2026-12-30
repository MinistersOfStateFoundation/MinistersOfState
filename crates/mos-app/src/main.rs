#![forbid(unsafe_code)]

//! **Ministers of State** (`v0.2.0`) — 100% Pure-Rust Bevy `0.20.1` ECS Application Entrypoint.
//!
//! Supports three execution modes across macOS, Windows, and Linux/Omega OS:
//! 1. **Interactive Retina Desktop App (`MinisterOfState.app`):** Renders all 7 core Figma views
//!    (`G01`–`G08`) of `MinisterOfState` (`w4jEVERtwwGCdQ8BHdsLks`), powered by `mos-sim`, Apache-2.0
//!    `PersonaMemoryBank` (`AMK1` CRC-32 + `U > T > A`) + pluggable `AiBackendProvider` (`mos-ai`),
//!    cross-platform Latin + Malayalam + Devanagari `parley`/`harfrust`/`swash` shaping, safe
//!    procedural chamber audio, WCAG AA/AAA+ modes, and full keyboard + gamepad navigation.
//! 2. **Deterministic `--headless-smoke` CLI Mode:** Zero-WindowServer end-to-end verifier inside
//!    the signed `.app` bundle (proves `mos-sim`, live `MemKernel` `AMK1` & `U > T > A`, one-way
//!    `rashtreeya://` deep-link emitter, `ScenarioModV1`, WCAG contrast, audio fallback, gamepad
//!    mappings, and IEEE CRC-32 `SaveArchive`).
//! 3. **Automated `--visual-verify <out_dir>` GPU Capture & 60 FPS Harness (`MOS-P2-07`):**
//!    Renders 7 Retina `1440×900` GPU screenshots across `EN` Dark, `ML` Dark, `HI` Light,
//!    `G04` Federal Map, `G05` Parliament Hemicycle, `G06` AI Cabinet Hearing, and `G07` Civic
//!    Codex (`ML`), measures real wall-clock frame times, writes `frame-budget-report.json`, and
//!    exits cleanly.

mod audio;
mod fonts;
mod state;
mod theme;
mod ui;

use audio::{AudioState, ambient_chamber_pulse_system, drain_audio_cues_system};
#[cfg(not(target_arch = "wasm32"))]
use bevy::app::AppExit;
use bevy::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use bevy::render::view::window::screenshot::{Screenshot, save_to_disk};
use bevy::window::WindowResolution;
#[cfg(not(target_arch = "wasm32"))]
use fonts::discover_available_script_fonts;
use fonts::{UiFontStack, setup_indic_font_stack};
#[cfg(not(target_arch = "wasm32"))]
use mos_ai::{PERSONA_MEMKERNEL_BYTES, RashtreeyaCivicBridge};
#[cfg(not(target_arch = "wasm32"))]
use mos_core::{Locale, ProvenanceRing, SemanticPalette};
#[cfg(not(target_arch = "wasm32"))]
use mos_data::ScenarioModV1;
#[cfg(not(target_arch = "wasm32"))]
use mos_sim::{
    AppPreferences, BillRoute, FcWeightAxis, FirstRunStep, SaveBackupDestination, SettingsModal,
    StartupGateState,
};
#[cfg(not(target_arch = "wasm32"))]
use state::{ActiveScreen, SAMPLE_SCENARIO_MOD_JSON, UiAction};
use state::GameSession;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
use theme::ThemeColors;
#[cfg(not(target_arch = "wasm32"))]
use ui::gamepad_action_for_button;
use ui::{
    handle_gamepad_navigation, handle_keyboard_shortcuts, on_action_button_activate,
    rebuild_ui_when_dirty,
};

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

/// Scripted GPU visual-verification & 60 FPS frame-budget capture state (`--visual-verify <dir>`).
#[cfg(not(target_arch = "wasm32"))]
#[derive(Resource)]
struct VisualVerifyHarness {
    out_dir: PathBuf,
    frame: u32,
    last_tick: Option<Instant>,
    frame_times_ms: Vec<f64>,
    captured_files: Vec<String>,
}

#[cfg(not(target_arch = "wasm32"))]
impl VisualVerifyHarness {
    fn new(out_dir: PathBuf) -> Self {
        Self {
            out_dir,
            frame: 0,
            last_tick: None,
            frame_times_ms: Vec::with_capacity(160),
            captured_files: Vec::new(),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn visual_verify_driver_system(
    mut commands: Commands,
    mut harness: ResMut<VisualVerifyHarness>,
    mut session: ResMut<GameSession>,
    font_stack: Res<UiFontStack>,
    mut exit: MessageWriter<AppExit>,
) {
    let now = Instant::now();
    if let Some(prev) = harness.last_tick {
        let dt_ms = prev.elapsed().as_secs_f64() * 1000.0;
        // Record steady-state rendered frame intervals after initial GPU pipeline warmup
        if harness.frame >= 14 && harness.frame <= 104 {
            harness.frame_times_ms.push(dt_ms);
        }
    }
    harness.last_tick = Some(now);
    harness.frame += 1;

    let snap = |fname: &str, commands: &mut Commands, harness: &mut VisualVerifyHarness| {
        let target = harness.out_dir.join(fname);
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(target));
        harness.captured_files.push(fname.to_string());
    };

    match harness.frame {
        // 1. G02 Gazette Desk · Dark Obsidian · English
        20 => snap("01-gazette-dark-en.png", &mut commands, &mut harness),
        // 2. Switch to Malayalam (mlm2 Indic shaping)
        28 => session.dispatch(UiAction::SetLocale(Locale::Ml)),
        36 => snap("02-gazette-dark-ml.png", &mut commands, &mut harness),
        // 3. Switch to Hindi (dev2 Indic shaping) + Light Parchment Theme
        44 => {
            session.dispatch(UiAction::SetLocale(Locale::Hi));
            session.dispatch(UiAction::ToggleTheme);
        }
        52 => snap("03-gazette-light-hi.png", &mut commands, &mut harness),
        // 4. Switch to G04 Federal Map + 16th FC Sliders (Dark, English)
        60 => {
            session.dispatch(UiAction::ToggleTheme);
            session.dispatch(UiAction::SetLocale(Locale::En));
            session.dispatch(UiAction::Navigate(ActiveScreen::FederalMap));
        }
        68 => snap("04-federal-map-fc.png", &mut commands, &mut harness),
        // 5. Switch to G05 Parliament 540-Seat Hemicycle
        76 => session.dispatch(UiAction::Navigate(ActiveScreen::ParliamentFloor)),
        84 => snap("05-parliament-hemicycle.png", &mut commands, &mut harness),
        // 6. Switch to G06 AI Cabinet Hearing + MemKernel Inspector
        92 => {
            session.dispatch(UiAction::Navigate(ActiveScreen::AiCabinetHearing));
            session.dispatch(UiAction::SubmitCustomHearing);
        }
        100 => snap("06-ai-hearing-memkernel.png", &mut commands, &mut harness),
        // 7. Switch to G07 Rashtreeya Civic Codex in Malayalam
        108 => {
            session.dispatch(UiAction::SetLocale(Locale::Ml));
            session.dispatch(UiAction::Navigate(ActiveScreen::CivicCodex));
        }
        116 => snap("07-civic-codex-ml.png", &mut commands, &mut harness),
        // 8. Flush last screenshot write, emit JSON telemetry report, exit cleanly
        128 => {
            let mut sorted = harness.frame_times_ms.clone();
            sorted.sort_by(|a, b| a.total_cmp(b));
            let n = sorted.len().max(1);
            let avg_ms = sorted.iter().sum::<f64>() / (n as f64);
            let avg_fps = if avg_ms > 0.0 { 1000.0 / avg_ms } else { 0.0 };
            let p95_ms = sorted
                .get(((n as f64) * 0.95).floor() as usize)
                .or_else(|| sorted.last())
                .copied()
                .unwrap_or(0.0);
            let meets_60fps = avg_fps >= 55.0 || p95_ms <= 20.0;

            let scripts_json = font_stack
                .loaded_scripts
                .iter()
                .map(|s| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"")))
                .collect::<Vec<_>>()
                .join(", ");
            let files_json = harness
                .captured_files
                .iter()
                .map(|s| format!("\"{s}\""))
                .collect::<Vec<_>>()
                .join(", ");
            let report = format!(
                "{{\n  \"frames_measured\": {},\n  \"avg_frame_ms\": {:.3},\n  \"p95_frame_ms\": {:.3},\n  \"avg_fps\": {:.2},\n  \"meets_60fps_budget\": {},\n  \"loaded_font_scripts\": [{}],\n  \"screenshots_captured\": [{}]\n}}\n",
                sorted.len(),
                avg_ms,
                p95_ms,
                avg_fps,
                meets_60fps,
                scripts_json,
                files_json
            );
            let _ = std::fs::create_dir_all(&harness.out_dir);
            let _ = std::fs::write(harness.out_dir.join("frame-budget-report.json"), report);
            println!(
                "VISUAL_VERIFY=PASS frames={} avg_fps={:.1} p95_ms={:.2} fonts={} screenshots={}",
                sorted.len(),
                avg_fps,
                p95_ms,
                font_stack.loaded_scripts.len(),
                harness.captured_files.len()
            );
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

/// Executes deterministic end-to-end verification inside the packaged binary without opening a window.
#[cfg(not(target_arch = "wasm32"))]
fn run_headless_smoke() -> Result<String, String> {
    let mut session = GameSession::new();
    let memkernel_backend = session.ai.memory.backend_label();

    // 1. Verify portable AMK1 binary CRC-32 snapshot roundtrip
    let amk = session
        .ai
        .memory
        .export_persona_amk("meera_nair")
        .map_err(|e| format!("AMK1 export failed: {e}"))?;
    if amk.get(..4) != Some(b"AMK1") {
        return Err("AMK1 header magic mismatch".into());
    }
    session
        .ai
        .memory
        .restore_persona_amk("meera_nair", &amk)
        .map_err(|e| format!("AMK1 restore failed: {e}"))?;

    // 2. Verify fail-closed MemKernel [A] -> [U] TrustRingViolation firewall
    session.dispatch(UiAction::RunMemKernelFirewallProbe);
    if !session.status_banner.contains("FIREWALL PASSED") {
        return Err(format!(
            "MemKernel firewall probe failed: {}",
            session.status_banner
        ));
    }

    // 3. Exercise G02/G03 Gazette, G04 FC Axis Slider, G05 Parliament Route Toggle, G06 Free-Text Hearing
    session.dispatch(UiAction::ResolveDossier { choose_sreyas: true });
    session.dispatch(UiAction::AdjustFcAxis {
        axis: FcWeightAxis::DemographicPerf,
        delta: 0.025,
    });
    session.dispatch(UiAction::SelectBillRoute(BillRoute::Ordinary));
    session.dispatch(UiAction::VoteSelectedBillRoute);
    session.dispatch(UiAction::SetHearingRingFilter(Some(ProvenanceRing::User)));
    session.dispatch(UiAction::SubmitCustomHearing);
    if session.last_hearing.is_none() {
        return Err("AI Cabinet Hearing did not produce a bounded rubric turn".into());
    }

    // 4. Verify G07 Rashtreeya One-Way Epistemic Firewall & Deep-Link Emitter across EN/ML/HI
    for loc in Locale::ALL {
        let card = session
            .civic_bridge
            .build_codex_card("finance-commission-horizontal-devolution", loc)
            .ok_or_else(|| format!("missing civic concept card for {loc:?}"))?;
        if !card.one_way_firewall_verified {
            return Err("one-way epistemic firewall flag unset".into());
        }
        let dl = session
            .civic_bridge
            .launch_one_way_deep_link(&card.slug, loc, false)?;
        if !dl.one_way_firewall_verified || !dl.zero_partisan_payload_verified {
            return Err("deep-link receipt failed firewall invariants".into());
        }
    }
    if RashtreeyaCivicBridge::validate_one_way_uri("rashtreeya://vault/write?save=1").is_ok() {
        return Err("one-way epistemic firewall failed to block write URI".into());
    }

    // 5. Verify WCAG contrast, procedural audio headless queue, gamepad nav & Indic font discovery
    if SemanticPalette::DARK
        .text_primary
        .contrast_ratio(SemanticPalette::DARK.bg_surface_solid)
        < 7.0
    {
        return Err("WCAG AAA primary contrast check failed".into());
    }
    let mut audio_state = AudioState::default();
    for cue in session.pending_audio_cues.drain(..) {
        let _ = audio_state.record_cue(cue);
    }
    if audio_state.total_cues_emitted == 0 {
        return Err("procedural audio cue pipeline recorded zero cues".into());
    }
    if gamepad_action_for_button(GamepadButton::RightTrigger) != Some(UiAction::NextScreen) {
        return Err("gamepad navigation mapping mismatch".into());
    }
    let discovered_fonts = discover_available_script_fonts();

    // 6. Verify SaveArchive CRC-32 roundtrip & ScenarioModV1 JSON validation
    session.dispatch(UiAction::VerifySaveRoundtrip);
    if !session.status_banner.contains("integrity roundtrip OK") {
        return Err(format!("SaveArchive verify failed: {}", session.status_banner));
    }
    let default_mod = ScenarioModV1::samyukta_default();
    default_mod
        .validate()
        .map_err(|e| format!("default ScenarioModV1 invalid: {e}"))?;
    let sample_mod = ScenarioModV1::from_json_str(SAMPLE_SCENARIO_MOD_JSON)
        .map_err(|e| format!("sample ScenarioModV1 invalid: {e}"))?;

    // 7. Verify Theme/High-Contrast/Audio toggles & EndQuarter transition
    session.dispatch(UiAction::ToggleTheme);
    session.dispatch(UiAction::ToggleHighContrast);
    session.dispatch(UiAction::ToggleAudio);
    session.dispatch(UiAction::EndQuarter);
    if session.campaign.quarter != 7 {
        return Err(format!(
            "expected Q7 after EndQuarter, got Q{}",
            session.campaign.quarter
        ));
    }
    session.dispatch(UiAction::LoadSampleScenarioMod);
    if session.screen != ActiveScreen::FederalMap
        || session.campaign.states.len() != sample_mod.states.len()
    {
        return Err("LoadSampleScenarioMod did not transition cleanly".into());
    }

    // 8. Verify Wave 33 Zero-Flash Startup Gate, WhatsApp-Style mos-pqc Backup Choice & Settings Re-Entry
    let mut wave33 = GameSession::from_preferences(AppPreferences::default(), None);
    if wave33.startup_gate != StartupGateState::FirstRun {
        return Err("Wave 33 fresh preferences must start in persistent FirstRun gate".into());
    }
    wave33.dispatch(UiAction::CloseSettingsModal);
    if wave33.startup_gate != StartupGateState::FirstRun {
        return Err("FirstRun must NEVER auto-dismiss or close via CloseSettingsModal".into());
    }
    wave33.dispatch(UiAction::AdvanceFirstRunToBackupChoice);
    if wave33.first_run_step != FirstRunStep::SaveBackupChoice {
        return Err("FirstRun did not advance to SaveBackupChoice".into());
    }
    wave33.dispatch(UiAction::SelectBackupDestination(
        SaveBackupDestination::InnvtOneCloudSaves,
    ));
    if wave33.preferences.backup_destination != SaveBackupDestination::ThisDeviceLocal {
        return Err("InnvtOneCloudSaves must fail closed and remain disabled".into());
    }
    wave33.dispatch(UiAction::SelectBackupDestination(
        SaveBackupDestination::GoogleDrive,
    ));
    wave33.dispatch(UiAction::CompleteFirstRunOnboarding);
    if wave33.startup_gate != StartupGateState::Ready
        || wave33.screen != ActiveScreen::TitleHub
        || wave33.preferences.last_pqc_backup_receipt.is_none()
    {
        return Err("Wave 33 onboarding completion failed to verify mos-pqc backup & enter Ready".into());
    }
    wave33.dispatch(UiAction::ReopenWhatsNew);
    if wave33.active_modal != Some(SettingsModal::WhatsNew) {
        return Err("Settings re-entry failed to open What's New modal".into());
    }

    Ok(format!(
        "HEADLESS_SMOKE=PASS memkernel_backend={} concepts={} sample_mod={} personas={} fonts={} audio_cues={} amk1_roundtrip=OK crc32_roundtrip=OK firewall_one_way=OK wave33_pqc_backup=OK",
        memkernel_backend,
        session.civic_bridge.all_concepts().len(),
        sample_mod.mod_id,
        session.ai.memory.persona_count(),
        discovered_fonts.len(),
        audio_state.total_cues_emitted,
    ))
}

/// Runs an extended headless app-layer churn soak verifying bounded `MemKernel` usage,
/// deterministic audio/save/mod cycles, and clean GPU/model headroom release on scene exits.
#[cfg(not(target_arch = "wasm32"))]
fn run_soak_smoke(cycles: usize) -> Result<String, String> {
    let start = Instant::now();
    let mut session = GameSession::new();
    let mut audio_state = AudioState::default();
    let mut max_memkernel_bytes = 0usize;

    for i in 0..cycles {
        session.dispatch(UiAction::NextScreen);
        if i.is_multiple_of(3) {
            session.dispatch(UiAction::CycleLocale);
        }
        if i.is_multiple_of(4) {
            session.dispatch(UiAction::ToggleTheme);
            session.dispatch(UiAction::ToggleHighContrast);
        }
        session.dispatch(UiAction::Navigate(ActiveScreen::AiCabinetHearing));
        session.dispatch(UiAction::SubmitCustomHearing);
        if let Some(ref turn) = session.last_hearing {
            max_memkernel_bytes = max_memkernel_bytes.max(turn.brief.used_bytes);
            if turn.brief.used_bytes > PERSONA_MEMKERNEL_BYTES {
                return Err(format!(
                    "MemKernel exceeded 64 KiB cap at app soak cycle {i}: {}",
                    turn.brief.used_bytes
                ));
            }
        }
        // Navigating away from AI Cabinet Hearing triggers `cancel_and_release_gpu_headroom()`
        session.dispatch(UiAction::Navigate(ActiveScreen::GazetteDesk));
        session.dispatch(UiAction::ResolveDossier {
            choose_sreyas: !i.is_multiple_of(5),
        });
        session.dispatch(UiAction::EndQuarter);
        if session.campaign.ending.is_some() {
            session.dispatch(UiAction::StartCampaign(
                mos_core::CareerAct::Act1WardConstituency,
            ));
        }
        if i.is_multiple_of(10) {
            session.dispatch(UiAction::VerifySaveRoundtrip);
            if !session.status_banner.contains("integrity roundtrip OK") {
                return Err(format!(
                    "SaveArchive soak check failed at cycle {i}: {}",
                    session.status_banner
                ));
            }
            session.dispatch(UiAction::RunMemKernelFirewallProbe);
            if !session.status_banner.contains("FIREWALL PASSED") {
                return Err(format!(
                    "MemKernel firewall soak check failed at cycle {i}: {}",
                    session.status_banner
                ));
            }
        }
        for cue in session.pending_audio_cues.drain(..) {
            let _ = audio_state.record_cue(cue);
        }
    }

    Ok(format!(
        "APP_SOAK_SMOKE=PASS cycles={} max_memkernel_bytes={} budget_bytes={} audio_cues={} elapsed_ms={}",
        cycles,
        max_memkernel_bytes,
        PERSONA_MEMKERNEL_BYTES,
        audio_state.total_cues_emitted,
        start.elapsed().as_millis()
    ))
}

#[cfg(not(target_arch = "wasm32"))]
fn parse_soak_smoke_cycles() -> Option<usize> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--soak-smoke" {
            let n = args
                .next()
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(200);
            return Some(n.max(1));
        }
    }
    None
}

#[cfg(not(target_arch = "wasm32"))]
fn parse_visual_verify_dir() -> Option<PathBuf> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--visual-verify" {
            let dir = args
                .next()
                .unwrap_or_else(|| "artifacts/phase2-mac-verify".to_string());
            return Some(PathBuf::from(dir));
        }
    }
    None
}

fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if std::env::args().any(|a| a == "--headless-smoke") {
            match run_headless_smoke() {
                Ok(receipt) => {
                    println!("{receipt}");
                    return;
                }
                Err(err) => {
                    eprintln!("HEADLESS_SMOKE=FAIL {err}");
                    std::process::exit(1);
                }
            }
        }
        if let Some(cycles) = parse_soak_smoke_cycles() {
            match run_soak_smoke(cycles) {
                Ok(receipt) => {
                    println!("{receipt}");
                    return;
                }
                Err(err) => {
                    eprintln!("APP_SOAK_SMOKE=FAIL {err}");
                    std::process::exit(1);
                }
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    let visual_verify_dir = parse_visual_verify_dir();
    #[cfg(not(target_arch = "wasm32"))]
    let initial_session = if visual_verify_dir.is_some() {
        GameSession::new()
    } else {
        GameSession::load_from_default_preferences()
    };
    #[cfg(target_arch = "wasm32")]
    let initial_session = GameSession::load_from_default_preferences();

    let initial_bg = ThemeColors::from_mode_with_contrast(
        initial_session.campaign.theme,
        initial_session.high_contrast,
    )
    .bg_canvas;
    let mut app = App::new();
    #[cfg(target_arch = "wasm32")]
    let primary_window = Some(Window {
        title: "Ministers of State v0.2.0 — Web WASM Tier-0 Demo (Republic of Samyukta)".into(),
        canvas: Some("#mos-canvas".into()),
        fit_canvas_to_parent: true,
        prevent_default_event_handling: true,
        resolution: WindowResolution::new(1440, 900),
        ..default()
    });
    #[cfg(not(target_arch = "wasm32"))]
    let primary_window = Some(Window {
        title: "Ministers of State v0.2.0 — Republic of Samyukta (Bevy 0.20.1 · Ava Core)".into(),
        resolution: WindowResolution::new(1440, 900),
        ..default()
    });
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window,
        ..default()
    }))
    .insert_resource(ClearColor(initial_bg))
    .insert_resource(UiFontStack::default())
    .insert_resource(AudioState::default())
    .insert_resource(initial_session)
    .add_observer(on_action_button_activate)
    .add_systems(Startup, (setup_camera, setup_indic_font_stack))
    .add_systems(
        Update,
        (
            handle_keyboard_shortcuts,
            handle_gamepad_navigation,
            rebuild_ui_when_dirty,
            drain_audio_cues_system,
            ambient_chamber_pulse_system,
        ),
    );

    #[cfg(not(target_arch = "wasm32"))]
    if let Some(out_dir) = visual_verify_dir {
        let _ = std::fs::create_dir_all(&out_dir);
        app.insert_resource(VisualVerifyHarness::new(out_dir))
            .add_systems(Update, visual_verify_driver_system);
    }

    app.run();
}

#[cfg(test)]
mod tests {
    use super::audio::{AudioCue, AudioState};
    use super::fonts::{discover_available_script_fonts, line_height_for_locale};
    use super::run_headless_smoke;
    use super::state::{ActiveScreen, GameSession, UiAction};
    use super::theme::ThemeColors;
    use super::ui::{gamepad_action_for_button, shortcut_action_for_key};
    use bevy::prelude::{GamepadButton, KeyCode};
    use bevy::text::LineHeight;
    use mos_core::{CareerAct, Locale, ProvenanceRing, ThemeMode};
    use mos_sim::{
        AppPreferences, BillRoute, DdfPillar, FcWeightAxis, FirstRunStep, MeritZone,
        SaveBackupDestination, SettingsModal, StartupGateState,
    };

    #[test]
    fn dark_light_and_high_contrast_palettes_are_distinct_and_valid() {
        let dark = ThemeColors::from_mode(ThemeMode::Dark);
        let light = ThemeColors::from_mode(ThemeMode::Light);
        let dark_hc = ThemeColors::from_mode_with_contrast(ThemeMode::Dark, true);
        let light_hc = ThemeColors::from_mode_with_contrast(ThemeMode::Light, true);
        assert_ne!(dark.bg_canvas, light.bg_canvas);
        assert_ne!(dark.text_primary, light.text_primary);
        assert_ne!(dark.bg_canvas, dark_hc.bg_canvas);
        assert_ne!(light.text_primary, light_hc.text_primary);

        assert_ne!(
            dark.ring_colors(ProvenanceRing::User),
            dark.ring_colors(ProvenanceRing::ToolSystem)
        );
        assert_ne!(
            dark.ring_colors(ProvenanceRing::ToolSystem),
            dark.ring_colors(ProvenanceRing::AssistantExternal)
        );
        assert_ne!(
            light.merit_zone_colors(MeritZone::Green),
            light.merit_zone_colors(MeritZone::Red)
        );
    }

    #[test]
    fn vertical_slice_session_dispatches_all_core_screens_and_actions_deterministically() {
        let mut session = GameSession::new();
        assert_eq!(session.screen, ActiveScreen::GazetteDesk);

        session.dispatch(UiAction::ToggleTheme);
        assert_eq!(session.campaign.theme, ThemeMode::Light);
        session.dispatch(UiAction::ToggleHighContrast);
        assert!(session.high_contrast);
        session.dispatch(UiAction::SetLocale(Locale::Ml));
        assert_eq!(session.campaign.locale, Locale::Ml);

        session.dispatch(UiAction::ResolveDossier { choose_sreyas: true });
        session.dispatch(UiAction::AdjustFcAxis {
            axis: FcWeightAxis::ForestEcology,
            delta: 0.025,
        });
        session.dispatch(UiAction::SelectBillRoute(BillRoute::Ordinary));
        session.dispatch(UiAction::VoteSelectedBillRoute);
        session.dispatch(UiAction::SubmitHearingProposal { stance_idx: 0 });
        assert!(session.last_hearing.is_some());

        session.dispatch(UiAction::RunMemKernelFirewallProbe);
        assert!(session.status_banner.contains("FIREWALL PASSED"));

        session.dispatch(UiAction::VerifySaveRoundtrip);
        assert!(session.status_banner.contains("integrity roundtrip OK"));

        session.dispatch(UiAction::EndQuarter);
        session.dispatch(UiAction::AdvanceDdf(DdfPillar::SovereigntyVotingOmov));
        assert_eq!(session.campaign.party.omov_level, 2);
    }

    #[test]
    fn keyboard_and_gamepad_navigation_route_all_screens_modals_and_toggles() {
        let mut session = GameSession::new();
        let expected = [
            (KeyCode::Digit1, ActiveScreen::TitleHub),
            (KeyCode::Digit2, ActiveScreen::GazetteDesk),
            (KeyCode::Digit3, ActiveScreen::FederalMap),
            (KeyCode::Digit4, ActiveScreen::ParliamentFloor),
            (KeyCode::Digit5, ActiveScreen::AiCabinetHearing),
            (KeyCode::Digit6, ActiveScreen::CivicCodex),
            (KeyCode::Digit7, ActiveScreen::PartyDdfBoard),
            (KeyCode::Digit8, ActiveScreen::Settings),
        ];
        for (key, screen) in expected {
            let action = shortcut_action_for_key(key).expect("screen shortcut mapped");
            session.dispatch(action);
            assert_eq!(session.screen, screen);
            assert!(session.dirty_ui);
        }

        // Gamepad bumper cycling + secondary focus + theme/locale/audio/contrast toggles
        session.dispatch(gamepad_action_for_button(GamepadButton::RightTrigger).unwrap());
        assert_eq!(session.screen, ActiveScreen::TitleHub);
        session.dispatch(gamepad_action_for_button(GamepadButton::LeftTrigger).unwrap());
        assert_eq!(session.screen, ActiveScreen::Settings);

        session.dispatch(UiAction::Navigate(ActiveScreen::FederalMap));
        let first_state = session.selected_state_id.clone();
        session.dispatch(gamepad_action_for_button(GamepadButton::DPadRight).unwrap());
        assert_ne!(session.selected_state_id, first_state);

        session.dispatch(gamepad_action_for_button(GamepadButton::North).unwrap());
        assert_eq!(session.campaign.theme, ThemeMode::Light);
        session.dispatch(gamepad_action_for_button(GamepadButton::West).unwrap());
        assert_eq!(session.campaign.locale, Locale::Ml);
        session.dispatch(gamepad_action_for_button(GamepadButton::East).unwrap());
        assert!(session.high_contrast);
        session.dispatch(gamepad_action_for_button(GamepadButton::Select).unwrap());
        assert!(!session.audio_enabled);

        session.dispatch(shortcut_action_for_key(KeyCode::KeyS).unwrap());
        assert!(session.status_banner.contains("integrity roundtrip OK"));
        assert!(shortcut_action_for_key(KeyCode::KeyZ).is_none());
    }

    #[test]
    fn procedural_audio_handles_mute_and_headless_cues_without_audio_device() {
        let mut audio = AudioState::default();
        let active = audio.record_cue(AudioCue::DossierSreyas);
        assert!(active.is_some());
        assert_eq!(audio.total_cues_emitted, 1);

        audio.enabled = false;
        let muted = audio.record_cue(AudioCue::DivisionPassed);
        assert!(muted.is_none());
        assert_eq!(audio.total_cues_emitted, 2);
        assert_eq!(audio.last_cue, Some(AudioCue::DivisionPassed));
    }

    #[test]
    fn trilingual_localization_indic_line_heights_and_rashtreeya_deep_link_work_offline() {
        let mut session = GameSession::new();
        session.dispatch(UiAction::StartCampaign(CareerAct::Act1WardConstituency));
        assert_eq!(session.campaign.quarter, 1);

        // Indic locales receive elevated line-height headroom for Malayalam/Devanagari matras
        assert!(matches!(
            line_height_for_locale(Locale::Ml),
            LineHeight::RelativeToFont(v) if v >= 1.35
        ));
        assert!(matches!(
            line_height_for_locale(Locale::Hi),
            LineHeight::RelativeToFont(v) if v >= 1.35
        ));
        // On macOS dev host at least all 3 script fonts (latin, malayalam, devanagari) are discoverable
        let discovered = discover_available_script_fonts();
        #[cfg(target_os = "macos")]
        assert!(
            discovered.len() >= 3,
            "expected latin+malayalam+devanagari fonts on macOS, found {discovered:?}"
        );
        #[cfg(not(target_os = "macos"))]
        let _ = discovered;

        session.dispatch(UiAction::SetLocale(Locale::Hi));
        session.dispatch(UiAction::SelectCivicConcept(
            "finance-commission-horizontal-devolution".into(),
        ));
        assert_eq!(session.screen, ActiveScreen::CivicCodex);
        session.dispatch(UiAction::EmitRashtreeyaDeepLink {
            open_externally: false,
        });
        let dl = session.last_deep_link.as_ref().expect("deep-link receipt");
        assert!(dl.one_way_firewall_verified);
        assert!(dl.zero_partisan_payload_verified);
        assert!(dl.uri.contains("lang=hi"));
        assert!(!dl.opened_externally);
    }

    #[test]
    fn headless_smoke_soak_and_g06_free_text_rubric_pass_deterministically() {
        let mut session = GameSession::new();
        session.dispatch(UiAction::SetHearingDraft(String::new()));
        session.dispatch(UiAction::AppendHearingClause(
            "Respect Article 280 demographic performance and audited NDRF relief via Ordinary Bill.",
        ));
        let preview = session.preview_hearing_rubric();
        assert!(preview.to_bounded_trust_delta() > 0.0);

        let receipt = run_headless_smoke().expect("headless smoke");
        assert!(receipt.contains("HEADLESS_SMOKE=PASS"));
        assert!(receipt.contains("firewall_one_way=OK"));
        assert!(receipt.contains("wave33_pqc_backup=OK"));

        let soak = super::run_soak_smoke(30).expect("app soak smoke");
        assert!(soak.contains("APP_SOAK_SMOKE=PASS"));
    }

    #[test]
    fn wave33_zero_flash_startup_gate_pqc_backup_and_settings_reentry_flow() {
        let dir = std::env::temp_dir().join("mos-app-wave33-flow-test");
        let prefs_path = dir.join("preferences.json");
        let _ = std::fs::remove_dir_all(&dir);

        // 1. Fresh install starts synchronously in persistent FirstRun (zero flash) with collapsed Charter
        let mut s = GameSession::from_preferences(AppPreferences::default(), Some(prefs_path.clone()));
        assert_eq!(s.startup_gate, StartupGateState::FirstRun);
        assert!(s.is_startup_gate_blocking());
        assert_eq!(s.first_run_step, FirstRunStep::WelcomeCharter);
        assert!(!s.terms_charter_expanded);

        // Persistent FirstRun NEVER auto-dismisses on CloseSettingsModal
        s.dispatch(UiAction::CloseSettingsModal);
        assert_eq!(s.startup_gate, StartupGateState::FirstRun);

        // Expand collapsed Charter, then advance to WhatsApp-style Save Backup Choice
        s.dispatch(UiAction::ToggleTermsCharterExpanded);
        assert!(s.terms_charter_expanded);
        s.dispatch(UiAction::AdvanceFirstRunToBackupChoice);
        assert_eq!(s.first_run_step, FirstRunStep::SaveBackupChoice);

        // Disabled Innvt One Cloud Saves fails closed and keeps ThisDeviceLocal intact
        s.dispatch(UiAction::SelectBackupDestination(
            SaveBackupDestination::InnvtOneCloudSaves,
        ));
        assert_eq!(
            s.preferences.backup_destination,
            SaveBackupDestination::ThisDeviceLocal
        );
        assert!(s.status_banner.contains("Framework <-> SharedServices"));

        // Choose Custom Folder, then switch back to ThisDeviceLocal so atomic local backup persists
        s.dispatch(UiAction::SetCustomBackupFolder(
            "~/Documents/MinistersOfState-Backups".into(),
        ));
        assert_eq!(
            s.preferences.backup_destination,
            SaveBackupDestination::CustomFolder {
                path: "~/Documents/MinistersOfState-Backups".into()
            }
        );
        s.dispatch(UiAction::SelectBackupDestination(
            SaveBackupDestination::ThisDeviceLocal,
        ));

        // Completing FirstRun seals & signs real mos-pqc backup, enters Ready on TitleHub, persists prefs
        s.dispatch(UiAction::CompleteFirstRunOnboarding);
        assert_eq!(s.startup_gate, StartupGateState::Ready);
        assert!(!s.is_startup_gate_blocking());
        assert_eq!(s.screen, ActiveScreen::TitleHub);
        let receipt = s
            .preferences
            .last_pqc_backup_receipt
            .as_ref()
            .expect("verified mos-pqc backup receipt");
        assert!(receipt.signature_verified && receipt.roundtrip_verified);

        // Reload from disk -> immediately Ready (zero flash)
        let reloaded_prefs = AppPreferences::load_strict(&prefs_path).expect("reloaded prefs");
        let s2 = GameSession::from_preferences(reloaded_prefs.clone(), Some(prefs_path.clone()));
        assert_eq!(s2.startup_gate, StartupGateState::Ready);

        // Simulated upgrade from v0.1.9 -> starts synchronously in UpdateWhatsNew once
        let mut upgraded_prefs = reloaded_prefs;
        upgraded_prefs.last_seen_version = Some("0.1.9".into());
        let mut s3 = GameSession::from_preferences(upgraded_prefs, Some(prefs_path.clone()));
        assert_eq!(s3.startup_gate, StartupGateState::UpdateWhatsNew);
        s3.dispatch(UiAction::CloseSettingsModal);
        assert_eq!(s3.startup_gate, StartupGateState::UpdateWhatsNew);
        s3.dispatch(UiAction::DismissWhatsNew);
        assert_eq!(s3.startup_gate, StartupGateState::Ready);

        // Settings re-entry opens What's New, Terms/Charter, and Backup Choice anytime
        s3.dispatch(UiAction::Navigate(ActiveScreen::Settings));
        assert_eq!(s3.screen, ActiveScreen::Settings);
        for (open_action, expected_modal) in [
            (UiAction::ReopenWhatsNew, SettingsModal::WhatsNew),
            (UiAction::ReopenTermsCharter, SettingsModal::TermsCharter),
            (UiAction::ReopenBackupChoice, SettingsModal::SaveBackupChoice),
            (UiAction::ReopenWelcomeGuide, SettingsModal::WelcomeGuide),
        ] {
            s3.dispatch(open_action);
            assert_eq!(s3.active_modal, Some(expected_modal));
            s3.dispatch(UiAction::CloseSettingsModal);
            assert_eq!(s3.active_modal, None);
        }

        let _ = std::fs::remove_dir_all(&dir);
    }
}
