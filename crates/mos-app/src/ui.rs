#![forbid(unsafe_code)]

//! Pure-Rust Bevy `0.20.1` ECS UI rendering all 7 vertical-slice & Phase 3 views (`G01`–`G08`) of
//! Figma `MinisterOfState` (`w4jEVERtwwGCdQ8BHdsLks`) with Dark/Light + WCAG AAA+ High-Contrast
//! hot-switching, full trilingual `EN`/`ML`/`HI` labels shaped via `parley`/`harfrust`/`swash`
//! `UiFontStack`, interactive `G04` 16th FC weight sliders, `G05` 540-seat proportional hemicycle,
//! Bill Route Toggle, `G06` live `MemKernel` trust-ring inspector, `G07` read-only Rashtreeya
//! deep-link emitter, and full Keyboard + Gamepad navigation.

use crate::fonts::{UiFontStack, line_height_for_locale};
use crate::state::{
    ActiveScreen, GameSession, HEARING_CLAUSE_CHIPS, HEARING_PROPOSAL_PRESETS, UiAction,
};
use crate::theme::ThemeColors;
use bevy::prelude::*;
use bevy::text::LineHeight;
use bevy::ui_widgets::{Activate, Button as UiButton};
use mos_core::{CareerAct, Locale, ProvenanceRing};
use mos_data::{samyukta_personas, ui_label};
use mos_sim::{
    BillRoute, CURRENT_APP_VERSION, CUSTOM_BACKUP_FOLDER_PRESETS, DdfPillar, FcWeightAxis,
    FirstRunStep, PQC_BACKUP_CIPHER_LABEL, SaveBackupDestination, SettingsModal, StartupGateState,
    TERMS_PRIVACY_CHARTER, WELCOME_HIGHLIGHTS, WHATS_NEW_V0_2_0,
};

/// Marker component for the single root UI container rebuilt whenever `GameSession::dirty_ui` is set.
#[derive(Component)]
pub struct UiRoot;

/// Interactive button binding a Bevy `0.20` `ui_widgets::Button` entity to a deterministic `UiAction`.
#[derive(Component, Clone)]
pub struct ActionButton(pub UiAction);

/// Shared typography styling passed down the UI builder tree.
struct TextStyleCtx<'a> {
    fonts: &'a UiFontStack,
    line_height: LineHeight,
}

/// Global Bevy `0.20` observer handling pointer clicks & keyboard activation (`Enter`/`Space`)
/// emitted by `bevy::ui_widgets::Button`.
pub fn on_action_button_activate(
    activate: On<Activate>,
    q: Query<&ActionButton>,
    mut session: ResMut<GameSession>,
) {
    if let Ok(btn) = q.get(activate.entity) {
        session.dispatch(btn.0.clone());
    }
}

/// Maps single-key ministerial desk & accessibility shortcuts to deterministic `UiAction`s.
pub fn shortcut_action_for_key(key: KeyCode) -> Option<UiAction> {
    match key {
        KeyCode::Digit1 => Some(UiAction::Navigate(ActiveScreen::TitleHub)),
        KeyCode::Digit2 => Some(UiAction::Navigate(ActiveScreen::GazetteDesk)),
        KeyCode::Digit3 => Some(UiAction::Navigate(ActiveScreen::FederalMap)),
        KeyCode::Digit4 => Some(UiAction::Navigate(ActiveScreen::ParliamentFloor)),
        KeyCode::Digit5 => Some(UiAction::Navigate(ActiveScreen::AiCabinetHearing)),
        KeyCode::Digit6 => Some(UiAction::Navigate(ActiveScreen::CivicCodex)),
        KeyCode::Digit7 => Some(UiAction::Navigate(ActiveScreen::PartyDdfBoard)),
        KeyCode::Digit8 => Some(UiAction::Navigate(ActiveScreen::Settings)),
        KeyCode::Escape => Some(UiAction::CloseSettingsModal),
        KeyCode::Tab | KeyCode::ArrowRight => Some(UiAction::NextScreen),
        KeyCode::ArrowLeft => Some(UiAction::PrevScreen),
        KeyCode::ArrowDown => Some(UiAction::CycleSecondaryFocus(1)),
        KeyCode::ArrowUp => Some(UiAction::CycleSecondaryFocus(-1)),
        KeyCode::KeyT => Some(UiAction::ToggleTheme),
        KeyCode::KeyL => Some(UiAction::CycleLocale),
        KeyCode::KeyM => Some(UiAction::ToggleAudio),
        KeyCode::KeyH => Some(UiAction::ToggleHighContrast),
        KeyCode::KeyE => Some(UiAction::EndQuarter),
        KeyCode::KeyS => Some(UiAction::VerifySaveRoundtrip),
        KeyCode::KeyR => Some(UiAction::EmitRashtreeyaDeepLink {
            open_externally: true,
        }),
        _ => None,
    }
}

/// Maps cross-platform controller buttons (`bevy_gilrs` `GamepadButton`) to deterministic `UiAction`s.
pub fn gamepad_action_for_button(btn: GamepadButton) -> Option<UiAction> {
    match btn {
        GamepadButton::LeftTrigger => Some(UiAction::PrevScreen),
        GamepadButton::RightTrigger => Some(UiAction::NextScreen),
        GamepadButton::DPadLeft | GamepadButton::DPadUp => Some(UiAction::CycleSecondaryFocus(-1)),
        GamepadButton::DPadRight | GamepadButton::DPadDown => Some(UiAction::CycleSecondaryFocus(1)),
        GamepadButton::South => Some(UiAction::PrimaryScreenAction),
        GamepadButton::West => Some(UiAction::CycleLocale),
        GamepadButton::North => Some(UiAction::ToggleTheme),
        GamepadButton::East => Some(UiAction::ToggleHighContrast),
        GamepadButton::Start => Some(UiAction::EndQuarter),
        GamepadButton::Select => Some(UiAction::ToggleAudio),
        _ => None,
    }
}

/// Returns `true` for harmless visual/accessibility preview toggles allowed during startup overlays.
fn is_safe_overlay_preview_action(action: &UiAction) -> bool {
    matches!(
        action,
        UiAction::ToggleTheme
            | UiAction::CycleLocale
            | UiAction::ToggleAudio
            | UiAction::ToggleHighContrast
    )
}

/// Handles keyboard navigation (`1`–`8`, `Tab`/`←`/`→`, `↑`/`↓`, `T`, `L`, `M`, `H`, `R`, `E`, `S`, `Esc`).
/// Strictly preserves persistent `FirstRun` & `UpdateWhatsNew` startup gates (never auto-dismisses).
pub fn handle_keyboard_shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    mut session: ResMut<GameSession>,
) {
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let gate_blocking = session.is_startup_gate_blocking();
    let modal_open = session.active_modal.is_some();

    for key in keys.get_just_pressed() {
        if *key == KeyCode::Tab && shift {
            if !gate_blocking && !modal_open {
                session.dispatch(UiAction::PrevScreen);
            }
            break;
        }
        if let Some(action) = shortcut_action_for_key(*key) {
            if gate_blocking {
                if is_safe_overlay_preview_action(&action) {
                    session.dispatch(action);
                }
                break;
            }
            if modal_open {
                if matches!(action, UiAction::CloseSettingsModal)
                    || is_safe_overlay_preview_action(&action)
                {
                    session.dispatch(action);
                }
                break;
            }
            session.dispatch(action);
            break;
        }
    }
}

/// Handles connected controller navigation across all menus, hemicycle, and modals (`bevy_gilrs`).
pub fn handle_gamepad_navigation(
    gamepads: Query<&Gamepad>,
    mut session: ResMut<GameSession>,
) {
    const CHECKED: [GamepadButton; 12] = [
        GamepadButton::LeftTrigger,
        GamepadButton::RightTrigger,
        GamepadButton::DPadLeft,
        GamepadButton::DPadRight,
        GamepadButton::DPadUp,
        GamepadButton::DPadDown,
        GamepadButton::South,
        GamepadButton::West,
        GamepadButton::North,
        GamepadButton::East,
        GamepadButton::Start,
        GamepadButton::Select,
    ];
    let gate_blocking = session.is_startup_gate_blocking();
    let modal_open = session.active_modal.is_some();
    for pad in &gamepads {
        for btn in CHECKED {
            if pad.just_pressed(btn)
                && let Some(action) = gamepad_action_for_button(btn)
            {
                if (gate_blocking || modal_open) && !is_safe_overlay_preview_action(&action) {
                    return;
                }
                session.dispatch(action);
                return;
            }
        }
    }
}

