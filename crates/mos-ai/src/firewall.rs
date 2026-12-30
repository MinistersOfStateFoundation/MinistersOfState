#![forbid(unsafe_code)]

//! Hard One-Way Epistemic Firewall (`Innvt.CivicConcepts.v1`) between **Ministers of State**
//! and **Rashtreeya**, including a strictly read-only cross-platform `rashtreeya://concept/<slug>`
//! deep-link emitter with zero gameplay dependency on Rashtreeya being installed.
//!
//! **Binding Governance Invariant:** Knowledge flows strictly ONE-WAY (`Rashtreeya [T] verified
//! constitutional references → Ministers of State offline Civic Codex`). This module NEVER writes
//! to Rashtreeya's vault, SQLCipher database, or `MemKernel`, and NEVER transmits fictional game
//! state or partisan payloads.

use mos_core::{CIVIC_CONCEPTS_SCHEMA_V1, CivicConceptEntry, Locale};
use mos_data::civic_concepts_v1;
use serde::{Deserialize, Serialize};
use std::process::Command;

/// Read-only rendered Civic Codex card displayed inside the Rashtreeya Drawer (`G07`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfflineCivicCodexCard {
    pub schema: String,
    pub slug: String,
    pub game_system: String,
    pub constitutional_anchor: String,
    pub title: String,
    pub plain_summary: String,
    pub primary_source_urls: Vec<String>,
    pub rashtreeya_uri: String,
    pub one_way_firewall_verified: bool,
}

/// Receipt emitted whenever a read-only `rashtreeya://concept/<slug>` deep-link is prepared or invoked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RashtreeyaDeepLinkReceipt {
    pub slug: String,
    pub locale: Locale,
    pub uri: String,
    pub one_way_firewall_verified: bool,
    pub zero_partisan_payload_verified: bool,
    pub opened_externally: bool,
    pub fallback_note: String,
}

/// Strictly read-only bridge serving `Innvt.CivicConcepts.v1`.
#[derive(Debug, Clone)]
pub struct RashtreeyaCivicBridge {
    concepts: Vec<CivicConceptEntry>,
}

impl Default for RashtreeyaCivicBridge {
    fn default() -> Self {
        Self {
            concepts: civic_concepts_v1(),
        }
    }
}

impl RashtreeyaCivicBridge {
    pub fn all_concepts(&self) -> &[CivicConceptEntry] {
        &self.concepts
    }

    pub fn lookup(&self, slug: &str) -> Option<&CivicConceptEntry> {
        self.concepts.iter().find(|c| c.slug == slug)
    }

    /// Returns a strictly read-only `OfflineCivicCodexCard` for `slug` in `locale`.
    pub fn build_codex_card(&self, slug: &str, locale: Locale) -> Option<OfflineCivicCodexCard> {
        let c = self.lookup(slug)?;
        let uri = c.rashtreeya_uri(locale);
        assert!(
            Self::validate_one_way_uri(&uri).is_ok(),
            "generated URI violated one-way epistemic firewall"
        );
        Some(OfflineCivicCodexCard {
            schema: CIVIC_CONCEPTS_SCHEMA_V1.to_string(),
            slug: c.slug.clone(),
            game_system: c.game_system.clone(),
            constitutional_anchor: c.constitutional_anchor.clone(),
            title: c.titles.get(locale).to_string(),
            plain_summary: c.plain_summary.get(locale).to_string(),
            primary_source_urls: c.primary_source_urls.clone(),
            rashtreeya_uri: uri,
            one_way_firewall_verified: true,
        })
    }

