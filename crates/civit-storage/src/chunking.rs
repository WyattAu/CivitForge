//! Content-defined chunking and the layered chunk index.
//!
//! Implements YP-STORAGE-CHUNKING-001 (ALG-CDC-001/001b, Gear hash with
//! normalized chunking) and YP-STORAGE-INDEX-002 (ALG-INDEX-002: write-path
//! no-false-negative summary prefilter, layered fanout index, refcount GC).
//!
//! Proofs: `.specs/02_architecture/proofs/CivitforgeProofs/proof_chunking.lean`
//! and `proof_index.lean`.

#![forbid(unsafe_code)]

use sha2::{Digest, Sha256};
use std::collections::HashMap;

/// Default chunking parameters (YP domain constraints).
pub const DEFAULT_MIN_CHUNK: usize = 4 * 1024 * 1024;
pub const DEFAULT_MAX_CHUNK: usize = 64 * 1024 * 1024;
/// Target (expected) chunk size; mask width is derived from it.
pub const DEFAULT_TARGET_CHUNK: usize = 16 * 1024 * 1024;

/// Number of hash functions for the write-path summary filter (Axiom 1 optimum
/// for 8 bits/element).
const SUMMARY_HASHES: usize = 4;
/// Bits per element for the summary filter: ~2% false positives.
const SUMMARY_BITS_PER_ELEMENT: usize = 8;
/// Index segment merge bound (restic-verified open/merge cost bound).
const MAX_INDEX_SEGMENTS: usize = 64;

/// A chunk produced by the CDC scan: file offset and byte length.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkSpan {
    pub offset: u64,
    pub len: u64,
}

/// Content-defined chunking configuration.
///
/// The Gear table is derived from a per-tenant secret seed (REQ-LFS-012):
/// chunk boundaries must not be predictable by a tenant-unaffiliated party.
#[derive(Debug, Clone)]
pub struct CdcConfig {
    pub min_size: usize,
    pub max_size: usize,
    pub target_size: usize,
    gear_table: [u64; 256],
}

impl CdcConfig {
    /// Derive a per-tenant configuration from a secret seed.
    pub fn from_seed(seed: &[u8]) -> Self {
        let mut gear_table = [0u64; 256];
        let mut counter: u64 = 0;
        for slot in gear_table.iter_mut() {
            let mut h = Sha256::new();
            h.update(b"civitforge:gear-table:v1");
            h.update(seed);
            h.update(counter.to_le_bytes());
            let digest = h.finalize();
            *slot = u64::from_le_bytes(digest[..8].try_into().expect("8 bytes"));
            counter += 1;
        }
        Self {
            min_size: DEFAULT_MIN_CHUNK,
            max_size: DEFAULT_MAX_CHUNK,
            target_size: DEFAULT_TARGET_CHUNK,
            gear_table,
        }
    }

    /// Boundary mask: lower `log2(target)` bits (YP ALG-CDC-001).
    fn mask(&self) -> u64 {
        let bits = (usize::BITS - 1) - (self.target_size - 1).leading_zeros();
        (1u64 << bits) - 1
    }

    /// Normalized chunking (ALG-CDC-001b): secondary boundary at
    /// `min + (max - min) / 2` with a one-bit-shorter soft mask, restoring the
    /// tight chunk-size distribution that sub-minimum skipping skews.
    fn normalized_split(&self) -> usize {
        self.min_size + (self.max_size - self.min_size) / 2
    }

    fn soft_mask(&self) -> u64 {
        let bits = (usize::BITS - 1) - (self.target_size - 1).leading_zeros();
        if bits == 0 {
            0
        } else {
            (1u64 << (bits - 1)) - 1
        }
    }

    fn gear(&self, window: &[u8]) -> u64 {
        let mut hash: u64 = 0;
        for &b in window {
            hash = hash
                .wrapping_shl(1)
                .wrapping_add(self.gear_table[b as usize]);
        }
        hash
    }
}