/// Rebuilds the declarative Bevy `0.20` UI tree whenever simulation, theme, locale, or active tab changes.
pub fn rebuild_ui_when_dirty(
    mut commands: Commands,
    mut session: ResMut<GameSession>,
    mut clear_color: ResMut<ClearColor>,
    font_stack: Res<UiFontStack>,
    existing_roots: Query<Entity, With<UiRoot>>,
) {
    if !session.dirty_ui {
        return;
    }
    session.dirty_ui = false;

    for e in &existing_roots {
        commands.entity(e).despawn();
    }

    let colors = ThemeColors::from_mode_with_contrast(session.campaign.theme, session.high_contrast);
    clear_color.0 = colors.bg_canvas;

    let tx = TextStyleCtx {
        fonts: &font_stack,
        line_height: line_height_for_locale(session.campaign.locale),
    };

    let hearing_brief = if session.startup_gate == StartupGateState::Ready
        && session.active_modal.is_none()
        && session.screen == ActiveScreen::AiCabinetHearing
    {
        let pid = session.selected_persona_id.clone();
        session
            .ai
            .memory
            .build_hearing_brief(&pid, "federal finance devolution audit", 1024)
            .ok()
    } else {
        None
    };

    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(14.0)),
                row_gap: Val::Px(8.0),
                ..default()
            },
            BackgroundColor(colors.bg_canvas),
        ))
        .with_children(|root| {
            // Zero-Flash 3-State Startup Gate: FirstRun and UpdateWhatsNew own Frame 0 completely.
            match session.startup_gate {
                StartupGateState::FirstRun => {
                    spawn_wave33_first_run_overlay(root, &session, &colors, &tx);
                    return;
                }
                StartupGateState::UpdateWhatsNew => {
                    spawn_wave33_whats_new_overlay(root, &session, &colors, &tx, true);
                    return;
                }
                StartupGateState::Ready => {}
            }

            if let Some(modal) = session.active_modal {
                match modal {
                    SettingsModal::WhatsNew => {
                        spawn_wave33_whats_new_overlay(root, &session, &colors, &tx, false);
                    }
                    SettingsModal::TermsCharter => {
                        spawn_wave33_charter_modal(root, &session, &colors, &tx);
                    }
                    SettingsModal::SaveBackupChoice => {
                        spawn_wave33_backup_choice_overlay(root, &session, &colors, &tx, false);
                    }
                    SettingsModal::WelcomeGuide => {
                        spawn_wave33_welcome_guide_modal(root, &session, &colors, &tx);
                    }
                }
                return;
            }

            spawn_top_command_bar(root, &session, &colors, &tx);
            spawn_nav_bar(root, &session, &colors, &tx);

            root.spawn((Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                overflow: Overflow::clip(),
                ..default()
            },))
                .with_children(|body| match session.screen {
                    ActiveScreen::TitleHub => spawn_screen_g01_hub(body, &session, &colors, &tx),
                    ActiveScreen::GazetteDesk => {
                        spawn_screen_g02_g03_gazette(body, &session, &colors, &tx)
                    }
                    ActiveScreen::FederalMap => {
                        spawn_screen_g04_federal_map(body, &session, &colors, &tx)
                    }
                    ActiveScreen::ParliamentFloor => {
                        spawn_screen_g05_parliament(body, &session, &colors, &tx)
                    }
                    ActiveScreen::AiCabinetHearing => {
                        spawn_screen_g06_hearing(
                            body,
                            &session,
                            &colors,
                            &tx,
                            hearing_brief.as_ref(),
                        );
                    }
                    ActiveScreen::CivicCodex => {
                        spawn_screen_g07_codex(body, &session, &colors, &tx)
                    }
                    ActiveScreen::PartyDdfBoard => {
                        spawn_screen_g08_ddf(body, &session, &colors, &tx)
                    }
                    ActiveScreen::Settings => {
                        spawn_screen_g09_settings(body, &session, &colors, &tx)
                    }
                });

            spawn_footer_toast(root, &session, &colors, &tx);
        });
}

fn spawn_top_command_bar(
    parent: &mut ChildSpawnerCommands,
    session: &GameSession,
    c: &ThemeColors,
    tx: &TextStyleCtx<'_>,
) {
    let camp = &session.campaign;
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(9.0)),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(c.bg_surface_solid),
            BorderColor::all(c.border_hairline),
        ))
        .with_children(|row| {
            row.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(2.0),
                ..default()
            })
            .with_children(|col| {
                spawn_text(col, ui_label("game_title", camp.locale), 16.0, c.seal_bronze, tx);
                spawn_text(
                    col,
                    &format!(
                        "{} · Q{}/{} · {} · AP {}/{}",
                        camp.federation_name,
                        camp.quarter,
                        camp.max_quarters,
                        camp.act.title(),
                        camp.action_points,
                        camp.max_action_points
                    ),
                    11.0,
                    c.text_secondary,
                    tx,
                );
            });

            row.spawn(Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                flex_wrap: FlexWrap::Wrap,
                ..default()
            })
            .with_children(|right| {
                spawn_pill(right, &camp.compass.label(), c.chamber_emerald, c.tint_emerald, tx);
                spawn_button(
                    right,
                    ui_label(
                        if session.audio_enabled { "audio_on" } else { "audio_muted" },
                        camp.locale,
                    ),
                    UiAction::ToggleAudio,
                    c.bg_surface_elevated,
                    if session.audio_enabled { c.chamber_emerald } else { c.text_secondary },
                    c.border_strong,
                    tx,
                );
                spawn_button(
                    right,
                    ui_label(
                        if session.high_contrast {
                            "contrast_high"
                        } else {
                            "contrast_standard"
                        },
                        camp.locale,
                    ),
                    UiAction::ToggleHighContrast,
                    c.bg_surface_elevated,
                    if session.high_contrast { c.seal_bronze } else { c.text_primary },
                    c.border_strong,
                    tx,
                );
                spawn_button(
                    right,
                    camp.theme.badge_label(),
                    UiAction::ToggleTheme,
                    c.bg_surface_elevated,
                    c.text_primary,
                    c.border_strong,
                    tx,
                );
                spawn_button(
                    right,
                    camp.locale.native_label(),
                    UiAction::CycleLocale,
                    c.bg_surface_elevated,
                    c.seal_bronze,
                    c.border_hairline,
                    tx,
                );
                spawn_button(
                    right,
                    ui_label("end_quarter", camp.locale),
                    UiAction::EndQuarter,
                    c.chamber_emerald,
                    c.text_on_accent,
                    c.chamber_emerald,
                    tx,
                );
            });
        });
}

fn spawn_nav_bar(
    parent: &mut ChildSpawnerCommands,
    session: &GameSession,
    c: &ThemeColors,
    tx: &TextStyleCtx<'_>,
) {
    let loc = session.campaign.locale;
    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            column_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|bar| {
            bar.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(6.0),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                for tab in ActiveScreen::NAV_TABS {
                    let active = session.screen == tab;
                    let (bg, fg, border) = if active {
                        (c.tint_emerald, c.chamber_emerald, c.chamber_emerald)
                    } else {
                        (c.bg_surface_solid, c.text_secondary, c.border_strong)
                    };
                    spawn_button(
                        row,
                        ui_label(tab.nav_label_key(), loc),
                        UiAction::Navigate(tab),
                        bg,
                        fg,
                        border,
                        tx,
                    );
                }
            });

            spawn_pill(
                bar,
                session.ai.tier.badge_label(),
                c.judiciary_slate,
                c.tint_judiciary,
                tx,
            );
        });
}

fn spawn_screen_g01_hub(
    parent: &mut ChildSpawnerCommands,
    session: &GameSession,
    c: &ThemeColors,
    tx: &TextStyleCtx<'_>,
) {
    let camp = &session.campaign;
    spawn_card(parent, c, |card| {
        spawn_pill(
            card,
            "100% PURE-RUST BEVY 0.20.1 · ZERO CLOUD · AVA CORE + MEMKERNEL · Innvt.MosScenarioMod.v1",
            c.chamber_emerald,
            c.tint_emerald,
            tx,
        );
        spawn_text(card, ui_label("game_title", camp.locale), 26.0, c.text_primary, tx);
        spawn_text(card, ui_label("tagline", camp.locale), 15.0, c.seal_bronze, tx);
        spawn_text(
            card,
            "Fictionalized parliamentary federation (Republic of Samyukta · 8 Archetype States + Indraprastha NCT · 540 Jan Sabha / 240 Rajya Parishad seats · full 20-quarter trilingual EN/ML/HI deck). All real-world Indian constitutional education flows strictly ONE-WAY from Rashtreeya [T] via Innvt.CivicConcepts.v1.",
            12.0,
            c.text_secondary,
            tx,
        );

        card.spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(8.0),
            margin: UiRect::top(Val::Px(4.0)),
            ..default()
        })
        .with_children(|row| {
            for loc in Locale::ALL {
                let active = camp.locale == loc;
                spawn_button(
                    row,
                    loc.native_label(),
                    UiAction::SetLocale(loc),
                    if active { c.tint_bronze } else { c.bg_surface_elevated },
                    if active { c.seal_bronze } else { c.text_primary },
                    if active { c.seal_bronze } else { c.border_strong },
                    tx,
                );
            }
            spawn_button(
                row,
                "Load Sample Mod: Southern Maritime Confederation (4 States) [->]",
                UiAction::LoadSampleScenarioMod,
                c.tint_judiciary,
                c.judiciary_slate,
                c.judiciary_slate,
                tx,
            );
        });

        card.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(10.0),
            margin: UiRect::top(Val::Px(6.0)),
            ..default()
        })
        .with_children(|acts| {
            for (act, subtitle) in [
                (
                    CareerAct::Act1WardConstituency,
                    "Q1 Full Career · Grassroots Ward Sabha & DDF Organization",
                ),
                (
                    CareerAct::Act2MinisterOfStateAttached,
                    "Q6 Vertical Slice · Attached MoS Dual-Key Concurrence",
                ),
                (
                    CareerAct::Act3UnionCabinetOrCm,
                    "Q11 High Stakes · Union Cabinet & 16th FC Devolution",
                ),
            ] {
                acts.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(12.0)),
                        row_gap: Val::Px(6.0),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(c.bg_surface_elevated),
                    BorderColor::all(c.border_hairline),
                ))
                .with_children(|box_col| {
                    spawn_text(box_col, act.title(), 13.0, c.text_primary, tx);
                    spawn_text(box_col, subtitle, 12.0, c.text_secondary, tx);
                    spawn_button(
                        box_col,
                        "Launch Campaign ->",
                        UiAction::StartCampaign(act),
                        c.chamber_emerald,
                        c.text_on_accent,
                        c.chamber_emerald,
                        tx,
                    );
                });
            }
        });

        spawn_text(
            card,
            &format!(
                "Indic Shaping Fonts Loaded: {} · {}",
                tx.fonts.loaded_scripts.len(),
                ui_label("settings_hint", camp.locale)
            ),
            11.0,
            c.text_secondary,
            tx,
        );
    });
}

