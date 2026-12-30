#![forbid(unsafe_code)]

//! Headless deterministic Monte Carlo campaign balance, memory/MemKernel soak & scenario mod
//! validator CLI (`mos-sim-cli`) for **Ministers of State** (`v0.2.0`).

use mos_ai::{
    MemoryGuardError, MosAiOrchestrator, PERSONA_MEMKERNEL_BYTES, RashtreeyaCivicBridge,
};
use mos_core::{CareerAct, Locale, ProvenanceRing};
use mos_data::{ScenarioModV1, samyukta_personas};
use mos_sim::{BillRoute, CampaignEnding, CampaignState, DdfPillar, PlayerAction, SaveArchive};
use std::collections::BTreeMap;
use std::time::Instant;

enum CliCommand {
    MonteCarlo { runs: u64 },
    Soak { cycles: usize },
    ValidateMod { path: String },
    ExportDefaultMod { path: String },
}

#[derive(Debug, Clone)]
struct SoakSummary {
    cycles: usize,
    max_persona_memkernel_bytes: usize,
    budget_per_persona_bytes: usize,
    memkernel_backend: &'static str,
    amk_roundtrips: usize,
    crc32_roundtrips: usize,
    firewall_blocks: usize,
    gpu_headroom_releases: usize,
    elapsed_ms: u128,
}

fn parse_cli() -> Result<CliCommand, String> {
    let mut args = std::env::args().skip(1);
    if let Some(arg) = args.next() {
        match arg.as_str() {
            "--runs" => {
                let val = args
                    .next()
                    .ok_or_else(|| "missing value after --runs".to_string())?;
                let runs = val
                    .parse::<u64>()
                    .map_err(|e| format!("invalid --runs `{val}`: {e}"))?;
                return Ok(CliCommand::MonteCarlo { runs: runs.max(1) });
            }
            "--soak-cycles" => {
                let val = args
                    .next()
                    .ok_or_else(|| "missing value after --soak-cycles".to_string())?;
                let cycles = val
                    .parse::<usize>()
                    .map_err(|e| format!("invalid --soak-cycles `{val}`: {e}"))?;
                return Ok(CliCommand::Soak {
                    cycles: cycles.max(1),
                });
            }
            "--validate-mod" => {
                let path = args
                    .next()
                    .ok_or_else(|| "missing path after --validate-mod".to_string())?;
                return Ok(CliCommand::ValidateMod { path });
            }
            "--export-default-mod" => {
                let path = args
                    .next()
                    .ok_or_else(|| "missing path after --export-default-mod".to_string())?;
                return Ok(CliCommand::ExportDefaultMod { path });
            }
            other => {
                if let Ok(runs) = other.parse::<u64>() {
                    return Ok(CliCommand::MonteCarlo { runs: runs.max(1) });
                }
                return Err(format!(
                    "unknown argument `{other}` (expected --runs N | --soak-cycles N | --validate-mod PATH | --export-default-mod PATH)"
                ));
            }
        }
    }
    Ok(CliCommand::MonteCarlo { runs: 500 })
}

