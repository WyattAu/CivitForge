//! Session-consistency-aware read routing (YP-DATA-001, ALG-SESSION-001;
//! REQ-DB-002/003).
//!
//! Each session carries a causal token `max(maxRead, maxWrite)`. Reads are
//! routed only to replicas whose high-water mark covers the token; if none
//! does, the read falls back to the primary rather than serving stale data.
//! Proofs: `CivitforgeProofs/proof_consistency.lean`
//! (`sessionRead_monotonic`, `sessionRead_ryw`, `sessionWrite_wfr`,
//! `routeRead_covers`, `routeRead_finds`).

#![forbid(unsafe_code)]

/// Replica high-water mark: newest committed version visible on the replica.
pub type HighWater = std::collections::HashMap<String, u64>;

/// A session's causal token (YP-DATA-001 Definition 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CausalToken {
    pub max_read: u64,
    pub max_write: u64,
}

impl CausalToken {
    /// The coverage requirement for the next read (YP Definition 2).
    pub fn threshold(&self) -> u64 {
        self.max_read.max(self.max_write)
    }

    /// Serving a valid read bumps `maxRead` monotonically
    /// (`sessionRead_monotonic`).
    pub fn observe_read(&mut self, version: u64) {
        self.max_read = self.max_read.max(version);
    }

    /// A write at a fresh version covering the token (`sessionWrite_token`
    /// precondition: the layer assigns versions ≥ the token).
    pub fn observe_write(&mut self, version: u64) {
        self.max_write = self.max_write.max(version);
        self.max_read = self.max_read.max(version.min(self.max_read));
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteError {
    /// No replica and no primary available — caller must fail the read.
    NoRoute,
}

/// Coverage-checked routing (YP Definition 3): pick the first healthy replica
/// whose high-water covers the token; otherwise fall back to the primary.
/// `routeRead_covers` proves the chosen route never serves below the token
/// (given the primary covers every committed version); `routeRead_finds`
/// proves no needless fallback.
pub fn route_read(
    hw: &HighWater,
    primary: &str,
    healthy: &[String],
    token: &CausalToken,
) -> Result<String, RouteError> {
    let threshold = token.threshold();
    for replica in healthy {
        if hw.get(replica).copied().unwrap_or(0) >= threshold {
            return Ok(replica.clone());
        }
    }
    // Fallback: primary (sticky) — REQ-DB-003: never serve below the token.
    if !primary.is_empty() {
        Ok(primary.to_string())
    } else {
        Err(RouteError::NoRoute)
    }
}

/// Session-scoped consistency state: token + the routing table snapshot.
#[derive(Debug, Clone, Default)]
pub struct ConsistentSession {
    pub token: CausalToken,
}

impl ConsistentSession {
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a write's commit version (from the write path).
    pub fn on_write(&mut self, version: u64) {
        self.token.observe_write(version);
    }

    /// Route a read; on success the caller must later report the version it
    /// actually observed via [`Self::on_read_observed`].
    pub fn route_read(
        &self,
        hw: &HighWater,
        primary: &str,
        healthy: &[String],
    ) -> Result<String, RouteError> {
        route_read(hw, primary, healthy, &self.token)
    }

    /// Record the version observed by a completed read (monotone bump).
    pub fn on_read_observed(&mut self, version: u64) {
        self.token.observe_read(version);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hw_table(entries: &[(&str, u64)]) -> HighWater {
        entries.iter().map(|(r, v)| (r.to_string(), *v)).collect()
    }

    #[test]
    fn read_after_write_is_served_by_covered_replica() {
        let mut session = ConsistentSession::new();
        session.on_write(42);
        // Replica lags at 41: must NOT serve (RYW); primary covers.
        let hw = hw_table(&[("r1", 41)]);
        let route = session
            .route_read(&hw, "primary", &["r1".to_string()])
            .unwrap();
        assert_eq!(route, "primary", "stale replica must not serve below token");
        // Replica catches up: it may serve.
        let hw = hw_table(&[("r1", 42)]);
        let route = session
            .route_read(&hw, "primary", &["r1".to_string()])
            .unwrap();
        assert_eq!(route, "r1");
    }

    #[test]
    fn monotonic_reads_across_replicas() {
        let mut session = ConsistentSession::new();
        session.on_read_observed(10);
        // A replica below the observed version must not serve.
        let hw = hw_table(&[("r1", 9), ("r2", 12)]);
        let route = session
            .route_read(
                &hw,
                "primary",
                vec!["r1".to_string(), "r2".to_string()].as_slice(),
            )
            .unwrap();
        assert_eq!(route, "r2", "monotonic reads: never go backwards");
        session.on_read_observed(12);
        let hw = hw_table(&[("r1", 11), ("r2", 12)]);
        let route = session
            .route_read(&hw, "primary", &["r1".to_string(), "r2".to_string()])
            .unwrap();
        assert_eq!(route, "r2");
    }

    #[test]
    fn no_route_when_nothing_covers_and_no_primary() {
        let mut session = ConsistentSession::new();
        session.on_write(100);
        let hw = hw_table(&[("r1", 1)]);
        let err = session
            .route_read(&hw, "", &["r1".to_string()])
            .unwrap_err();
        assert_eq!(err, RouteError::NoRoute);
    }

    #[test]
    fn token_never_regresses() {
        let mut session = ConsistentSession::new();
        session.on_write(50);
        session.on_read_observed(70);
        session.on_write(60); // older than observed read — token stays ≥ 70
        assert_eq!(session.token.threshold(), 70);
        session.on_write(90);
        assert_eq!(session.token.threshold(), 90);
    }
}