fn spawn_screen_g02_g03_gazette(
    parent: &mut ChildSpawnerCommands,
    session: &GameSession,
    c: &ThemeColors,
    tx: &TextStyleCtx<'_>,
) {
    let camp = &session.campaign;
    let loc = camp.locale;

    if let Some(ending) = camp.ending {
        spawn_card(parent, c, |card| {
            spawn_pill(card, "CAMPAIGN CONCLUDED", c.seal_bronze, c.tint_bronze, tx);
            spawn_text(card, ending.title(), 22.0, c.chamber_emerald, tx);
            spawn_text(
                card,
                &format!(
                    "Final Q{} · Institutional Trust {:.0}/100 · Debt/GDP {:.1}% · Compass {} · DDF Pillars {}/6",
                    camp.quarter,
                    camp.institutional_trust,
                    camp.fiscal.union_debt_to_gdp_pct(),
                    camp.compass.label(),
                    camp.party.constitutionalized_pillars()
                ),
                13.0,
                c.text_primary,
                tx,
            );
            spawn_button(
                card,
                "Start Fresh Q6 Vertical Slice",
                UiAction::StartCampaign(CareerAct::Act2MinisterOfStateAttached),
                c.chamber_emerald,
                c.text_on_accent,
                c.chamber_emerald,
                tx,
            );
        });
        return;
    }

    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_grow: 1.0,
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(10.0),
            ..default()
        })
        .with_children(|cols| {
            // Left Column: 3-Paper Morning Gazette Monitor ([A] vs [T])
            cols.spawn((
                Node {
                    width: Val::Percent(30.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(12.0)),
                    row_gap: Val::Px(8.0),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(c.bg_surface_solid),
                BorderColor::all(c.border_hairline),
            ))
            .with_children(|left| {
                spawn_text(left, ui_label("gazette_monitor", loc), 13.0, c.seal_bronze, tx);
                for h in &camp.morning_gazette {
                    let (fg, bg) = c.ring_colors(h.ring);
                    left.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Column,
                            padding: UiRect::all(Val::Px(8.0)),
                            row_gap: Val::Px(4.0),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            ..default()
                        },
                        BackgroundColor(c.bg_surface_elevated),
                        BorderColor::all(c.border_strong),
                    ))
                    .with_children(|item| {
                        spawn_pill(item, &format!("{} · {}", h.outlet, h.ring.tag()), fg, bg, tx);
                        spawn_text(item, &h.headline, 12.0, c.text_primary, tx);
                        spawn_text(item, &h.footnote, 11.0, c.text_secondary, tx);
                    });
                }
            });

            // Center Column: Urgent Quarterly Dossier + Dual-Key Concurrence
            cols.spawn((
                Node {
                    width: Val::Percent(42.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(14.0)),
                    row_gap: Val::Px(9.0),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(c.bg_surface_solid),
                BorderColor::all(c.border_hairline),
            ))
            .with_children(|center| {
                let dual_ok = camp.dual_key_unlocked();
                spawn_pill(
                    center,
                    ui_label(
                        if dual_ok {
                            "dual_key_unlocked"
                        } else {
                            "dual_key_locked"
                        },
                        loc,
                    ),
                    if dual_ok { c.chamber_emerald } else { c.rajya_crimson },
                    if dual_ok { c.tint_emerald } else { c.tint_crimson },
                    tx,
                );

                if let Some(dossier) = camp.current_dossier() {
                    let resolved = camp.resolved_dossier_quarters.contains(&camp.quarter);
                    spawn_text(
                        center,
                        &format!(
                            "{} {} · Q{}",
                            ui_label("urgent_dossier", loc),
                            dossier.code,
                            dossier.quarter
                        ),
                        12.0,
                        c.seal_bronze,
                        tx,
                    );
                    spawn_text(center, dossier.title.get(loc), 17.0, c.text_primary, tx);
                    spawn_text(center, dossier.briefing.get(loc), 13.0, c.text_secondary, tx);

                    if resolved {
                        spawn_pill(
                            center,
                            ui_label("dossier_resolved", loc),
                            c.chamber_emerald,
                            c.tint_emerald,
                            tx,
                        );
                    } else {
                        spawn_button(
                            center,
                            &format!(
                                "{} · {} (1 AP)",
                                ui_label("sreyas_prefix", loc),
                                dossier.sreyas_label.get(loc)
                            ),
                            UiAction::ResolveDossier { choose_sreyas: true },
                            c.chamber_emerald,
                            c.text_on_accent,
                            c.chamber_emerald,
                            tx,
                        );
                        spawn_button(
                            center,
                            &format!(
                                "{} · {} (1 AP)",
                                ui_label("preyas_prefix", loc),
                                dossier.preyas_label.get(loc)
                            ),
                            UiAction::ResolveDossier { choose_sreyas: false },
                            c.tint_crimson,
                            c.rajya_crimson,
                            c.rajya_crimson,
                            tx,
                        );
                    }

                    spawn_button(
                        center,
                        &format!("{} · {}", ui_label("open_codex", loc), dossier.civic_concept_slug),
                        UiAction::SelectCivicConcept(dossier.civic_concept_slug.clone()),
                        c.tint_judiciary,
                        c.judiciary_slate,
                        c.judiciary_slate,
                        tx,
                    );
                }

                center
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: Val::Px(6.0),
                        row_gap: Val::Px(6.0),
                        margin: UiRect::top(Val::Px(4.0)),
                        ..default()
                    })
                    .with_children(|ops| {
                        spawn_button(
                            ops,
                            ui_label("publish_raw_stats", loc),
                            UiAction::PublishRawStats,
                            c.bg_surface_elevated,
                            c.chamber_emerald,
                            c.border_strong,
                            tx,
                        );
                        spawn_button(
                            ops,
                            ui_label("listening_yatra", loc),
                            UiAction::LaunchYatra,
                            c.bg_surface_elevated,
                            c.seal_bronze,
                            c.border_strong,
                            tx,
                        );
                        spawn_button(
                            ops,
                            ui_label("cut_fuel_excise", loc),
                            UiAction::AdjustFuelExcise(-2.0),
                            c.bg_surface_elevated,
                            c.text_primary,
                            c.border_strong,
                            tx,
                        );
                        spawn_button(
                            ops,
                            ui_label("raise_fuel_excise", loc),
                            UiAction::AdjustFuelExcise(2.0),
                            c.bg_surface_elevated,
                            c.rajya_crimson,
                            c.border_strong,
                            tx,
                        );
                    });
            });

            // Right Column: Macro-Fiscal & Governance Telemetry Rail
            cols.spawn((
                Node {
                    width: Val::Percent(28.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(12.0)),
                    row_gap: Val::Px(5.0),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(c.bg_surface_solid),
                BorderColor::all(c.border_hairline),
            ))
            .with_children(|right| {
                spawn_text(right, ui_label("macro_fiscal_rail", loc), 13.0, c.seal_bronze, tx);
                let total_js: u16 = camp.factions.iter().map(|f| f.def.jan_sabha_seats).sum();
                let kpis = [
                    (ui_label("kpi_gdp_growth", loc), format!("{:.1}%", camp.fiscal.gdp_growth_pct)),
                    (
                        ui_label("kpi_debt_gdp", loc),
                        format!("{:.1}%", camp.fiscal.union_debt_to_gdp_pct()),
                    ),
                    (
                        ui_label("kpi_cess_share", loc),
                        format!("{:.1}%", camp.fiscal.cess_share_of_gross_tax * 100.0),
                    ),
                    (
                        ui_label("kpi_retail_petrol", loc),
                        format!(
                            "Rs {:.1}/L ({:.1}%)",
                            camp.fiscal.retail_petrol_rs_per_litre(),
                            camp.fiscal.cpi_inflation_pct
                        ),
                    ),
                    (
                        ui_label("kpi_interest_rev", loc),
                        format!("{:.1}%", camp.fiscal.interest_to_revenue_pct),
                    ),
                    (
                        ui_label("kpi_inst_trust", loc),
                        format!("{:.0} / 100", camp.institutional_trust),
                    ),
                    (
                        ui_label("kpi_fed_friction", loc),
                        format!("{:.0} / 100", camp.federal_friction),
                    ),
                    (
                        ui_label("kpi_data_cred", loc),
                        format!("{:.0} / 100", camp.data_credibility),
                    ),
                    (
                        ui_label("kpi_coalition_seats", loc),
                        format!("{} / {} ({})", camp.coalition_seats(), total_js, camp.jan_sabha_majority),
                    ),
                    (
                        ui_label("kpi_court_risk", loc),
                        format!("{:.0} / 100", camp.court_challenge_risk),
                    ),
                    (
                        ui_label("kpi_receipts", loc),
                        format!("{}", camp.verified_receipts.len()),
                    ),
                ];
                for (k, v) in kpis {
                    spawn_kv_row(right, k, &v, c, tx);
                }
            });
        });
}

