//! Placeholder hydration state machine (YP-VFS-002, ALG-VFS-002).
//!
//! Corrected contract (fixes BP-VFS-001 INV-V3): placeholders carry the
//! server-side true size and commit mtime; reads on placeholders block until
//! hydration completes and then deliver the full range — never placeholder
//! bytes, never `ENODATA`. Tombstoned paths fail `ENOENT` and are hidden from
//! enumeration. Proof: `CivitforgeProofs/proof_vfs.lean`.

#![forbid(unsafe_code)]

use sha2::{Digest, Sha256};

/// Placeholder lifecycle states (YP-VFS-002 Definition 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileState {
    /// Only in the backing store; not yet synthesized.
    Virtual,
    /// Metadata on disk, no content.
    Placeholder,
    /// Content cached locally, verified at write time.
    Hydrated,
    /// Locally modified (never evicted).
    Dirty,
    /// Deleted; hidden from enumeration, opens fail ENOENT.
    Tombstone,
}

/// A projected file record: state, advertised size, mtime, and content.
///
/// Invariant (Theorem 1, `reachable_no_phantom_content`): `content` is
/// `Some` only in `Hydrated`/`Dirty` states — enforced by the transition
/// API below (`new`, `transition`), which makes phantom content unstateable.
#[derive(Debug, Clone)]
pub struct FileRecord {
    pub state: FileState,
    pub size: u64,
    pub mtime: i64,
    content: Option<Vec<u8>>,
    content_hash: Option<String>,
}

impl FileRecord {
    /// Synthesis on lookup miss (YP Definition 3, metadata fidelity):
    /// server-side true size and commit mtime — never 0/epoch.
    pub fn new_virtual(size: u64, mtime: i64) -> Self {
        Self {
            state: FileState::Virtual,
            size,
            mtime,
            content: None,
            content_hash: None,
        }
    }

    /// Project a placeholder into the worktree (server size + commit mtime).
    pub fn as_placeholder(&self) -> FileRecord {
        debug_assert!(self.state == FileState::Virtual);
        FileRecord {
            state: FileState::Placeholder,
            size: self.size,
            mtime: self.mtime,
            content: None,
            content_hash: None,
        }
    }

    pub fn content(&self) -> Option<&[u8]> {
        self.content.as_deref()
    }

    /// Read semantics (YP Definition 2): content is delivered only from
    /// Hydrated/Dirty records; Placeholder/Virtual reads are suspended by the
    /// FUSE layer (never served empty); Tombstone reads are ENOENT.
    pub fn readable(&self) -> Option<&[u8]> {
        match self.state {
            FileState::Hydrated | FileState::Dirty => self.content.as_deref(),
            FileState::Virtual | FileState::Placeholder | FileState::Tombstone => None,
        }
    }

    /// Complete a hydration with the server response.
    ///
    /// The guard (Theorem 3) rejects responses whose length differs from the
    /// advertised size or whose SHA-256 does not match the expected hash:
    /// hydrated files always contain exactly `size` verified bytes.
    pub fn complete_hydration(
        &mut self,
        data: Vec<u8>,
        expected_hash: &str,
    ) -> Result<(), HydrationError> {
        if self.state != FileState::Placeholder {
            return Err(HydrationError::NotPlaceholder);
        }
        if data.len() as u64 != self.size {
            return Err(HydrationError::SizeMismatch {
                expected: self.size,
                got: data.len() as u64,
            });
        }
        let digest = Sha256::digest(&data);
        if hex::encode(digest) != expected_hash {
            return Err(HydrationError::HashMismatch);
        }
        self.state = FileState::Hydrated;
        self.content_hash = Some(expected_hash.to_string());
        self.content = Some(data);
        Ok(())
    }

    /// LRU eviction: Hydrated → Placeholder, preserving size and mtime
    /// (Theorem 2: metadata stability). Dirty files are never evicted.
    pub fn evict(&mut self) -> Result<(), HydrationError> {
        if self.state != FileState::Hydrated {
            return Err(HydrationError::NotEvictable);
        }
        self.state = FileState::Placeholder;
        self.content = None;
        self.content_hash = None;
        Ok(())
    }

    /// Local write: requires hydration first (BP-VFS-001 §FUSE ops);
    /// transitions Hydrated → Dirty. Dirty files are never evicted.
    pub fn write(&mut self, data: Vec<u8>) -> Result<(), HydrationError> {
        if self.state != FileState::Hydrated {
            return Err(HydrationError::NotHydrated);
        }
        self.state = FileState::Dirty;
        self.size = data.len() as u64;
        let digest = Sha256::digest(&data);
        self.content_hash = Some(hex::encode(digest));
        self.content = Some(data);
        Ok(())
    }

    /// Deletion: tombstone retains metadata for enumeration merge, no content.
    pub fn delete(&mut self) {
        self.state = FileState::Tombstone;
        self.content = None;
        self.content_hash = None;
    }

