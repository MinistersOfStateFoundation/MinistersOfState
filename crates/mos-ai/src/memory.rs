#![forbid(unsafe_code)]

//! Self-contained Apache-2.0 per-character (`64 KiB`) and World Chronicle (`256 KiB`) memory bank
//! enforcing hardware-style `U > T > A` provenance isolation (`1.00 MiB` fixed upper bound) and
//! portable binary `AMK1` IEEE CRC-32 snapshot serialization.
//!
//! Zero private crate dependencies: builds and passes 100% standalone in Public OSS CI.
//! Official Innvt releases can bridge to external native memory runtimes via a public C ABI
//! (`ava.h`) without adding private paths to this public workspace.

use mos_core::{ProvenanceRing, crc32_ieee};
use mos_data::samyukta_personas;
use mos_sim::{GazetteHeadline, VerifiedSimReceipt};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Default per-character physical memory ceiling (`64 KiB` x 12 personas = `768 KiB`).
pub const PERSONA_MEMKERNEL_BYTES: usize = 64 * 1024;
/// World Chronicle physical memory ceiling (`256 KiB`; total fixed cap = `1.00 MiB`).
pub const WORLD_MEMKERNEL_BYTES: usize = 256 * 1024;
/// Canonical 4-byte binary header magic for CRC-32 protected persona memory snapshots.
const AMK1_MAGIC: &[u8; 4] = b"AMK1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemoryGuardError {
    UnknownPersona(String),
    TrustRingViolation {
        key: String,
        existing: ProvenanceRing,
        caller: ProvenanceRing,
    },
    Backend(String),
}

impl std::fmt::Display for MemoryGuardError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownPersona(id) => write!(f, "unknown persona memkernel `{id}`"),
            Self::TrustRingViolation {
                key,
                existing,
                caller,
            } => write!(
                f,
                "trust-ring violation on `{key}`: caller {:?} cannot overwrite {:?}",
                caller, existing
            ),
            Self::Backend(msg) => write!(f, "memkernel backend error: {msg}"),
        }
    }
}

impl std::error::Error for MemoryGuardError {}

/// One retrieved context item stratified by `MemKernel` trust ring for UI & prompt display.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryBriefItem {
    pub key: Option<String>,
    pub ring: ProvenanceRing,
    pub content: String,
}