/// Partition `data` into content-defined chunks (ALG-CDC-001 with ALG-CDC-001b
/// normalization). Guarantees (proved in `proof_chunking.lean`):
/// every chunk is non-empty and at most `max_size`; every non-final chunk is
/// at least `min_size`; chunks concatenate back to the input; output is
/// deterministic for identical input + seed.
pub fn chunk_data(cfg: &CdcConfig, data: &[u8]) -> Vec<ChunkSpan> {
    assert!(
        cfg.min_size >= 1 && cfg.min_size <= cfg.max_size,
        "invalid CdcConfig"
    );
    let mask = cfg.mask();
    let soft_mask = cfg.soft_mask();
    let split = cfg.normalized_split();
    let mut spans = Vec::new();
    let mut offset = 0usize;
    while offset < data.len() {
        let remaining = data.len() - offset;
        if remaining <= cfg.max_size {
            spans.push(ChunkSpan {
                offset: offset as u64,
                len: remaining as u64,
            });
            break;
        }
        let search_end = cfg.max_size.min(remaining);
        let window = 48usize;
        let scan_start = cfg.min_size;
        let mut boundary = search_end; // hard cutoff (final-chunk exemption: may be < min_size only at EOS)
        let mut hash = cfg.gear(&data[offset..offset + window]);
        let mut pos = scan_start;
        while pos + window <= search_end {
            let size_so_far = pos + window;
            let active_mask = if size_so_far < split { soft_mask } else { mask };
            if hash & active_mask == 0 {
                boundary = size_so_far;
                break;
            }
            // Slide window: shift left, drop old byte's table entry, add new.
            hash = hash
                .wrapping_shl(1)
                .wrapping_add(cfg.gear_table[data[offset + pos + window] as usize]);
            pos += 1;
        }
        spans.push(ChunkSpan {
            offset: offset as u64,
            len: boundary as u64,
        });
        offset += boundary;
    }
    spans
}

/// SHA-256 content identifier of a chunk.
pub fn chunk_oid(data: &[u8]) -> String {
    let digest = Sha256::digest(data);
    hex::encode(digest)
}

/// Write-path summary prefilter (YP-STORAGE-INDEX-002 Definition 3).
///
/// Invariant (Theorem 1, proved in `proof_index.lean`): an inserted key is
/// never reported absent — an *absent* answer is authoritative and lets the
/// upload path skip both the exact-index probe and the object-store HEAD.
pub struct SummaryFilter {
    bits: Vec<u64>,
    num_bits: usize,
}

impl SummaryFilter {
    pub fn with_capacity(expected_elements: usize) -> Self {
        let num_bits = (expected_elements.max(1) * SUMMARY_BITS_PER_ELEMENT).max(64);
        Self {
            bits: vec![0u64; num_bits.div_ceil(64)],
            num_bits,
        }
    }

    fn positions(&self, key: &[u8]) -> [usize; SUMMARY_HASHES] {
        let digest = Sha256::digest(key);
        let mut out = [0usize; SUMMARY_HASHES];
        for (i, slot) in out.iter_mut().enumerate() {
            let v = u64::from_le_bytes(digest[i * 8..(i + 1) * 8].try_into().expect("8 bytes"));
            *slot = (v % self.num_bits as u64) as usize;
        }
        out
    }

    fn get(&self, pos: usize) -> bool {
        self.bits[pos / 64] & (1u64 << (pos % 64)) != 0
    }

    fn set(&mut self, pos: usize) {
        self.bits[pos / 64] |= 1u64 << (pos % 64);
    }

    pub fn insert(&mut self, key: &[u8]) {
        for pos in self.positions(key) {
            self.set(pos);
        }
    }

    /// `false` is authoritative (no false negatives); `true` is a *maybe*.
    pub fn maybe_present(&self, key: &[u8]) -> bool {
        self.positions(key).iter().all(|&pos| self.get(pos))
    }
}

/// One immutable index segment: hash → (pack object, offset) entries.
#[derive(Debug, Clone, Default)]
pub struct IndexSegment {
    pub entries: HashMap<String, (String, u64)>,
}