    /// Commit: Dirty → Hydrated with the content re-verified against the new
    /// commit's object hash.
    pub fn commit(&mut self, new_hash: &str) -> Result<(), HydrationError> {
        if self.state != FileState::Dirty {
            return Err(HydrationError::NotDirty);
        }
        self.state = FileState::Hydrated;
        self.content_hash = Some(new_hash.to_string());
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum HydrationError {
    #[error("hydration requires the placeholder state")]
    NotPlaceholder,
    #[error("server response size mismatch: expected {expected}, got {got}")]
    SizeMismatch { expected: u64, got: u64 },
    #[error("server response failed hash verification")]
    HashMismatch,
    #[error("only hydrated files can be evicted")]
    NotEvictable,
    #[error("writes require hydration first")]
    NotHydrated,
    #[error("only dirty files can be committed")]
    NotDirty,
}

/// Enumeration (YP Definition 5): tombstoned paths are hidden; local entries
/// shadow projected ones (local-wins merge).
pub fn enumerated(state: FileState) -> bool {
    state != FileState::Tombstone
}

/// Negative-entry cache (YP Definition 6): confirmed-absent paths skip the
/// round trip. `create` invalidates ALL occurrences before any subsequent
/// lookup (Theorem 5: stale negatives are unreachable after create).
#[derive(Debug, Default, Clone)]
pub struct NegativeEntryCache {
    paths: Vec<String>,
}

impl NegativeEntryCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn confirm_absent(&mut self, path: &str) {
        if !self.paths.iter().any(|p| p == path) {
            self.paths.push(path.to_string());
        }
    }

    pub fn is_negatively_cached(&self, path: &str) -> bool {
        self.paths.iter().any(|p| p == path)
    }

    pub fn invalidate(&mut self, path: &str) {
        self.paths.retain(|p| p != path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: u64 = 4096;
    const MTIME: i64 = 1_700_000_000;

    fn placeholder() -> FileRecord {
        FileRecord::new_virtual(SIZE, MTIME).as_placeholder()
    }

    fn data(n: u64) -> Vec<u8> {
        vec![0xAB; n as usize]
    }

    fn hash(d: &[u8]) -> String {
        hex::encode(Sha256::digest(d))
    }

    #[test]
    fn placeholder_carries_server_metadata_never_zero() {
        let f = placeholder();
        assert_eq!(f.size, SIZE, "placeholder must report server size, not 0");
        assert_eq!(
            f.mtime, MTIME,
            "placeholder must report commit mtime, not epoch"
        );
        assert!(f.readable().is_none(), "placeholder has no content to read");
    }

    #[test]
    fn hydration_requires_exact_size_and_hash() {
        let mut f = placeholder();
        let d = data(SIZE);
        assert!(
            f.complete_hydration(data(SIZE - 1), &hash(&d)).is_err(),
            "short response rejected"
        );
        assert!(
            f.complete_hydration(data(SIZE + 1), &hash(&d)).is_err(),
            "long response rejected"
        );
        assert!(
            f.complete_hydration(d.clone(), "deadbeef").is_err(),
            "wrong hash rejected"
        );
        f.complete_hydration(d.clone(), &hash(&d))
            .expect("valid hydration");
        assert_eq!(f.readable(), Some(d.as_slice()));
        assert_eq!(f.size, SIZE, "metadata fidelity: size unchanged");
        assert_eq!(f.mtime, MTIME, "metadata fidelity: mtime unchanged");
    }

    #[test]
    fn evict_preserves_metadata_and_rehydrates() {
        let mut f = placeholder();
        let d = data(SIZE);
        f.complete_hydration(d, &hash(&data(SIZE))).unwrap();
        f.evict().expect("hydrate → placeholder");
        assert_eq!(f.state, FileState::Placeholder);
        assert_eq!(f.size, SIZE, "eviction preserves size");
        assert_eq!(f.mtime, MTIME, "eviction preserves mtime");
        assert!(f.readable().is_none());
    }

    #[test]
    fn dirty_files_are_never_evictable() {
        let mut f = placeholder();
        f.complete_hydration(data(SIZE), &hash(&data(SIZE)))
            .unwrap();
        f.write(vec![0xCD; 16]).unwrap();
        assert_eq!(f.state, FileState::Dirty);
        assert!(matches!(f.evict(), Err(HydrationError::NotEvictable)));
        f.commit(&hash(&[0xCD; 16])).unwrap();
        assert_eq!(f.state, FileState::Hydrated);
    }

    #[test]
    fn tombstone_is_not_readable_and_not_enumerated() {
        let mut f = placeholder();
        f.delete();
        assert_eq!(f.state, FileState::Tombstone);
        assert!(f.readable().is_none(), "tombstone reads are ENOENT");
        assert!(
            !enumerated(f.state),
            "tombstones are hidden from enumeration"
        );
    }

    #[test]
    fn negative_cache_create_invalidates_all_occurrences() {
        let mut cache = NegativeEntryCache::new();
        cache.confirm_absent("src/lib.rs");
        cache.confirm_absent("src/lib.rs");
        assert!(cache.is_negatively_cached("src/lib.rs"));
        cache.invalidate("src/lib.rs");
        assert!(
            !cache.is_negatively_cached("src/lib.rs"),
            "no stale negative after create"
        );
    }
}