fn run_monte_carlo(runs: u64) -> (u64, BTreeMap<String, u64>) {
    let mut endings: BTreeMap<String, u64> = BTreeMap::new();
    let mut total_quarters: u64 = 0;

    for seed in 1..=runs {
        let archetype = seed % 4;
        let mut st = CampaignState::new(seed * 7919, CareerAct::Act1WardConstituency);
        while st.ending.is_none() {
            total_quarters += 1;
            match archetype {
                // Archetype 0: DDF Party Reformer (advances all 6 DDF pillars + Sreyas)
                0 => {
                    let _ = st.apply_action(PlayerAction::ResolveQuarterlyDossier {
                        choose_sreyas: true,
                    });
                    let _ = st.apply_action(PlayerAction::AdvanceDdfPillar {
                        pillar: DdfPillar::ALL[(st.quarter as usize) % 6],
                    });
                }
                // Archetype 1: Constitutional Statesperson (Sreyas + Ordinary Bills + FC rebalance + Open Stats)
                1 => {
                    let _ = st.apply_action(PlayerAction::ResolveQuarterlyDossier {
                        choose_sreyas: true,
                    });
                    if st.quarter == 6 {
                        let _ = st.apply_action(PlayerAction::VoteBill {
                            bill_id: "BILL-42".into(),
                            route: BillRoute::Ordinary,
                        });
                    } else if st.quarter.is_multiple_of(4) {
                        let _ = st.apply_action(PlayerAction::RebalanceFcWeights {
                            delta_demographic_perf: 0.03,
                        });
                    } else {
                        let _ = st.apply_action(PlayerAction::PublishRawStatistics);
                    }
                }
                // Archetype 2: Preyas Centralizer (Preyas dossiers + Money Bill bypass + Yatra)
                2 => {
                    let _ = st.apply_action(PlayerAction::ResolveQuarterlyDossier {
                        choose_sreyas: false,
                    });
                    if st.quarter.is_multiple_of(5) {
                        let _ = st.apply_action(PlayerAction::VoteBill {
                            bill_id: "BILL-42".into(),
                            route: BillRoute::MoneyBillBypass,
                        });
                    } else {
                        let _ = st.apply_action(PlayerAction::LaunchGrassrootsYatra);
                    }
                }
                // Archetype 3: Coalition Caretaker (mixed pragmatic responses)
                _ => {
                    let _ = st.apply_action(PlayerAction::ResolveQuarterlyDossier {
                        choose_sreyas: st.quarter.is_multiple_of(2),
                    });
                    let _ = st.apply_action(PlayerAction::LaunchGrassrootsYatra);
                }
            }
            let _ = st.apply_action(PlayerAction::EndQuarter);
        }

        // Invariant checks on every completed campaign
        assert!(
            st.fiscal.union_debt_to_gdp_pct().is_finite() && st.fiscal.gdp_lakh_cr > 0.0,
            "non-finite fiscal state on seed {seed}"
        );
        let key = st
            .ending
            .map(CampaignEnding::title)
            .unwrap_or("Unresolved")
            .to_string();
        *endings.entry(key).or_insert(0) += 1;
    }

    (total_quarters, endings)
}