impl IndexSegment {
    pub fn lookup(&self, oid: &str) -> Option<&(String, u64)> {
        self.entries.get(oid)
    }
}

/// Layered chunk index (ALG-INDEX-002): newest-first precedence, exact.
///
/// Invariants (proved in `proof_index.lean`): a hit comes from the first layer
/// containing the key (`layered_first_hit`); absent in every layer ⇒ absent
/// overall (`layered_absent`) — the exact index has no false positives.
#[derive(Default)]
pub struct LayeredChunkIndex {
    layers: Vec<IndexSegment>,
}

impl LayeredChunkIndex {
    pub fn new() -> Self {
        Self {
            layers: vec![IndexSegment::default()],
        }
    }

    pub fn open_layer(&mut self) {
        if self.layers.len() >= MAX_INDEX_SEGMENTS {
            self.merge_layers();
        }
        self.layers.insert(0, IndexSegment::default());
    }

    /// Newest-first merge: earlier layers shadow later ones.
    pub fn merge_layers(&mut self) {
        if self.layers.len() <= 1 {
            return;
        }
        let mut merged = IndexSegment::default();
        for seg in self.layers.iter() {
            for (k, v) in &seg.entries {
                merged.entries.entry(k.clone()).or_insert(v.clone());
            }
        }
        self.layers.clear();
        self.layers.push(merged);
    }

    pub fn insert(&mut self, oid: &str, pack: &str, offset: u64) {
        if let Some(front) = self.layers.first_mut() {
            front
                .entries
                .insert(oid.to_string(), (pack.to_string(), offset));
        }
    }

    /// Exact layered lookup: the first (newest) layer containing `oid` wins.
    pub fn lookup(&self, oid: &str) -> Option<&(String, u64)> {
        self.layers.iter().find_map(|seg| seg.lookup(oid))
    }

    pub fn layer_count(&self) -> usize {
        self.layers.len()
    }
}

/// Refcount GC ledger (YP-STORAGE-INDEX-002 Definition 5).
///
/// Invariants (Theorem 4, proved in `proof_index.lean`): admitting a chunk and
/// retiring manifests preserve the discipline that every live chunk's refcount
/// covers its live multiplicity; a refcount-exhausted chunk is never live, so
/// GC cannot delete a live chunk.
#[derive(Debug, Default, Clone)]
pub struct GcLedger {
    counts: HashMap<String, u64>,
    live: Vec<String>,
}