fn spawn_screen_g04_federal_map(
    parent: &mut ChildSpawnerCommands,
    session: &GameSession,
    c: &ThemeColors,
    tx: &TextStyleCtx<'_>,
) {
    let camp = &session.campaign;
    let loc = camp.locale;
    let selected = camp
        .states
        .iter()
        .find(|s| s.def.id == session.selected_state_id)
        .unwrap_or(&camp.states[0]);
    let w = camp.fiscal.fc_weights;

    spawn_card(parent, c, |card| {
        spawn_text(card, ui_label("federal_map_header", loc), 14.0, c.seal_bronze, tx);

        card.spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(10.0)),
                row_gap: Val::Px(6.0),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(c.bg_surface_elevated),
            BorderColor::all(c.border_strong),
        ))
        .with_children(|panel| {
            spawn_text(panel, ui_label("fc_sliders_header", loc), 11.0, c.seal_bronze, tx);
            panel
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(10.0),
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|sliders| {
                    spawn_fc_weight_meter(
                        sliders,
                        "Income Distance",
                        w.income_distance,
                        c.rajya_crimson,
                        None,
                        c,
                        tx,
                    );
                    spawn_fc_weight_meter(
                        sliders,
                        "Population",
                        w.population,
                        c.seal_bronze,
                        None,
                        c,
                        tx,
                    );
                    spawn_fc_weight_meter(sliders, "Area", w.area, c.text_secondary, None, c, tx);
                    spawn_fc_weight_meter(
                        sliders,
                        "Demographic Perf",
                        w.demographic_perf,
                        c.chamber_emerald,
                        Some(FcWeightAxis::DemographicPerf),
                        c,
                        tx,
                    );
                    spawn_fc_weight_meter(
                        sliders,
                        "Forest & Ecology",
                        w.forest_ecology,
                        c.chamber_emerald,
                        Some(FcWeightAxis::ForestEcology),
                        c,
                        tx,
                    );
                    spawn_fc_weight_meter(
                        sliders,
                        "Tax Effort",
                        w.tax_effort,
                        c.judiciary_slate,
                        Some(FcWeightAxis::TaxEffort),
                        c,
                        tx,
                    );
                });
        });

        card.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(8.0),
            row_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|grid| {
            for st in &camp.states {
                let active = st.def.id == selected.def.id;
                let (stress_label, stress_fg, stress_bg) = if st.debt_to_gsdp_pct >= 38.0 {
                    ("DEBT STRAIN", c.rajya_crimson, c.tint_crimson)
                } else if st.debt_to_gsdp_pct >= 28.0 {
                    ("WATCH", c.seal_bronze, c.tint_bronze)
                } else {
                    ("HEALTHY", c.chamber_emerald, c.tint_emerald)
                };
                let share_pct = st.horizontal_devolution_share * 100.0;
                grid.spawn((
                    UiButton,
                    ActionButton(UiAction::SelectState(st.def.id.clone())),
                    Node {
                        width: Val::Px(265.0),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(9.0)),
                        row_gap: Val::Px(4.0),
                        border: UiRect::all(Val::Px(if active { 2.0 } else { 1.0 })),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(if active {
                        c.tint_emerald
                    } else {
                        c.bg_surface_elevated
                    }),
                    BorderColor::all(if active {
                        c.chamber_emerald
                    } else {
                        c.border_strong
                    }),
                ))
                .with_children(|sc| {
                    sc.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|hdr| {
                        spawn_text(
                            hdr,
                            &format!("{} · {}", st.def.id, st.def.name),
                            13.0,
                            if active { c.chamber_emerald } else { c.text_primary },
                            tx,
                        );
                        spawn_pill(hdr, stress_label, stress_fg, stress_bg, tx);
                    });

                    spawn_text(
                        sc,
                        &format!(
                            "JS {} · HDI {:.2} · Debt {:.1}% · {}",
                            st.def.jan_sabha_seats,
                            st.hdi,
                            st.debt_to_gsdp_pct,
                            if st.def.is_union_territory {
                                "UT Grant Pool".to_string()
                            } else {
                                format!("FC Share {:.2}%", share_pct)
                            }
                        ),
                        11.0,
                        c.text_secondary,
                        tx,
                    );

                    let fill_w = ((share_pct / 35.0) * 100.0).clamp(2.0, 100.0) as f32;
                    spawn_progress_bar(sc, fill_w, c.chamber_emerald, c.bg_canvas);
                });
            }
        });

        card.spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(10.0)),
                column_gap: Val::Px(10.0),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(c.bg_surface_elevated),
            BorderColor::all(c.border_hairline),
        ))
        .with_children(|detail| {
            detail
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(3.0),
                    ..default()
                })
                .with_children(|info| {
                    spawn_text(
                        info,
                        &format!(
                            "{} ({}) — {} · Ruling: {} · JS {} / RP {} · Cohesion {:.0}/100 · Youth Unemp {:.1}%",
                            selected.def.name,
                            selected.def.id,
                            selected.def.region_label,
                            selected.def.governing_faction_id,
                            selected.def.jan_sabha_seats,
                            selected.def.rajya_parishad_seats,
                            selected.social_cohesion,
                            selected.youth_unemployment_pct,
                        ),
                        12.0,
                        c.text_primary,
                        tx,
                    );
                    spawn_text(info, &selected.def.signature_tension, 12.0, c.seal_bronze, tx);
                });

            spawn_button(
                detail,
                &format!("Release Rs 2,400 Cr Grant to {} · 1 AP", selected.def.name),
                UiAction::ReleaseGrant(selected.def.id.clone()),
                c.tint_judiciary,
                c.judiciary_slate,
                c.judiciary_slate,
                tx,
            );
        });
    });
}

fn spawn_fc_weight_meter(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    weight: f64,
    bar_color: Color,
    axis: Option<FcWeightAxis>,
    c: &ThemeColors,
    tx: &TextStyleCtx<'_>,
) {
    parent
        .spawn((
            Node {
                width: Val::Px(205.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(7.0)),
                row_gap: Val::Px(4.0),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..default()
            },
            BackgroundColor(c.bg_surface_solid),
            BorderColor::all(c.border_strong),
        ))
        .with_children(|m| {
            spawn_kv_row(m, label, &format!("{:.1}%", weight * 100.0), c, tx);
            spawn_progress_bar(
                m,
                ((weight * 100.0 / 55.0) * 100.0).clamp(2.0, 100.0) as f32,
                bar_color,
                c.bg_canvas,
            );
            if let Some(ax) = axis {
                m.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|row| {
                    spawn_button(
                        row,
                        "-2.5%",
                        UiAction::AdjustFcAxis { axis: ax, delta: -0.025 },
                        c.bg_surface_elevated,
                        c.rajya_crimson,
                        c.border_strong,
                        tx,
                    );
                    spawn_button(
                        row,
                        "+2.5%",
                        UiAction::AdjustFcAxis { axis: ax, delta: 0.025 },
                        c.tint_emerald,
                        c.chamber_emerald,
                        c.chamber_emerald,
                        tx,
                    );
                });
            }
        });
}

fn spawn_screen_g05_parliament(
    parent: &mut ChildSpawnerCommands,
    session: &GameSession,
    c: &ThemeColors,
    tx: &TextStyleCtx<'_>,
) {
    let camp = &session.campaign;
    let loc = camp.locale;
    let bill = camp.active_bill();
    let total_js: u16 = camp.factions.iter().map(|f| f.def.jan_sabha_seats).sum::<u16>().max(1);
    let total_rp: u16 = camp
        .factions
        .iter()
        .map(|f| f.def.rajya_parishad_seats)
        .sum::<u16>()
        .max(1);
    let preview = camp.preview_bill_vote(&bill, session.selected_bill_route);

    spawn_card(parent, c, |card| {
        spawn_text(card, ui_label("parliament_header", loc), 14.0, c.seal_bronze, tx);

        card.spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(10.0)),
                row_gap: Val::Px(6.0),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(c.bg_surface_elevated),
            BorderColor::all(c.border_hairline),
        ))
        .with_children(|hemi| {
            spawn_text(
                hemi,
                &format!(
                    "JAN SABHA HEMICYCLE ({} SEATS · COALITION {} · MAJORITY THRESHOLD {})",
                    total_js,
                    camp.coalition_seats(),
                    camp.jan_sabha_majority
                ),
                12.0,
                c.text_primary,
                tx,
            );
            hemi.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(22.0),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(2.0),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(c.bg_canvas),
            ))
            .with_children(|bar| {
                for (idx, f) in camp.factions.iter().enumerate() {
                    let pct = (f.def.jan_sabha_seats as f32 / total_js as f32) * 100.0;
                    let seg_color = faction_seat_color(f.in_coalition, idx, c);
                    bar.spawn((
                        Node {
                            width: Val::Percent(pct),
                            height: Val::Percent(100.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(seg_color),
                    ))
                    .with_children(|seg| {
                        if pct >= 6.0 {
                            spawn_text(
                                seg,
                                &format!("{} {}", f.def.short_name, f.def.jan_sabha_seats),
                                10.0,
                                c.text_on_accent,
                                tx,
                            );
                        }
                    });
                }
            });

            spawn_text(
                hemi,
                &format!(
                    "RAJYA PARISHAD COUNCIL OF STATES ({} SEATS · MAJORITY THRESHOLD {})",
                    total_rp, camp.rajya_parishad_majority
                ),
                11.0,
                c.text_secondary,
                tx,
            );
            hemi.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(14.0),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(2.0),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(c.bg_canvas),
            ))
            .with_children(|bar| {
                for (idx, f) in camp.factions.iter().enumerate() {
                    let pct = (f.def.rajya_parishad_seats as f32 / total_rp as f32) * 100.0;
                    bar.spawn((
                        Node {
                            width: Val::Percent(pct),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(faction_seat_color(f.in_coalition, idx, c)),
                    ));
                }
            });
        });

        card.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(8.0),
            row_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|row| {
            for f in &camp.factions {
                let (fg, bg) = if f.in_coalition {
                    (c.chamber_emerald, c.tint_emerald)
                } else {
                    (c.rajya_crimson, c.tint_crimson)
                };
                row.spawn((
                    Node {
                        width: Val::Px(255.0),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(9.0)),
                        row_gap: Val::Px(4.0),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(c.bg_surface_elevated),
                    BorderColor::all(c.border_strong),
                ))
                .with_children(|fc| {
                    let badge = if f.in_coalition {
                        format!("{} · RULING COALITION", f.def.id)
                    } else {
                        format!("{} · OPPOSITION", f.def.id)
                    };
                    spawn_pill(fc, &badge, fg, bg, tx);
                    spawn_text(fc, &f.def.full_name, 13.0, c.text_primary, tx);
                    spawn_text(
                        fc,
                        &format!(
                            "JS {} · RP {} · Loyalty {:.0}% · Whip {:.0}%",
                            f.def.jan_sabha_seats,
                            f.def.rajya_parishad_seats,
                            f.loyalty,
                            f.def.whip_discipline * 100.0
                        ),
                        11.0,
                        c.text_secondary,
                        tx,
                    );
                });
            }
        });

        card.spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(12.0)),
                row_gap: Val::Px(6.0),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(c.bg_surface_elevated),
            BorderColor::all(c.border_hairline),
        ))
        .with_children(|b| {
            spawn_text(
                b,
                &format!("ACTIVE BILL {} · {}", bill.id, bill.title.get(loc)),
                15.0,
                c.text_primary,
                tx,
            );
            spawn_text(b, bill.summary.get(loc), 12.0, c.text_secondary, tx);

            b.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(8.0),
                align_items: AlignItems::Center,
                flex_wrap: FlexWrap::Wrap,
                ..default()
            })
            .with_children(|toggle| {
                let ord_active = session.selected_bill_route == BillRoute::Ordinary;
                spawn_button(
                    toggle,
                    ui_label("route_ordinary", loc),
                    UiAction::SelectBillRoute(BillRoute::Ordinary),
                    if ord_active { c.tint_emerald } else { c.bg_surface_solid },
                    if ord_active { c.chamber_emerald } else { c.text_secondary },
                    if ord_active { c.chamber_emerald } else { c.border_strong },
                    tx,
                );
                if bill.can_attempt_money_bill {
                    let mb_active = session.selected_bill_route == BillRoute::MoneyBillBypass;
                    spawn_button(
                        toggle,
                        ui_label("route_money_bill", loc),
                        UiAction::SelectBillRoute(BillRoute::MoneyBillBypass),
                        if mb_active { c.tint_crimson } else { c.bg_surface_solid },
                        if mb_active { c.rajya_crimson } else { c.text_secondary },
                        if mb_active { c.rajya_crimson } else { c.border_strong },
                        tx,
                    );
                }
                spawn_button(
                    toggle,
                    ui_label("call_division_vote", loc),
                    UiAction::VoteSelectedBillRoute,
                    c.chamber_emerald,
                    c.text_on_accent,
                    c.chamber_emerald,
                    tx,
                );
            });

            let proj_text = format!(
                "WHIP PROJECTION ({:?}): {} · Jan Sabha {} Ayes / {} Noes / {} Abstain (Need {}) · Rajya Parishad {} Ayes (Need {}) · Court Risk {:+.0} · Trust {:+.0}",
                preview.route,
                if preview.passed { "PROJECTED PASS" } else { "PROJECTED DEFEAT" },
                preview.jan_sabha_ayes,
                preview.jan_sabha_noes,
                preview.jan_sabha_abstain,
                camp.jan_sabha_majority,
                preview.rajya_parishad_ayes,
                camp.rajya_parishad_majority,
                preview.court_challenge_risk_delta,
                preview.institutional_trust_delta,
            );
            spawn_pill(
                b,
                &proj_text,
                if preview.passed { c.chamber_emerald } else { c.rajya_crimson },
                if preview.passed { c.tint_emerald } else { c.tint_crimson },
                tx,
            );
        });

        if let Some(ref vote) = camp.last_vote {
            spawn_pill(
                card,
                &format!(
                    "RECORDED DIVISION [{} · {:?}]: {} · Jan Sabha {} Ayes / {} Noes / {} Abstain · Rajya Parishad {} Ayes / {} Noes",
                    vote.bill_id,
                    vote.route,
                    if vote.passed { "PASSED" } else { "DEFEATED" },
                    vote.jan_sabha_ayes,
                    vote.jan_sabha_noes,
                    vote.jan_sabha_abstain,
                    vote.rajya_parishad_ayes,
                    vote.rajya_parishad_noes
                ),
                if vote.passed { c.chamber_emerald } else { c.rajya_crimson },
                if vote.passed { c.tint_emerald } else { c.tint_crimson },
                tx,
            );
        }
    });
}