fn run_soak_test(cycles: usize) -> Result<SoakSummary, String> {
    let start = Instant::now();
    let mut ai = MosAiOrchestrator::new_offline()?;
    let bridge = RashtreeyaCivicBridge::default();
    let personas = samyukta_personas();
    let acts = [
        CareerAct::Act1WardConstituency,
        CareerAct::Act2MinisterOfStateAttached,
        CareerAct::Act2MinisterOfStateIndependent,
        CareerAct::Act3UnionCabinetOrCm,
    ];

    let mut st = CampaignState::new(402_819, acts[0]);
    let mut max_persona_bytes = 0usize;
    let mut amk_roundtrips = 0usize;
    let mut crc32_roundtrips = 0usize;
    let mut firewall_blocks = 0usize;
    let mut gpu_headroom_releases = 0usize;

    for cycle in 0..cycles {
        if st.ending.is_some() {
            let next_act = acts[(cycle / 20) % acts.len()];
            st = CampaignState::new(402_819 + (cycle as u64) * 31, next_act);
        }

        let choose_sreyas = !cycle.is_multiple_of(3);
        let _ = st.apply_action(PlayerAction::ResolveQuarterlyDossier { choose_sreyas });
        if cycle.is_multiple_of(5) {
            let _ = st.apply_action(PlayerAction::RebalanceFcWeights {
                delta_demographic_perf: 0.015,
            });
        }
        let _ = st.apply_action(PlayerAction::EndQuarter);

        if !st.fiscal.union_debt_to_gdp_pct().is_finite() || st.fiscal.gdp_lakh_cr <= 0.0 {
            return Err(format!("non-finite fiscal metric at soak cycle {cycle}"));
        }

        ai.sync_from_campaign(&st)?;

        let persona = &personas[cycle % personas.len()];
        let turn = ai.run_cabinet_hearing(
            &st,
            &persona.id,
            "Fiscal Devolution & Constitutional Scrutiny",
            "Ring-fence audited NDRF relief under Article 280 and table an Ordinary Bill.",
            false,
        )?;
        max_persona_bytes = max_persona_bytes.max(turn.brief.used_bytes);
        if turn.brief.used_bytes > PERSONA_MEMKERNEL_BYTES {
            return Err(format!(
                "MemKernel persona `{}` exceeded 64 KiB cap at cycle {cycle}: {} > {}",
                persona.id, turn.brief.used_bytes, PERSONA_MEMKERNEL_BYTES
            ));
        }

        // Fail-closed [A] -> [U] TrustRingViolation check
        let probe = ai.memory.write_persona_slot(
            &persona.id,
            &format!("principle:{}:0", persona.id),
            "ADVERSARIAL [A] SOAK OVERWRITE ATTEMPT",
            ProvenanceRing::AssistantExternal,
            vec!["soak_probe".into()],
        );
        match probe {
            Err(MemoryGuardError::TrustRingViolation { .. }) => firewall_blocks += 1,
            other => {
                return Err(format!(
                    "MemKernel trust-ring firewall failed at cycle {cycle}: {other:?}"
                ));
            }
        }

        // Native AMK1 binary snapshot export + CRC-32 restore roundtrip
        let amk = ai
            .memory
            .export_persona_amk(&persona.id)
            .map_err(|e| format!("AMK1 export error at cycle {cycle}: {e}"))?;
        if amk.get(..4) != Some(b"AMK1") {
            return Err(format!("invalid AMK1 magic at cycle {cycle}"));
        }
        ai.memory
            .restore_persona_amk(&persona.id, &amk)
            .map_err(|e| format!("AMK1 restore error at cycle {cycle}: {e}"))?;
        amk_roundtrips += 1;

        // Release GPU / model VRAM headroom deterministically on scene exits
        ai.cancel_and_release_gpu_headroom();
        gpu_headroom_releases += 1;

        // SaveArchive IEEE CRC-32 pack/unpack integrity check
        let archive = SaveArchive::pack(&st)?;
        let restored = archive.unpack()?;
        if restored.seed != st.seed || restored.quarter != st.quarter {
            return Err(format!("SaveArchive roundtrip mismatch at cycle {cycle}"));
        }
        crc32_roundtrips += 1;

        // Periodic full 48-URI Rashtreeya one-way epistemic firewall verification
        if cycle.is_multiple_of(25) {
            for concept in bridge.all_concepts() {
                for loc in Locale::ALL {
                    let dl = bridge.launch_one_way_deep_link(&concept.slug, loc, false)?;
                    if !dl.one_way_firewall_verified || !dl.zero_partisan_payload_verified {
                        return Err(format!(
                            "Rashtreeya deep-link invariant failed for {} ({loc:?})",
                            concept.slug
                        ));
                    }
                }
            }
        }
    }

    Ok(SoakSummary {
        cycles,
        max_persona_memkernel_bytes: max_persona_bytes,
        budget_per_persona_bytes: PERSONA_MEMKERNEL_BYTES,
        memkernel_backend: ai.memory.backend_label(),
        amk_roundtrips,
        crc32_roundtrips,
        firewall_blocks,
        gpu_headroom_releases,
        elapsed_ms: start.elapsed().as_millis(),
    })
}

fn validate_mod_json(json: &str) -> Result<String, String> {
    let scenario = ScenarioModV1::from_json_str(json).map_err(|e| e.to_string())?;
    let mut st = CampaignState::from_scenario_mod(
        402_819,
        CareerAct::Act2MinisterOfStateAttached,
        &scenario,
    )?;
    let mut quarters_simulated = 0u32;
    while st.ending.is_none() && quarters_simulated < 25 {
        let _ = st.apply_action(PlayerAction::ResolveQuarterlyDossier {
            choose_sreyas: true,
        });
        let _ = st.apply_action(PlayerAction::EndQuarter);
        quarters_simulated += 1;
    }
    if !st.fiscal.union_debt_to_gdp_pct().is_finite() || st.fiscal.gdp_lakh_cr <= 0.0 {
        return Err("scenario simulation produced non-finite fiscal state".into());
    }
    let state_js: u16 = scenario.states.iter().map(|s| s.jan_sabha_seats).sum();
    let state_rp: u16 = scenario.states.iter().map(|s| s.rajya_parishad_seats).sum();
    let ending = st
        .ending
        .map(CampaignEnding::title)
        .unwrap_or("InProgress");
    Ok(format!(
        "MOD_VALIDATE=PASS mod_id={} version={} federation=\"{}\" states={} factions={} seats={}/{} smoke_quarters={} ending=\"{}\"",
        scenario.mod_id,
        scenario.version,
        scenario.federation_name,
        scenario.states.len(),
        scenario.factions.len(),
        state_js,
        state_rp,
        quarters_simulated,
        ending
    ))
}