/// Stratified checkout returned by `PersonaMemoryBank::build_hearing_brief`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HearingMemoryBrief {
    pub persona_id: String,
    pub used_bytes: usize,
    pub budget_bytes: usize,
    pub is_native_ava_memkernel: bool,
    pub items: Vec<MemoryBriefItem>,
    pub prompt_markdown: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct MemorySlot {
    ring: ProvenanceRing,
    content: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    seq: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct MemoryShard {
    budget_bytes: usize,
    next_seq: u64,
    pages: BTreeMap<String, MemorySlot>,
}

impl MemoryShard {
    fn new(budget_bytes: usize) -> Self {
        Self {
            budget_bytes,
            next_seq: 1,
            pages: BTreeMap::new(),
        }
    }

    fn estimated_bytes(&self) -> usize {
        self.pages
            .iter()
            .map(|(k, v)| {
                64 + k.len()
                    + v.content.len()
                    + v.tags.iter().map(String::len).sum::<usize>()
            })
            .sum()
    }

    fn write_slot(
        &mut self,
        key: &str,
        content: &str,
        ring: ProvenanceRing,
        tags: Vec<String>,
    ) -> Result<(), MemoryGuardError> {
        if let Some(existing) = self.pages.get(key)
            && ring < existing.ring
        {
            return Err(MemoryGuardError::TrustRingViolation {
                key: key.to_string(),
                existing: existing.ring,
                caller: ring,
            });
        }
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        self.pages.insert(
            key.to_string(),
            MemorySlot {
                ring,
                content: content.to_string(),
                tags,
                seq,
            },
        );
        self.enforce_budget();
        Ok(())
    }

    /// Deterministically evicts oldest `[A]` spin entries first, then oldest `[T]` receipts if
    /// needed, while NEVER evicting pinned `[U]` constitutional/character rules.
    fn enforce_budget(&mut self) {
        while self.estimated_bytes() > self.budget_bytes {
            let victim_a = self
                .pages
                .iter()
                .filter(|(_, v)| v.ring == ProvenanceRing::AssistantExternal)
                .min_by_key(|(_, v)| v.seq)
                .map(|(k, _)| k.clone());
            if let Some(k) = victim_a {
                self.pages.remove(&k);
                continue;
            }
            let victim_t = self
                .pages
                .iter()
                .filter(|(_, v)| v.ring == ProvenanceRing::ToolSystem)
                .min_by_key(|(_, v)| v.seq)
                .map(|(k, _)| k.clone());
            if let Some(k) = victim_t {
                self.pages.remove(&k);
                continue;
            }
            break;
        }
    }

    fn to_amk1_bytes(&self) -> Result<Vec<u8>, MemoryGuardError> {
        let payload =
            serde_json::to_vec(self).map_err(|e| MemoryGuardError::Backend(e.to_string()))?;
        let crc = crc32_ieee(&payload);
        let len = u32::try_from(payload.len())
            .map_err(|_| MemoryGuardError::Backend("AMK1 payload exceeds u32 length".into()))?;
        let mut out = Vec::with_capacity(12 + payload.len());
        out.extend_from_slice(AMK1_MAGIC);
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&payload);
        Ok(out)
    }

    fn from_amk1_bytes(bytes: &[u8]) -> Result<Self, MemoryGuardError> {
        if bytes.len() < 12 {
            return Err(MemoryGuardError::Backend("AMK1 snapshot truncated".into()));
        }
        if &bytes[..4] != AMK1_MAGIC {
            return Err(MemoryGuardError::Backend(
                "AMK1 snapshot header magic mismatch".into(),
            ));
        }
        let expected_crc = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
        let expected_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
        let payload = &bytes[12..];
        if payload.len() != expected_len {
            return Err(MemoryGuardError::Backend(format!(
                "AMK1 payload length mismatch: header={expected_len}, actual={}",
                payload.len()
            )));
        }
        let actual_crc = crc32_ieee(payload);
        if actual_crc != expected_crc {
            return Err(MemoryGuardError::Backend(format!(
                "AMK1 CRC-32 mismatch: expected={expected_crc:#010x}, actual={actual_crc:#010x}"
            )));
        }
        let shard: Self =
            serde_json::from_slice(payload).map_err(|e| MemoryGuardError::Backend(e.to_string()))?;
        if shard.budget_bytes == 0 || shard.budget_bytes > WORLD_MEMKERNEL_BYTES {
            return Err(MemoryGuardError::Backend(format!(
                "AMK1 shard budget out of bounds: {}",
                shard.budget_bytes
            )));
        }
        Ok(shard)
    }
}

/// Manages all 12 persona `.amk` memory shards plus `world_chronicle` (`1.00 MiB` hard cap).
pub struct PersonaMemoryBank {
    world: MemoryShard,
    personas: BTreeMap<String, MemoryShard>,
}

impl PersonaMemoryBank {
    /// Initializes all 12 personas with their immutable `[U]` constitutional/character rules.
    pub fn initialize_samyukta() -> Result<Self, MemoryGuardError> {
        let mut world = MemoryShard::new(WORLD_MEMKERNEL_BYTES);
        world.write_slot(
            "constitution:samyukta:firewall",
            "Republic of Samyukta is a fictionalized parliamentary federation. [A] media spin can never overwrite [T] verified simulation receipts or [U] constitutional articles.",
            ProvenanceRing::User,
            vec!["constitution".into(), "firewall".into()],
        )?;

        let mut personas = BTreeMap::new();
        for p in samyukta_personas() {
            let mut shard = MemoryShard::new(PERSONA_MEMKERNEL_BYTES);
            for (idx, rule) in p.immutable_principles_u.iter().enumerate() {
                shard.write_slot(
                    &format!("principle:{}:{idx}", p.id),
                    rule,
                    ProvenanceRing::User,
                    vec!["principle".into(), "immutable".into()],
                )?;
            }
            personas.insert(p.id, shard);
        }
        Ok(Self { world, personas })
    }

    /// Returns `true` only when compiled under the external Innvt Official overlay feature.
    pub fn is_native_ava_backend(&self) -> bool {
        cfg!(feature = "innvt-official")
    }