fn faction_seat_color(in_coalition: bool, idx: usize, c: &ThemeColors) -> Color {
    if in_coalition {
        if idx.is_multiple_of(2) {
            c.chamber_emerald
        } else {
            c.seal_bronze
        }
    } else if idx.is_multiple_of(3) {
        c.trust_ring_a
    } else if idx.is_multiple_of(2) {
        c.rajya_crimson
    } else {
        c.judiciary_slate
    }
}

fn spawn_screen_g06_hearing(
    parent: &mut ChildSpawnerCommands,
    session: &GameSession,
    c: &ThemeColors,
    tx: &TextStyleCtx<'_>,
    brief: Option<&mos_ai::HearingMemoryBrief>,
) {
    let camp = &session.campaign;
    let loc = camp.locale;
    let personas = samyukta_personas();
    let current = personas
        .iter()
        .find(|p| p.id == session.selected_persona_id)
        .unwrap_or(&personas[0]);
    let trust = camp.persona_trust.get(&current.id).copied().unwrap_or(50.0);
    let live_rubric = session.preview_hearing_rubric();

    spawn_card(parent, c, |card| {
        spawn_text(card, ui_label("hearing_header", loc), 14.0, c.seal_bronze, tx);

        card.spawn(Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(6.0),
            row_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|row| {
            for p in personas.iter().take(6) {
                let active = p.id == current.id;
                let t = camp.persona_trust.get(&p.id).copied().unwrap_or(50.0);
                spawn_button(
                    row,
                    &format!("{} ({:.0})", p.name, t),
                    UiAction::SelectPersona(p.id.clone()),
                    if active { c.tint_emerald } else { c.bg_surface_elevated },
                    if active { c.chamber_emerald } else { c.text_primary },
                    if active { c.chamber_emerald } else { c.border_strong },
                    tx,
                );
            }
            spawn_button(
                row,
                ui_label("test_firewall_btn", loc),
                UiAction::RunMemKernelFirewallProbe,
                c.tint_ring_a,
                c.trust_ring_a,
                c.trust_ring_a,
                tx,
            );
        });

        spawn_text(
            card,
            &format!(
                "{} — {} · Live Trust: {:.1}/100 · {}",
                current.name, current.title, trust, current.voice_style
            ),
            12.0,
            c.text_primary,
            tx,
        );

        if let Some(b) = brief {
            card.spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(10.0)),
                    row_gap: Val::Px(5.0),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    ..default()
                },
                BackgroundColor(c.bg_surface_elevated),
                BorderColor::all(c.border_strong),
            ))
            .with_children(|mk| {
                let pct_used =
                    ((b.used_bytes as f32 / b.budget_bytes.max(1) as f32) * 100.0).clamp(1.0, 100.0);
                mk.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|hdr| {
                    spawn_text(
                        hdr,
                        &format!(
                            "MEMKERNEL SHARD `{}` · {} / {} B ({:.1}%) · {}",
                            b.persona_id,
                            b.used_bytes,
                            b.budget_bytes,
                            pct_used,
                            session.ai.memory.backend_label()
                        ),
                        11.0,
                        c.seal_bronze,
                        tx,
                    );
                    hdr.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(4.0),
                        ..default()
                    })
                    .with_children(|filters| {
                        for (label, f_val) in [
                            ("ALL", None),
                            ("[U]", Some(ProvenanceRing::User)),
                            ("[T]", Some(ProvenanceRing::ToolSystem)),
                            ("[A]", Some(ProvenanceRing::AssistantExternal)),
                        ] {
                            let active = session.hearing_ring_filter == f_val;
                            spawn_button(
                                filters,
                                label,
                                UiAction::SetHearingRingFilter(f_val),
                                if active { c.tint_bronze } else { c.bg_surface_solid },
                                if active { c.seal_bronze } else { c.text_secondary },
                                if active { c.seal_bronze } else { c.border_strong },
                                tx,
                            );
                        }
                    });
                });

                spawn_progress_bar(mk, pct_used, c.seal_bronze, c.bg_canvas);

                let visible_items: Vec<_> = b
                    .items
                    .iter()
                    .filter(|i| session.hearing_ring_filter.is_none_or(|ring| i.ring == ring))
                    .take(4)
                    .collect();
                for item in visible_items {
                    let (fg, bg) = c.ring_colors(item.ring);
                    spawn_pill(mk, &format!("{} {}", item.ring.tag(), item.content), fg, bg, tx);
                }
            });
        }

        card.spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(10.0)),
                row_gap: Val::Px(6.0),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(c.bg_surface_elevated),
            BorderColor::all(c.border_hairline),
        ))
        .with_children(|comp| {
            spawn_text(comp, ui_label("composer_header", loc), 11.0, c.seal_bronze, tx);
            spawn_text(
                comp,
                &format!("Draft Statement: “{}”", session.hearing_draft),
                12.0,
                c.text_primary,
                tx,
            );
            spawn_pill(
                comp,
                &format!(
                    "LIVE RUBRIC PREVIEW -> Const {:+.1} | Federal {:+.1} | Fiscal {:+.1} | Accountability {:+.1} | Clarity {:+.1}  =>  Projected Trust {:+.1} · Sreyas {:+}",
                    live_rubric.constitutional_grounding,
                    live_rubric.federal_empathy,
                    live_rubric.fiscal_realism,
                    live_rubric.democratic_accountability,
                    live_rubric.rhetorical_clarity,
                    live_rubric.to_bounded_trust_delta(),
                    live_rubric.to_bounded_sreyas_delta(),
                ),
                c.judiciary_slate,
                c.tint_judiciary,
                tx,
            );

            comp.spawn(Node {
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(6.0),
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|chips| {
                for (chip_label, clause) in HEARING_CLAUSE_CHIPS {
                    spawn_button(
                        chips,
                        chip_label,
                        UiAction::AppendHearingClause(clause),
                        c.bg_surface_solid,
                        c.text_primary,
                        c.border_strong,
                        tx,
                    );
                }
                for (idx, (preset_label, _)) in HEARING_PROPOSAL_PRESETS.iter().enumerate() {
                    spawn_button(
                        chips,
                        &format!("Preset: {preset_label}"),
                        UiAction::SubmitHearingProposal { stance_idx: idx },
                        c.bg_surface_solid,
                        c.seal_bronze,
                        c.border_hairline,
                        tx,
                    );
                }
                spawn_button(
                    chips,
                    ui_label("clear_draft", loc),
                    UiAction::SetHearingDraft(String::new()),
                    c.tint_crimson,
                    c.rajya_crimson,
                    c.rajya_crimson,
                    tx,
                );
                spawn_button(
                    chips,
                    ui_label("deliver_custom_stmt", loc),
                    UiAction::SubmitCustomHearing,
                    c.chamber_emerald,
                    c.text_on_accent,
                    c.chamber_emerald,
                    tx,
                );
            });
        });

        if let Some(ref turn) = session.last_hearing {
            card.spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(9.0)),
                    row_gap: Val::Px(4.0),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    ..default()
                },
                BackgroundColor(c.tint_emerald),
                BorderColor::all(c.chamber_emerald),
            ))
            .with_children(|res| {
                spawn_text(res, &turn.persona_reply, 12.0, c.text_primary, tx);
                spawn_text(
                    res,
                    &format!(
                        "Applied ({}) => Trust {:+.1} · Sreyas {:+}",
                        turn.rubric.backend_used, turn.trust_delta, turn.sreyas_delta
                    ),
                    11.0,
                    c.chamber_emerald,
                    tx,
                );
            });
        }
    });
}

