#![forbid(unsafe_code)]

//! Safe pure-Rust procedural audio & ambient chamber SFX hooks for Bevy `0.20.1`.
//!
//! Uses Bevy's built-in `Pitch` sine synthesizer (`AudioPlayer<Pitch>`) with zero external
//! binary asset requirements and graceful headless/no-audio-device fallback so CI and silent
//! environments never crash.

use crate::state::GameSession;
use bevy::audio::{AudioPlayer, Pitch, PlaybackSettings, Volume};
use bevy::prelude::*;
use std::time::Duration;

/// Constitutional chamber UI & governance audio cues synthesized purely in Rust.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioCue {
    UiClick,
    DossierSreyas,
    DossierPreyas,
    DivisionPassed,
    DivisionDefeated,
    QuarterAdvance,
    FirewallBlocked,
    DeepLinkEmitted,
    AmbientPulse,
}

impl AudioCue {
    /// Returns `(frequency_hz, duration_ms, relative_gain)` for each stately chamber cue.
    pub fn synth_params(self) -> (f32, u64, f32) {
        match self {
            Self::UiClick => (440.0, 35, 0.14),
            Self::DossierSreyas => (528.0, 140, 0.22),
            Self::DossierPreyas => (220.0, 160, 0.22),
            Self::DivisionPassed => (587.33, 180, 0.25),
            Self::DivisionDefeated => (196.0, 210, 0.24),
            Self::QuarterAdvance => (392.0, 150, 0.20),
            Self::FirewallBlocked => (659.25, 110, 0.20),
            Self::DeepLinkEmitted => (493.88, 100, 0.16),
            Self::AmbientPulse => (196.0, 260, 0.06),
        }
    }
}

/// ECS resource managing SFX mute/volume, ambient chamber pulse timer, and headless-safe queue.
#[derive(Resource, Debug)]
pub struct AudioState {
    pub enabled: bool,
    pub ambient_enabled: bool,
    pub master_volume: f32,
    pub total_cues_emitted: u64,
    pub last_cue: Option<AudioCue>,
    ambient_elapsed_secs: f32,
}

impl Default for AudioState {
    fn default() -> Self {
        Self {
            enabled: true,
            ambient_enabled: true,
            master_volume: 0.75,
            total_cues_emitted: 0,
            last_cue: None,
            ambient_elapsed_secs: 0.0,
        }
    }
}

impl AudioState {
    /// Records one cue deterministically; returns `Some((freq, dur, vol))` only if audible.
    pub fn record_cue(&mut self, cue: AudioCue) -> Option<(f32, Duration, f32)> {
        self.total_cues_emitted += 1;
        self.last_cue = Some(cue);
        if !self.enabled || self.master_volume <= 0.001 {
            return None;
        }
        let (hz, ms, gain) = cue.synth_params();
        Some((
            hz,
            Duration::from_millis(ms),
            (gain * self.master_volume).clamp(0.0, 1.0),
        ))
    }
}

/// Drains `GameSession::pending_audio_cues` into Bevy's headless-safe `AudioPlayer<Pitch>`.
/// If running headless or without an audio device, `pitches` / `AudioOutput` safely no-op.
pub fn drain_audio_cues_system(
    mut commands: Commands,
    mut session: ResMut<GameSession>,
    mut audio: ResMut<AudioState>,
    mut pitches: Option<ResMut<Assets<Pitch>>>,
) {
    audio.enabled = session.audio_enabled;
    let drained = std::mem::take(&mut session.pending_audio_cues);
    for cue in drained {
        if let Some((hz, dur, vol)) = audio.record_cue(cue)
            && let Some(ref mut pitch_assets) = pitches
        {
            commands.spawn((
                AudioPlayer(pitch_assets.add(Pitch::new(hz, dur))),
                PlaybackSettings::DESPAWN.with_volume(Volume::Linear(vol)),
            ));
        }
    }
}

/// Emits a subtle ambient parliamentary chamber tone every 18 seconds when unmuted.
pub fn ambient_chamber_pulse_system(
    time: Res<Time>,
    mut session: ResMut<GameSession>,
    mut audio: ResMut<AudioState>,
) {
    if !session.audio_enabled || !audio.ambient_enabled {
        return;
    }
    audio.ambient_elapsed_secs += time.delta_secs();
    if audio.ambient_elapsed_secs >= 18.0 {
        audio.ambient_elapsed_secs = 0.0;
        session.pending_audio_cues.push(AudioCue::AmbientPulse);
    }
}