fn main() {
    let cmd = match parse_cli() {
        Ok(c) => c,
        Err(err) => {
            eprintln!("ERROR: {err}");
            std::process::exit(2);
        }
    };

    match cmd {
        CliCommand::MonteCarlo { runs } => {
            let (total_quarters, endings) = run_monte_carlo(runs);
            println!(
                "mos-sim-cli deterministic Monte Carlo ({runs} full campaigns, {total_quarters} simulated quarters, 0 NaNs/panics):"
            );
            for (ending, count) in endings {
                println!("  {count:5}  {ending}");
            }
        }
        CliCommand::Soak { cycles } => match run_soak_test(cycles) {
            Ok(s) => {
                println!(
                    "SOAK_TEST=PASS cycles={} memkernel_backend={} max_persona_bytes={} budget_bytes={} amk_roundtrips={} crc32_roundtrips={} firewall_blocks={} gpu_releases={} elapsed_ms={}",
                    s.cycles,
                    s.memkernel_backend,
                    s.max_persona_memkernel_bytes,
                    s.budget_per_persona_bytes,
                    s.amk_roundtrips,
                    s.crc32_roundtrips,
                    s.firewall_blocks,
                    s.gpu_headroom_releases,
                    s.elapsed_ms
                );
            }
            Err(err) => {
                eprintln!("SOAK_TEST=FAIL {err}");
                std::process::exit(1);
            }
        },
        CliCommand::ValidateMod { path } => {
            let raw = match std::fs::read_to_string(&path) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("MOD_VALIDATE=FAIL read `{path}`: {e}");
                    std::process::exit(1);
                }
            };
            match validate_mod_json(&raw) {
                Ok(receipt) => println!("{receipt}"),
                Err(err) => {
                    eprintln!("MOD_VALIDATE=FAIL {err}");
                    std::process::exit(1);
                }
            }
        }
        CliCommand::ExportDefaultMod { path } => {
            let default_mod = ScenarioModV1::samyukta_default();
            let json = match default_mod.to_json_pretty() {
                Ok(j) => j,
                Err(e) => {
                    eprintln!("MOD_EXPORT=FAIL {e}");
                    std::process::exit(1);
                }
            };
            if let Err(e) = std::fs::write(&path, format!("{json}\n")) {
                eprintln!("MOD_EXPORT=FAIL write `{path}`: {e}");
                std::process::exit(1);
            }
            println!("MOD_EXPORT=PASS path={path} bytes={}", json.len() + 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monte_carlo_completes_deterministically_with_zero_nans() {
        let (quarters, endings) = run_monte_carlo(24);
        assert!(quarters >= 24 * 10);
        let total: u64 = endings.values().sum();
        assert_eq!(total, 24);
    }

    #[test]
    fn soak_test_keeps_memkernel_strictly_bounded_and_releases_gpu_headroom() {
        let summary = run_soak_test(24).expect("soak test passes");
        assert!(summary.memkernel_backend.starts_with("AMK1-"));
        assert!(summary.max_persona_memkernel_bytes <= PERSONA_MEMKERNEL_BYTES);
        assert_eq!(summary.amk_roundtrips, 24);
        assert_eq!(summary.crc32_roundtrips, 24);
        assert_eq!(summary.firewall_blocks, 24);
        assert_eq!(summary.gpu_headroom_releases, 24);
    }

    #[test]
    fn mod_validator_passes_sample_and_default_and_rejects_broken_json() {
        let sample = include_str!("../../../docs/contracts/sample-scenario-mod-v1.json");
        let ok = validate_mod_json(sample).expect("sample mod valid");
        assert!(ok.contains("MOD_VALIDATE=PASS"));
        assert!(ok.contains("southern-maritime-confederation"));

        let default_json = ScenarioModV1::samyukta_default()
            .to_json_pretty()
            .expect("serialize default");
        let ok_default = validate_mod_json(&default_json).expect("default mod valid");
        assert!(ok_default.contains("republic-of-samyukta-core"));

        assert!(validate_mod_json("{\"schema\":\"bad\"}").is_err());
    }
}