fn spawn_screen_g07_codex(
    parent: &mut ChildSpawnerCommands,
    session: &GameSession,
    c: &ThemeColors,
    tx: &TextStyleCtx<'_>,
) {
    let camp = &session.campaign;
    let loc = camp.locale;
    let card_data = session
        .civic_bridge
        .build_codex_card(&session.selected_concept_slug, loc);

    spawn_card(parent, c, |card| {
        spawn_pill(
            card,
            ui_label("firewall_banner", loc),
            c.judiciary_slate,
            c.tint_judiciary,
            tx,
        );
        spawn_text(card, ui_label("codex_header", loc), 14.0, c.seal_bronze, tx);

        card.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(6.0),
            row_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|chips| {
            for concept in session.civic_bridge.all_concepts() {
                let active = concept.slug == session.selected_concept_slug;
                spawn_button(
                    chips,
                    &concept.slug,
                    UiAction::SelectCivicConcept(concept.slug.clone()),
                    if active { c.tint_judiciary } else { c.bg_surface_elevated },
                    if active { c.judiciary_slate } else { c.text_secondary },
                    if active { c.judiciary_slate } else { c.border_strong },
                    tx,
                );
            }
        });

        if let Some(cd) = card_data {
            card.spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(14.0)),
                    row_gap: Val::Px(6.0),
                    margin: UiRect::top(Val::Px(6.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    ..default()
                },
                BackgroundColor(c.bg_surface_elevated),
                BorderColor::all(c.judiciary_slate),
            ))
            .with_children(|detail| {
                spawn_text(detail, &cd.title, 18.0, c.text_primary, tx);
                spawn_text(
                    detail,
                    &format!(
                        "Constitutional Anchor: {}  |  Game Mechanic: {}",
                        cd.constitutional_anchor, cd.game_system
                    ),
                    12.0,
                    c.seal_bronze,
                    tx,
                );
                spawn_text(detail, &cd.plain_summary, 13.0, c.text_primary, tx);
                spawn_pill(
                    detail,
                    &format!("Read-Only Deep Link: {}", cd.rashtreeya_uri),
                    c.judiciary_slate,
                    c.tint_judiciary,
                    tx,
                );
                spawn_text(
                    detail,
                    &format!("Primary Sources: {}", cd.primary_source_urls.join(" · ")),
                    11.0,
                    c.text_secondary,
                    tx,
                );
                detail
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(8.0),
                        margin: UiRect::top(Val::Px(4.0)),
                        ..default()
                    })
                    .with_children(|btns| {
                        spawn_button(
                            btns,
                            ui_label("launch_rashtreeya", loc),
                            UiAction::EmitRashtreeyaDeepLink {
                                open_externally: true,
                            },
                            c.chamber_emerald,
                            c.text_on_accent,
                            c.chamber_emerald,
                            tx,
                        );
                    });
            });
        }
    });
}

fn spawn_screen_g08_ddf(
    parent: &mut ChildSpawnerCommands,
    session: &GameSession,
    c: &ThemeColors,
    tx: &TextStyleCtx<'_>,
) {
    let party = &session.campaign.party;
    let loc = session.campaign.locale;
    let zone = party.player_zone();
    let (z_fg, z_bg) = c.merit_zone_colors(zone);

    spawn_card(parent, c, |card| {
        spawn_text(card, ui_label("ddf_header", loc), 14.0, c.seal_bronze, tx);

        card.spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(8.0),
            flex_wrap: FlexWrap::Wrap,
            ..default()
        })
        .with_children(|stats| {
            spawn_pill(
                stats,
                &format!("MERIT ZONE: {:?} ({:.1}/100)", zone, party.player_merit_score),
                z_fg,
                z_bg,
                tx,
            );
            spawn_pill(
                stats,
                &format!("VERIFIED CADRE: {:.2}M", party.verified_active_cadre_millions),
                c.chamber_emerald,
                c.tint_emerald,
                tx,
            );
            spawn_pill(
                stats,
                &format!("DONOR INDEPENDENCE: {:.0}%", party.donor_independence_ratio_pct),
                c.seal_bronze,
                c.tint_bronze,
                tx,
            );
            spawn_pill(
                stats,
                &format!("YOUTH PARTICIPATION: {:.0}%", party.youth_participation_pct),
                c.judiciary_slate,
                c.tint_judiciary,
                tx,
            );
            spawn_pill(
                stats,
                &format!("CONSTITUTIONALIZED: {}/6", party.constitutionalized_pillars()),
                c.chamber_emerald,
                c.tint_emerald,
                tx,
            );
        });

        card.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(8.0),
            row_gap: Val::Px(8.0),
            margin: UiRect::top(Val::Px(6.0)),
            ..default()
        })
        .with_children(|grid| {
            for pillar in DdfPillar::ALL {
                let stage = party.level_of(pillar);
                grid.spawn((
                    Node {
                        width: Val::Px(420.0),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(10.0)),
                        row_gap: Val::Px(6.0),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(c.bg_surface_elevated),
                    BorderColor::all(if stage >= 3 {
                        c.chamber_emerald
                    } else {
                        c.border_strong
                    }),
                ))
                .with_children(|p| {
                    spawn_text(p, pillar.title(), 13.0, c.text_primary, tx);
                    spawn_text(
                        p,
                        &format!("Current Maturity: Stage {stage}/3"),
                        12.0,
                        if stage >= 3 { c.chamber_emerald } else { c.seal_bronze },
                        tx,
                    );
                    if stage < 3 {
                        spawn_button(
                            p,
                            ui_label("advance_pillar_btn", loc),
                            UiAction::AdvanceDdf(pillar),
                            c.chamber_emerald,
                            c.text_on_accent,
                            c.chamber_emerald,
                            tx,
                        );
                    } else {
                        spawn_pill(
                            p,
                            "CONSTITUTIONALIZED · STAGE 3/3",
                            c.chamber_emerald,
                            c.tint_emerald,
                            tx,
                        );
                    }
                });
            }
        });
    });
}

fn spawn_wave33_overlay_shell(
    parent: &mut ChildSpawnerCommands,
    max_width_px: f32,
    c: &ThemeColors,
    build: impl FnOnce(&mut ChildSpawnerCommands),
) {
    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            padding: UiRect::all(Val::Px(16.0)),
            ..default()
        })
        .with_children(|center| {
            center
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        max_width: Val::Px(max_width_px),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(22.0)),
                        row_gap: Val::Px(12.0),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(14.0)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(c.bg_surface_solid),
                    BorderColor::all(c.border_hairline),
                ))
                .with_children(build);
        });
}

fn spawn_wave33_first_run_overlay(
    parent: &mut ChildSpawnerCommands,
    session: &GameSession,
    c: &ThemeColors,
    tx: &TextStyleCtx<'_>,
) {
    match session.first_run_step {
        FirstRunStep::WelcomeCharter => {
            spawn_wave33_welcome_step(parent, session, c, tx, true);
        }
        FirstRunStep::SaveBackupChoice => {
            spawn_wave33_backup_choice_overlay(parent, session, c, tx, true);
        }
    }
}

fn spawn_wave33_welcome_step(
    parent: &mut ChildSpawnerCommands,
    session: &GameSession,
    c: &ThemeColors,
    tx: &TextStyleCtx<'_>,
    is_first_run: bool,
) {
    let loc = session.campaign.locale;
    spawn_wave33_overlay_shell(parent, 1040.0, c, |card| {
        card.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(8.0),
            row_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|hdr| {
            spawn_pill(
                hdr,
                if is_first_run {
                    "STEP 1 OF 2 · MINISTERS OF STATE v0.2.0"
                } else {
                    "WELCOME GUIDE · MINISTERS OF STATE v0.2.0"
                },
                c.seal_bronze,
                c.tint_bronze,
                tx,
            );
            hdr.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(6.0),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|toggles| {
                for l in Locale::ALL {
                    let active = loc == l;
                    spawn_button(
                        toggles,
                        l.native_label(),
                        UiAction::SetLocale(l),
                        if active { c.tint_bronze } else { c.bg_surface_elevated },
                        if active { c.seal_bronze } else { c.text_secondary },
                        if active { c.seal_bronze } else { c.border_strong },
                        tx,
                    );
                }
                spawn_button(
                    toggles,
                    session.campaign.theme.badge_label(),
                    UiAction::ToggleTheme,
                    c.bg_surface_elevated,
                    c.text_primary,
                    c.border_strong,
                    tx,
                );
            });
        });

        spawn_text(card, ui_label("welcome_title", loc), 26.0, c.text_primary, tx);
        spawn_text(card, ui_label("tagline", loc), 14.0, c.seal_bronze, tx);

        // 3 Crisp Visual Highlight Cards
        card.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(10.0),
            row_gap: Val::Px(10.0),
            flex_wrap: FlexWrap::Wrap,
            ..default()
        })
        .with_children(|row| {
            let accents = [
                (c.chamber_emerald, c.tint_emerald),
                (c.seal_bronze, c.tint_bronze),
                (c.judiciary_slate, c.tint_judiciary),
            ];
            for (idx, hl) in WELCOME_HIGHLIGHTS.iter().enumerate() {
                let (fg, bg) = accents[idx % accents.len()];
                row.spawn((
                    Node {
                        flex_grow: 1.0,
                        min_width: Val::Px(280.0),
                        flex_basis: Val::Px(290.0),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(12.0)),
                        row_gap: Val::Px(6.0),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(10.0)),
                        ..default()
                    },
                    BackgroundColor(c.bg_surface_elevated),
                    BorderColor::all(c.border_strong),
                ))
                .with_children(|item| {
                    spawn_pill(item, hl.badge, fg, bg, tx);
                    spawn_text(item, hl.title, 14.0, c.text_primary, tx);
                    spawn_text(item, hl.summary, 12.0, c.text_secondary, tx);
                });
            }
        });

        // Collapsed-by-Default Expandable Terms, Offline Privacy & Fictional Simulation Charter
        card.spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(12.0)),
                row_gap: Val::Px(8.0),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(c.bg_surface_elevated),
            BorderColor::all(c.border_hairline),
        ))
        .with_children(|acc| {
            acc.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|hdr| {
                spawn_text(
                    hdr,
                    "Terms, Offline Privacy & Fictional Political Simulation Charter",
                    13.0,
                    c.text_primary,
                    tx,
                );
                spawn_button(
                    hdr,
                    if session.terms_charter_expanded {
                        "Hide Charter [-]"
                    } else {
                        "Read Charter [+]"
                    },
                    UiAction::ToggleTermsCharterExpanded,
                    c.bg_surface_solid,
                    c.seal_bronze,
                    c.border_hairline,
                    tx,
                );
            });

            if session.terms_charter_expanded {
                for sec in TERMS_PRIVACY_CHARTER {
                    spawn_text(acc, sec.heading, 12.0, c.chamber_emerald, tx);
                    spawn_text(acc, sec.body, 11.0, c.text_secondary, tx);
                }
            } else {
                spawn_text(
                    acc,
                    "100% offline-first · Zero telemetry · Fictional Republic of Samyukta · Apache-2.0 · Expand anytime here or in Settings.",
                    11.0,
                    c.text_secondary,
                    tx,
                );
            }
        });

        card.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            column_gap: Val::Px(10.0),
            margin: UiRect::top(Val::Px(4.0)),
            ..default()
        })
        .with_children(|footer| {
            spawn_text(
                footer,
                if is_first_run {
                    "Next: choose where your CNSA 2.0 encrypted saves live (local or your own sync folder)."
                } else {
                    "Re-open this guide, Charter, or Save Backup settings anytime from G09 Settings."
                },
                11.0,
                c.text_secondary,
                tx,
            );
            if is_first_run {
                spawn_button(
                    footer,
                    "Choose Save Backup ->",
                    UiAction::AdvanceFirstRunToBackupChoice,
                    c.chamber_emerald,
                    c.text_on_accent,
                    c.chamber_emerald,
                    tx,
                );
            } else {
                spawn_button(
                    footer,
                    "Return to Settings",
                    UiAction::CloseSettingsModal,
                    c.chamber_emerald,
                    c.text_on_accent,
                    c.chamber_emerald,
                    tx,
                );
            }
        });
    });
}