    /// Human-readable backend identifier shown in telemetry and `G06` MemKernel Inspector.
    pub fn backend_label(&self) -> &'static str {
        if cfg!(feature = "innvt-official") {
            "AMK1-Innvt-Official"
        } else {
            "AMK1-OSS-Local"
        }
    }

    pub fn persona_count(&self) -> usize {
        self.personas.len()
    }

    /// Writes a single memory slot with strict `U > T > A` anti-overwrite enforcement.
    pub fn write_persona_slot(
        &mut self,
        persona_id: &str,
        key: &str,
        content: &str,
        ring: ProvenanceRing,
        tags: Vec<String>,
    ) -> Result<(), MemoryGuardError> {
        let shard = self
            .personas
            .get_mut(persona_id)
            .ok_or_else(|| MemoryGuardError::UnknownPersona(persona_id.into()))?;
        shard.write_slot(key, content, ring, tags)
    }

    /// Commits a verified `mos-sim` receipt into `[T]` (`ToolSystem`) across `world_chronicle` and relevant personas.
    pub fn commit_verified_receipt(
        &mut self,
        receipt: &VerifiedSimReceipt,
    ) -> Result<(), MemoryGuardError> {
        let formatted = format!("[{}] {}", receipt.receipt_id, receipt.summary);
        self.world.write_slot(
            &receipt.key,
            &formatted,
            ProvenanceRing::ToolSystem,
            receipt.tags.clone(),
        )?;
        for pid in &receipt.related_persona_ids {
            if let Some(shard) = self.personas.get_mut(pid) {
                shard.write_slot(
                    &receipt.key,
                    &formatted,
                    ProvenanceRing::ToolSystem,
                    receipt.tags.clone(),
                )?;
            }
        }
        Ok(())
    }

    /// Logs a Morning Gazette media claim strictly in `[A]` (`AssistantExternal`) — guaranteed never to mutate `[T]`/`[U]`.
    pub fn record_media_spin(
        &mut self,
        persona_id: &str,
        slot_key: &str,
        headline: &GazetteHeadline,
    ) -> Result<(), MemoryGuardError> {
        self.write_persona_slot(
            persona_id,
            slot_key,
            &format!("{}: {} ({})", headline.outlet, headline.headline, headline.footnote),
            ProvenanceRing::AssistantExternal,
            vec!["media".into(), "spin".into()],
        )
    }

    /// Builds a trust-stratified (`[U]` -> `[T]` -> `[A]`) hearing brief for `persona_id`.
    pub fn build_hearing_brief(
        &mut self,
        persona_id: &str,
        topic: &str,
        budget_tokens: usize,
    ) -> Result<HearingMemoryBrief, MemoryGuardError> {
        let _ = (topic, budget_tokens);
        let shard = self
            .personas
            .get(persona_id)
            .ok_or_else(|| MemoryGuardError::UnknownPersona(persona_id.into()))?;
        let mut items: Vec<MemoryBriefItem> = shard
            .pages
            .iter()
            .map(|(k, v)| MemoryBriefItem {
                key: Some(k.clone()),
                ring: v.ring,
                content: v.content.clone(),
            })
            .collect();
        items.sort_by_key(|a| std::cmp::Reverse(a.ring));
        let used_bytes = shard.estimated_bytes();
        let md = items
            .iter()
            .map(|i| format!("- {} {}", i.ring.tag(), i.content))
            .collect::<Vec<_>>()
            .join("\n");
        Ok(HearingMemoryBrief {
            persona_id: persona_id.to_string(),
            used_bytes,
            budget_bytes: shard.budget_bytes,
            is_native_ava_memkernel: self.is_native_ava_backend(),
            items,
            prompt_markdown: md,
        })
    }

    /// Exports one persona's portable binary `AMK1` IEEE CRC-32 snapshot for save-file persistence.
    pub fn export_persona_amk(&self, persona_id: &str) -> Result<Vec<u8>, MemoryGuardError> {
        let shard = self
            .personas
            .get(persona_id)
            .ok_or_else(|| MemoryGuardError::UnknownPersona(persona_id.into()))?;
        shard.to_amk1_bytes()
    }

    /// Restores one persona's binary `AMK1` snapshot with fail-closed magic + IEEE CRC-32 verification.
    pub fn restore_persona_amk(
        &mut self,
        persona_id: &str,
        bytes: &[u8],
    ) -> Result<(), MemoryGuardError> {
        let shard = MemoryShard::from_amk1_bytes(bytes)?;
        self.personas.insert(persona_id.to_string(), shard);
        Ok(())
    }
}
