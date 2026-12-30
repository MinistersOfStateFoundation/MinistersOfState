# Ministers of State (`MinistersOfStateFoundation/MinistersOfState`)

A **100% pure-Rust (`#![forbid(unsafe_code)]`) Bevy `0.20.1` parliamentary federalism and constitutional statecraft game** set in the fictionalized *Republic of Samyukta* (8 archetype States + Indraprastha NCT, 540-seat *Jan Sabha*, 240-seat *Rajya Parishad*, 5 symmetrical non-partisan factions, 12 persistent AI personas, 20-quarter trilingual `EN`/`ML`/`HI` campaign).

- **Distribution:** Publishing natively on **Steam**, **Apple App Store**, **Google Play Store**, and as **Standalone** offline packages (macOS, Linux / Omega OS, Windows).
- **License:** [Apache-2.0](LICENSE) — Public Open-Source forever under `MinistersOfStateFoundation`.
- **Security Standard:** [SECURITY.md](SECURITY.md) (NSA CNSA 2.0 Post-Quantum Cryptography & zero-leak CI guard).

## Workspace Crates

| Crate | Purpose |
| :--- | :--- |
| `crates/mos-core` | Core domain types, W3C WCAG 2.1 AA/AAA semantic palettes, deterministic `SplitMix64` PRNG, IEEE CRC-32, and `Innvt.CivicConcepts.v1` URI types |
| `crates/mos-pqc` | NSA CNSA 2.0 Post-Quantum Cryptography (`ML-KEM-1024`, `ML-DSA-87`, Composite `Ed25519 + ML-DSA-87` with `verify_strict()`, and `.NET 10`-compatible `INNVTKE1` hybrid envelopes for `"mos-mod-v1"` & `"mos-save-v1"`) |
| `crates/mos-data` | Fictional *Republic of Samyukta* data, 20-quarter trilingual (`EN`/`ML`/`HI`) campaign deck, 16 civic concepts, and fail-closed `Innvt.MosScenarioMod.v1` JSON loader |
| `crates/mos-sim` | Deterministic fiscal federalism (16th FC devolution), parliamentary floor votes, 6-pillar party DDF, media audit shocks, and atomic CRC-32 `SaveArchive` |
| `crates/mos-ai` | `U > T > A` trust-ring persona memory bank, bounded 5-axis speech rubric scorer, and strictly one-way read-only `rashtreeya://concept/<slug>` epistemic firewall |
| `crates/mos-sim-cli` | Headless deterministic Monte Carlo balance CI (`--runs`), memory soak runner (`--soak-cycles`), and `Innvt.MosScenarioMod.v1` CLI validator (`--validate-mod`) |
| `crates/mos-app` | Pure-Rust Bevy `0.20.1` ECS application (`wgpu`, `parley`/`harfrust`/`swash` Indic shaping, `bevy_ui_widgets` + AccessKit, procedural `Pitch` audio, keyboard + gamepad nav) |

## Quick Verification

`Repositories/Game/` compiles and passes 100% standalone under `default = ["oss-local"]` with zero private dependencies or external network access:

```bash
# Core workspace deterministic tests & lints (pure Apache-2.0)
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings

# Headless Monte Carlo balance check (1,000 campaigns = 20,000 quarters)
cargo run -p mos-sim-cli --release -- --runs 1000
```

## AI Backend Extension Boundary

By default, `mos-ai` uses the self-contained Apache-2.0 `PersonaMemoryBank` (`U > T > A`, `AMK1` CRC-32 snapshots, `64 KiB`/persona cap) and `DeterministicOssProvider`. Community contributors or external official release overlays can plug in local/BYOK models or a dynamic C-ABI (`ava.h`) runtime via `mos_ai::AiBackendProvider` (`MosAiOrchestrator::with_provider`) without adding proprietary paths to this repository.