fn spawn_wave33_backup_choice_overlay(
    parent: &mut ChildSpawnerCommands,
    session: &GameSession,
    c: &ThemeColors,
    tx: &TextStyleCtx<'_>,
    is_first_run: bool,
) {
    let loc = session.campaign.locale;
    let active_dest = &session.preferences.backup_destination;
    let catalog = SaveBackupDestination::catalog(&session.preferences.custom_backup_folder);

    spawn_wave33_overlay_shell(parent, 1080.0, c, |card| {
        card.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(8.0),
            row_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|hdr| {
            spawn_pill(
                hdr,
                if is_first_run {
                    "STEP 2 OF 2 · WHATSAPP-STYLE SAVEGAME BACKUP"
                } else {
                    "SETTINGS · ENCRYPTED SAVEGAME BACKUP CHOICE"
                },
                c.chamber_emerald,
                c.tint_emerald,
                tx,
            );
            spawn_pill(
                hdr,
                &format!("mos-pqc · {PQC_BACKUP_CIPHER_LABEL}"),
                c.judiciary_slate,
                c.tint_judiciary,
                tx,
            );
        });

        spawn_text(card, ui_label("backup_step_title", loc), 22.0, c.text_primary, tx);
        spawn_text(
            card,
            "Campaign saves & preferences are sealed locally with FIPS 203 ML-KEM-1024 + AES-256-GCM (INNVTKE1) and signed with Composite Ed25519 + ML-DSA-87 before leaving the game.",
            12.0,
            c.text_secondary,
            tx,
        );

        // 6 WhatsApp-style Destination Choices (5 active + 1 disabled/badged Innvt One)
        card.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(10.0),
            row_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|grid| {
            for dest in catalog {
                let selectable = dest.is_selectable();
                let is_selected = std::mem::discriminant(&dest) == std::mem::discriminant(active_dest);
                let (bg, border, title_fg, badge_fg, badge_bg) = if !selectable {
                    (
                        c.bg_canvas,
                        c.border_strong,
                        c.text_secondary,
                        c.seal_bronze,
                        c.tint_bronze,
                    )
                } else if is_selected {
                    (
                        c.tint_emerald,
                        c.chamber_emerald,
                        c.chamber_emerald,
                        c.chamber_emerald,
                        c.tint_emerald,
                    )
                } else {
                    (
                        c.bg_surface_elevated,
                        c.border_strong,
                        c.text_primary,
                        c.judiciary_slate,
                        c.tint_judiciary,
                    )
                };

                let title_str = if is_selected && selectable {
                    format!("[SELECTED] {}", dest.display_name())
                } else if !selectable {
                    format!("[DISABLED] {}", dest.display_name())
                } else {
                    dest.display_name().to_string()
                };

                grid.spawn((
                    UiButton,
                    ActionButton(UiAction::SelectBackupDestination(dest.clone())),
                    Node {
                        width: Val::Px(496.0),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(10.0)),
                        row_gap: Val::Px(4.0),
                        border: UiRect::all(Val::Px(if is_selected { 2.0 } else { 1.0 })),
                        border_radius: BorderRadius::all(Val::Px(10.0)),
                        ..default()
                    },
                    BackgroundColor(bg),
                    BorderColor::all(border),
                ))
                .with_children(|row| {
                    row.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|top| {
                        spawn_text(top, &title_str, 13.0, title_fg, tx);
                        spawn_pill(top, dest.badge_label(), badge_fg, badge_bg, tx);
                    });
                    spawn_text(row, dest.description(), 11.0, c.text_secondary, tx);
                });
            }
        });

        // Custom folder quick presets when CustomFolder is selected
        if matches!(active_dest, SaveBackupDestination::CustomFolder { .. }) {
            card.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(6.0),
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|presets| {
                spawn_text(presets, "Custom Folder Target:", 11.0, c.seal_bronze, tx);
                for preset in CUSTOM_BACKUP_FOLDER_PRESETS {
                    let active = session.preferences.custom_backup_folder == preset;
                    spawn_button(
                        presets,
                        preset,
                        UiAction::SetCustomBackupFolder(preset.to_string()),
                        if active { c.tint_bronze } else { c.bg_surface_elevated },
                        if active { c.seal_bronze } else { c.text_primary },
                        if active { c.seal_bronze } else { c.border_strong },
                        tx,
                    );
                }
            });
        }

        if let Some(ref receipt) = session.preferences.last_pqc_backup_receipt {
            spawn_pill(
                card,
                &format!(
                    "VERIFIED RECEIPT · {} · {} B INNVTKE1 · SHA-512 {}... · ML-DSA-87: {}",
                    receipt.destination_label,
                    receipt.sealed_bytes,
                    receipt.payload_sha512_prefix,
                    if receipt.signature_verified && receipt.roundtrip_verified {
                        "PASS"
                    } else {
                        "UNVERIFIED"
                    }
                ),
                c.chamber_emerald,
                c.tint_emerald,
                tx,
            );
        } else {
            spawn_text(card, &session.status_banner, 11.0, c.seal_bronze, tx);
        }

        card.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            margin: UiRect::top(Val::Px(4.0)),
            ..default()
        })
        .with_children(|footer| {
            footer
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|left| {
                    if is_first_run {
                        spawn_button(
                            left,
                            "<- Back to Welcome",
                            UiAction::BackToFirstRunWelcome,
                            c.bg_surface_elevated,
                            c.text_primary,
                            c.border_strong,
                            tx,
                        );
                    }
                    spawn_button(
                        left,
                        "Create & Verify CNSA 2.0 Backup Now",
                        UiAction::RunPqcBackupNow,
                        c.tint_judiciary,
                        c.judiciary_slate,
                        c.judiciary_slate,
                        tx,
                    );
                });

            if is_first_run {
                spawn_button(
                    footer,
                    "Save Backup Choice & Enter Campaign ->",
                    UiAction::CompleteFirstRunOnboarding,
                    c.chamber_emerald,
                    c.text_on_accent,
                    c.chamber_emerald,
                    tx,
                );
            } else {
                spawn_button(
                    footer,
                    "Done · Return to Settings",
                    UiAction::CloseSettingsModal,
                    c.chamber_emerald,
                    c.text_on_accent,
                    c.chamber_emerald,
                    tx,
                );
            }
        });
    });
}

fn spawn_wave33_whats_new_overlay(
    parent: &mut ChildSpawnerCommands,
    session: &GameSession,
    c: &ThemeColors,
    tx: &TextStyleCtx<'_>,
    is_startup_gate: bool,
) {
    let loc = session.campaign.locale;
    spawn_wave33_overlay_shell(parent, 960.0, c, |card| {
        spawn_pill(
            card,
            &format!(
                "{} · VERSION v{CURRENT_APP_VERSION}",
                if is_startup_gate {
                    "UPDATED RELEASE"
                } else {
                    "SETTINGS · RELEASE NOTES"
                }
            ),
            c.chamber_emerald,
            c.tint_emerald,
            tx,
        );
        spawn_text(card, ui_label("whats_new_title", loc), 24.0, c.text_primary, tx);
        spawn_text(
            card,
            "Shown once per version upgrade and available anytime from G09 Settings.",
            12.0,
            c.text_secondary,
            tx,
        );

        card.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(10.0),
            row_gap: Val::Px(10.0),
            ..default()
        })
        .with_children(|grid| {
            for item in WHATS_NEW_V0_2_0 {
                grid.spawn((
                    Node {
                        width: Val::Px(438.0),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(12.0)),
                        row_gap: Val::Px(5.0),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(10.0)),
                        ..default()
                    },
                    BackgroundColor(c.bg_surface_elevated),
                    BorderColor::all(c.border_strong),
                ))
                .with_children(|box_col| {
                    spawn_pill(box_col, item.badge, c.seal_bronze, c.tint_bronze, tx);
                    spawn_text(box_col, item.title, 14.0, c.text_primary, tx);
                    spawn_text(box_col, item.detail, 12.0, c.text_secondary, tx);
                });
            }
        });

        card.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::FlexEnd,
            margin: UiRect::top(Val::Px(4.0)),
            ..default()
        })
        .with_children(|footer| {
            spawn_button(
                footer,
                if is_startup_gate {
                    "Continue to Ministers of State ->"
                } else {
                    "Close Release Notes"
                },
                UiAction::DismissWhatsNew,
                c.chamber_emerald,
                c.text_on_accent,
                c.chamber_emerald,
                tx,
            );
        });
    });
}

fn spawn_wave33_charter_modal(
    parent: &mut ChildSpawnerCommands,
    _session: &GameSession,
    c: &ThemeColors,
    tx: &TextStyleCtx<'_>,
) {
    spawn_wave33_overlay_shell(parent, 920.0, c, |card| {
        spawn_pill(
            card,
            "SETTINGS · TERMS, PRIVACY & FICTIONAL SIMULATION CHARTER",
            c.seal_bronze,
            c.tint_bronze,
            tx,
        );
        spawn_text(
            card,
            "Terms, Offline Privacy & Fictional Political Simulation Charter",
            22.0,
            c.text_primary,
            tx,
        );

        for sec in TERMS_PRIVACY_CHARTER {
            card.spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(11.0)),
                    row_gap: Val::Px(4.0),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    ..default()
                },
                BackgroundColor(c.bg_surface_elevated),
                BorderColor::all(c.border_strong),
            ))
            .with_children(|item| {
                spawn_text(item, sec.heading, 13.0, c.chamber_emerald, tx);
                spawn_text(item, sec.body, 12.0, c.text_secondary, tx);
            });
        }

        card.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::FlexEnd,
            ..default()
        })
        .with_children(|footer| {
            spawn_button(
                footer,
                "Return to Settings",
                UiAction::CloseSettingsModal,
                c.chamber_emerald,
                c.text_on_accent,
                c.chamber_emerald,
                tx,
            );
        });
    });
}