    /// Prepares a validated, zero-partisan read-only deep-link receipt without spawning any OS process.
    pub fn prepare_deep_link(
        &self,
        slug: &str,
        locale: Locale,
    ) -> Result<RashtreeyaDeepLinkReceipt, String> {
        let concept = self.lookup(slug).ok_or_else(|| {
            format!("epistemic firewall rejected unknown civic concept slug `{slug}`")
        })?;
        let uri = concept.rashtreeya_uri(locale);
        Self::validate_one_way_uri(&uri)?;
        Ok(RashtreeyaDeepLinkReceipt {
            slug: concept.slug.clone(),
            locale,
            uri,
            one_way_firewall_verified: true,
            zero_partisan_payload_verified: true,
            opened_externally: false,
            fallback_note: "Read-only Civic Codex available offline even when Rashtreeya is not installed.".into(),
        })
    }

    /// Emits a strictly read-only `rashtreeya://concept/<slug>` deep-link across macOS, Windows,
    /// and Linux/Omega OS when `invoke_os_opener` is `true`, gracefully falling back to the
    /// offline Civic Codex card if Rashtreeya is not installed (zero crash, zero dependency).
    pub fn launch_one_way_deep_link(
        &self,
        slug: &str,
        locale: Locale,
        invoke_os_opener: bool,
    ) -> Result<RashtreeyaDeepLinkReceipt, String> {
        let mut receipt = self.prepare_deep_link(slug, locale)?;
        if !invoke_os_opener {
            return Ok(receipt);
        }

        let launched = open_uri_cross_platform(&receipt.uri);
        receipt.opened_externally = launched;
        receipt.fallback_note = if launched {
            format!(
                "Dispatched read-only deep link `{}` to OS handler (0 write-back, 0 partisan payload).",
                receipt.uri
            )
        } else {
            format!(
                "Rashtreeya handler unavailable on host — displaying verified offline Civic Codex for `{}`.",
                receipt.slug
            )
        };
        Ok(receipt)
    }

    /// Fail-closed firewall validator: ONLY allows canonical read-only
    /// `rashtreeya://concept/<slug>?lang=<en|ml|hi>&ref=ministersofstate&schema=Innvt.CivicConcepts.v1`
    /// URIs. Rejects any mutation/ingest/write/vault/partisan token or shell metacharacter.
    pub fn validate_one_way_uri(uri: &str) -> Result<(), String> {
        if !uri.starts_with("rashtreeya://concept/") {
            return Err(format!(
                "epistemic firewall blocked non-concept URI `{uri}` (only read-only rashtreeya://concept/<slug> allowed)"
            ));
        }
        if uri.chars().any(|c| c.is_control() || c.is_whitespace() || ";|`$<>\"'\\".contains(c)) {
            return Err(format!(
                "epistemic firewall blocked unsafe character in URI `{uri}`"
            ));
        }
        let lower = uri.to_lowercase();
        for forbidden in [
            "write",
            "ingest",
            "mutate",
            "vault",
            "memkernel",
            "import",
            "save",
            "sync",
            "partisan",
            "vote_for",
            "endorse",
            "campaign_state",
            "samyukta",
        ] {
            if lower.contains(forbidden) {
                return Err(format!(
                    "epistemic firewall blocked forbidden token `{forbidden}` in `{uri}`"
                ));
            }
        }
        if !uri.contains("schema=Innvt.CivicConcepts.v1") || !uri.contains("ref=ministersofstate") {
            return Err(format!(
                "epistemic firewall requires canonical Innvt.CivicConcepts.v1 provenance query in `{uri}`"
            ));
        }
        Ok(())
    }
}

fn open_uri_cross_platform(uri: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = uri;
        false
    }
    #[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
    {
        Command::new("/usr/bin/open")
            .arg(uri)
            .spawn()
            .is_ok()
    }
    #[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
    {
        Command::new("cmd")
            .args(["/C", "start", "", uri])
            .spawn()
            .is_ok()
    }
    #[cfg(all(not(target_arch = "wasm32"), not(target_os = "macos"), not(target_os = "windows")))]
    {
        Command::new("xdg-open")
            .arg(uri)
            .spawn()
            .is_ok()
    }
}