impl GcLedger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn refcount(&self, oid: &str) -> u64 {
        self.counts.get(oid).copied().unwrap_or(0)
    }

    pub fn is_live(&self, oid: &str) -> bool {
        self.live.iter().any(|k| k == oid)
    }

    /// A chunk may be deleted only when its refcount is exhausted *and* it is
    /// not referenced by any live manifest (`deletable_safety`).
    pub fn deletable(&self, oid: &str) -> bool {
        self.refcount(oid) == 0 && !self.is_live(oid)
    }

    pub fn admit(&mut self, oid: &str) {
        *self.counts.entry(oid.to_string()).or_insert(0) += 1;
        self.live.push(oid.to_string());
    }

    /// Retire one manifest: decrement one ref per key, remove one live
    /// occurrence per key. Crash-conservative: never undercounts.
    pub fn retire_manifest(&mut self, manifest_keys: &[String]) {
        for key in manifest_keys {
            if let Some(c) = self.counts.get_mut(key) {
                *c = c.saturating_sub(1);
            }
            if let Some(pos) = self.live.iter().position(|k| k == key) {
                self.live.remove(pos);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_cfg() -> CdcConfig {
        // Small sizes so tests exercise boundaries quickly.
        let mut cfg = CdcConfig::from_seed(b"test-tenant-seed");
        cfg.min_size = 64;
        cfg.max_size = 1024;
        cfg.target_size = 256;
        cfg
    }

    #[test]
    fn chunks_are_bounded_and_cover_input() {
        let cfg = test_cfg();
        let data: Vec<u8> = (0..100_000u32).map(|i| (i * 7 % 251) as u8).collect();
        let spans = chunk_data(&cfg, &data);
        assert!(!spans.is_empty());
        let mut expected_offset = 0u64;
        for (i, span) in spans.iter().enumerate() {
            assert!(span.len > 0, "chunk {i} empty");
            assert!(span.len as usize <= cfg.max_size, "chunk {i} exceeds max");
            assert_eq!(span.offset, expected_offset, "chunks must tile the input");
            expected_offset += span.len;
            if i < spans.len() - 1 {
                assert!(
                    span.len as usize >= cfg.min_size,
                    "non-final chunk below min"
                );
            }
        }
        assert_eq!(
            expected_offset as usize,
            data.len(),
            "chunks must cover input"
        );
    }

    #[test]
    fn chunking_is_deterministic_per_seed() {
        let cfg = test_cfg();
        let data: Vec<u8> = (0..50_000u32).map(|i| (i % 256) as u8).collect();
        let a = chunk_data(&cfg, &data);
        let b = chunk_data(&cfg, &data);
        assert_eq!(a, b);
    }

    #[test]
    fn prefix_locality_first_chunk_stable() {
        let cfg = test_cfg();
        let mut data: Vec<u8> = (0..80_000u32).map(|i| (i * 13 % 251) as u8).collect();
        let before = chunk_data(&cfg, &data);
        // Modify bytes far beyond the first boundary.
        let first_end = before[0].len as usize;
        let far = first_end + cfg.max_size;
        for b in &mut data[far..far + 16] {
            *b = 0xAB;
        }
        let after = chunk_data(&cfg, &data);
        assert_eq!(
            before[0], after[0],
            "first chunk must not shift under far edit"
        );
    }

    #[test]
    fn summary_filter_has_no_false_negatives() {
        let mut filter = SummaryFilter::with_capacity(10_000);
        let keys: Vec<String> = (0..1_000).map(|i| format!("chunk-{i:08}")).collect();
        for k in &keys {
            filter.insert(k.as_bytes());
        }
        for k in &keys {
            assert!(filter.maybe_present(k.as_bytes()), "false negative for {k}");
        }
        // Absent-answer authority: unknown keys mostly report absent (~2% FP).
        let unknown: Vec<String> = (0..1_000).map(|i| format!("miss-{i:08}")).collect();
        let absent = unknown
            .iter()
            .filter(|k| !filter.maybe_present(k.as_bytes()))
            .count();
        assert!(
            absent > 900,
            "expected >90% authoritative absents, got {absent}/1000"
        );
    }

    #[test]
    fn layered_index_newest_layer_shadows_older() {
        let mut index = LayeredChunkIndex::new();
        index.insert("aaa", "pack-old", 0);
        index.open_layer();
        index.insert("aaa", "pack-new", 4096);
        assert_eq!(index.lookup("aaa"), Some(&("pack-new".to_string(), 4096)));
        assert!(index.lookup("missing").is_none());
        index.merge_layers();
        assert_eq!(index.layer_count(), 1);
        assert_eq!(index.lookup("aaa"), Some(&("pack-new".to_string(), 4096)));
    }

    #[test]
    fn gc_never_flags_live_chunks_deletable() {
        let mut ledger = GcLedger::new();
        ledger.admit("chunk-a");
        ledger.admit("chunk-a");
        ledger.admit("chunk-b");
        assert!(!ledger.deletable("chunk-a"));
        assert!(!ledger.deletable("chunk-b"));
        // Retire one of the two manifests referencing chunk-a.
        ledger.retire_manifest(&["chunk-a".to_string()]);
        assert!(!ledger.deletable("chunk-a"), "still referenced once");
        ledger.retire_manifest(&["chunk-a".to_string()]);
        assert!(ledger.deletable("chunk-a"));
        assert!(
            !ledger.deletable("chunk-b"),
            "live chunk is never deletable"
        );
    }
}