fn spawn_wave33_welcome_guide_modal(
    parent: &mut ChildSpawnerCommands,
    session: &GameSession,
    c: &ThemeColors,
    tx: &TextStyleCtx<'_>,
) {
    spawn_wave33_welcome_step(parent, session, c, tx, false);
}

fn spawn_screen_g09_settings(
    parent: &mut ChildSpawnerCommands,
    session: &GameSession,
    c: &ThemeColors,
    tx: &TextStyleCtx<'_>,
) {
    let camp = &session.campaign;
    let loc = camp.locale;
    let prefs = &session.preferences;

    spawn_card(parent, c, |card| {
        spawn_text(card, ui_label("settings_header", loc), 14.0, c.seal_bronze, tx);

        card.spawn(Node {
            width: Val::Percent(100.0),
            flex_grow: 1.0,
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(12.0),
            ..default()
        })
        .with_children(|cols| {
            // Left Column: Preferences & Wave 33 Re-Entry Controls
            cols.spawn((
                Node {
                    width: Val::Percent(48.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(14.0)),
                    row_gap: Val::Px(10.0),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(c.bg_surface_elevated),
                BorderColor::all(c.border_strong),
            ))
            .with_children(|left| {
                spawn_text(left, "DISPLAY, LANGUAGE & ACCESSIBILITY", 12.0, c.seal_bronze, tx);
                left.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(6.0),
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|row| {
                    for l in Locale::ALL {
                        let active = camp.locale == l;
                        spawn_button(
                            row,
                            l.native_label(),
                            UiAction::SetLocale(l),
                            if active { c.tint_bronze } else { c.bg_surface_solid },
                            if active { c.seal_bronze } else { c.text_primary },
                            if active { c.seal_bronze } else { c.border_strong },
                            tx,
                        );
                    }
                    spawn_button(
                        row,
                        camp.theme.badge_label(),
                        UiAction::ToggleTheme,
                        c.bg_surface_solid,
                        c.text_primary,
                        c.border_strong,
                        tx,
                    );
                    spawn_button(
                        row,
                        ui_label(
                            if session.high_contrast {
                                "contrast_high"
                            } else {
                                "contrast_standard"
                            },
                            loc,
                        ),
                        UiAction::ToggleHighContrast,
                        c.bg_surface_solid,
                        c.seal_bronze,
                        c.border_strong,
                        tx,
                    );
                    spawn_button(
                        row,
                        ui_label(
                            if session.audio_enabled {
                                "audio_on"
                            } else {
                                "audio_muted"
                            },
                            loc,
                        ),
                        UiAction::ToggleAudio,
                        c.bg_surface_solid,
                        c.chamber_emerald,
                        c.border_strong,
                        tx,
                    );
                });

                spawn_text(
                    left,
                    "RELEASE NOTES, CHARTER & ONBOARDING RE-ENTRY",
                    12.0,
                    c.seal_bronze,
                    tx,
                );
                spawn_text(
                    left,
                    &format!(
                        "Version v{CURRENT_APP_VERSION} · Last seen What's New: {} · Charter acknowledged: {}",
                        prefs.last_seen_version.as_deref().unwrap_or("unseen"),
                        if prefs.terms_charter_acknowledged { "Yes" } else { "No" }
                    ),
                    11.0,
                    c.text_secondary,
                    tx,
                );
                spawn_button(
                    left,
                    "Open What's New (v0.2.0) ->",
                    UiAction::ReopenWhatsNew,
                    c.tint_emerald,
                    c.chamber_emerald,
                    c.chamber_emerald,
                    tx,
                );
                spawn_button(
                    left,
                    "Open Terms, Offline Privacy & Simulation Charter ->",
                    UiAction::ReopenTermsCharter,
                    c.bg_surface_solid,
                    c.text_primary,
                    c.border_strong,
                    tx,
                );
                spawn_button(
                    left,
                    "Replay Calm Welcome Overview ->",
                    UiAction::ReopenWelcomeGuide,
                    c.bg_surface_solid,
                    c.text_secondary,
                    c.border_strong,
                    tx,
                );
            });

            // Right Column: WhatsApp-Style Save Backup Destination & CNSA 2.0 mos-pqc Custody
            cols.spawn((
                Node {
                    width: Val::Percent(52.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(14.0)),
                    row_gap: Val::Px(10.0),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    ..default()
                },
                BackgroundColor(c.bg_surface_elevated),
                BorderColor::all(c.border_hairline),
            ))
            .with_children(|right| {
                spawn_text(
                    right,
                    "ENCRYPTED SAVEGAME BACKUP CUSTODY (mos-pqc)",
                    12.0,
                    c.seal_bronze,
                    tx,
                );
                spawn_pill(
                    right,
                    &format!("ACTIVE DESTINATION: {}", prefs.backup_destination.display_name()),
                    c.chamber_emerald,
                    c.tint_emerald,
                    tx,
                );
                spawn_kv_row(
                    right,
                    "Folder Target",
                    &prefs.backup_destination.resolved_folder_label(),
                    c,
                    tx,
                );
                spawn_kv_row(right, "Cipher Suite", PQC_BACKUP_CIPHER_LABEL, c, tx);

                if let Some(ref r) = prefs.last_pqc_backup_receipt {
                    spawn_kv_row(
                        right,
                        "Last Verified Backup",
                        &format!(
                            "Q{} · {} B INNVTKE1 · SHA-512 {}...",
                            r.campaign_quarter, r.sealed_bytes, r.payload_sha512_prefix
                        ),
                        c,
                        tx,
                    );
                } else {
                    spawn_kv_row(right, "Last Verified Backup", "None yet (run verification below)", c, tx);
                }

                right
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: Val::Px(8.0),
                        row_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|actions| {
                        spawn_button(
                            actions,
                            "Change Save Backup Destination ->",
                            UiAction::ReopenBackupChoice,
                            c.chamber_emerald,
                            c.text_on_accent,
                            c.chamber_emerald,
                            tx,
                        );
                        spawn_button(
                            actions,
                            "Create & Verify CNSA 2.0 Backup Now",
                            UiAction::RunPqcBackupNow,
                            c.tint_judiciary,
                            c.judiciary_slate,
                            c.judiciary_slate,
                            tx,
                        );
                    });

                spawn_pill(
                    right,
                    "Innvt One Cloud Saves · Coming Soon — Paid Subscription (Framework / SharedServices Gateway Only)",
                    c.seal_bronze,
                    c.tint_bronze,
                    tx,
                );
            });
        });
    });
}

fn spawn_footer_toast(
    parent: &mut ChildSpawnerCommands,
    session: &GameSession,
    c: &ThemeColors,
    tx: &TextStyleCtx<'_>,
) {
    let loc = session.campaign.locale;
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(c.bg_surface_solid),
            BorderColor::all(c.border_strong),
        ))
        .with_children(|row| {
            row.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(2.0),
                ..default()
            })
            .with_children(|col| {
                spawn_text(col, &session.status_banner, 12.0, c.text_primary, tx);
                spawn_text(col, ui_label("settings_hint", loc), 10.0, c.text_secondary, tx);
            });
            spawn_button(
                row,
                ui_label("verify_save", loc),
                UiAction::VerifySaveRoundtrip,
                c.bg_surface_elevated,
                c.seal_bronze,
                c.border_hairline,
                tx,
            );
        });
}

fn spawn_card(
    parent: &mut ChildSpawnerCommands,
    c: &ThemeColors,
    build: impl FnOnce(&mut ChildSpawnerCommands),
) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(14.0)),
                row_gap: Val::Px(8.0),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(c.bg_surface_solid),
            BorderColor::all(c.border_hairline),
        ))
        .with_children(build);
}

fn spawn_progress_bar(parent: &mut ChildSpawnerCommands, pct: f32, fill: Color, track: Color) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(6.0),
                border_radius: BorderRadius::all(Val::Px(999.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(track),
        ))
        .with_children(|t| {
            t.spawn((
                Node {
                    width: Val::Percent(pct.clamp(0.0, 100.0)),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(fill),
            ));
        });
}

fn spawn_kv_row(
    parent: &mut ChildSpawnerCommands,
    k: &str,
    v: &str,
    c: &ThemeColors,
    tx: &TextStyleCtx<'_>,
) {
    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::vertical(Val::Px(2.0)),
            ..default()
        })
        .with_children(|row| {
            spawn_text(row, k, 12.0, c.text_secondary, tx);
            spawn_text(row, v, 12.0, c.text_primary, tx);
        });
}

fn spawn_pill(
    parent: &mut ChildSpawnerCommands,
    text: &str,
    fg: Color,
    bg: Color,
    tx: &TextStyleCtx<'_>,
) {
    parent
        .spawn((
            Node {
                padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                border_radius: BorderRadius::all(Val::Px(999.0)),
                ..default()
            },
            BackgroundColor(bg),
        ))
        .with_children(|p| {
            spawn_text(p, text, 11.0, fg, tx);
        });
}

fn spawn_button(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    action: UiAction,
    bg: Color,
    fg: Color,
    border: Color,
    tx: &TextStyleCtx<'_>,
) {
    parent
        .spawn((
            UiButton,
            ActionButton(action),
            Node {
                padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(border),
        ))
        .with_children(|b| {
            spawn_text(b, label, 12.0, fg, tx);
        });
}

fn spawn_text(
    parent: &mut ChildSpawnerCommands,
    content: &str,
    size_px: f32,
    color: Color,
    tx: &TextStyleCtx<'_>,
) {
    parent.spawn((
        Text::new(content),
        TextFont {
            font: tx.fonts.font_source.clone(),
            font_size: FontSize::Px(size_px),
            ..default()
        },
        tx.line_height,
        TextColor(color),
    ));
}
