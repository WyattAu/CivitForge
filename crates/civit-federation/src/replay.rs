//! Inbox replay protection (YP-NETWORK-FEDERATION-001 Round 2, Iteration 16;
//! REQ-FED-016).
//!
//! Signatures are time-limited (RFC 9421 created/expires), so a captured
//! delivery stays signature-valid inside the window. The inbox therefore
//! requires, in addition to signature verification: a delivery timestamp
//! inside the replay window and an (actor, activity-id) pair absent from a
//! window-evicted seen-set. Proofs: `CivitforgeProofs/proof_dag_sync.lean`
//! (`inboxAccept_rejects_replay`, `inboxAccept_requires_signature`,
//! `inboxEvict_in_window`).

#![forbid(unsafe_code)]

/// Replay window in seconds (±300 s default; deployment-configurable).
pub const REPLAY_WINDOW_SECS: i64 = 300;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayGuard {
    /// (actor, activity_id, received_at_unix) — most recent first.
    seen: Vec<(String, String, i64)>,
    max_entries: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ReplayError {
    #[error("signature timestamp outside the replay window")]
    OutsideWindow,
    #[error("duplicate delivery of activity {activity_id} from {actor}")]
    Replay { actor: String, activity_id: String },
}

impl ReplayGuard {
    pub fn new(max_entries: usize) -> Self {
        Self {
            seen: Vec::new(),
            max_entries: max_entries.max(1),
        }
    }

    fn in_window(&self, now: i64, ts: i64) -> bool {
        ts <= now && now <= ts + REPLAY_WINDOW_SECS
    }

    /// Window-evict, then check the delivery. Returns the guard state after a
    /// successful accept; `Err` carries the reason (window or replay).
    pub fn accept(
        &mut self,
        now: i64,
        actor: &str,
        activity_id: &str,
        ts: i64,
        signature_verified: bool,
    ) -> Result<(), ReplayError> {
        // Window eviction first (bounded state; Theorem: evicted entries are
        // exactly the out-of-window ones).
        self.seen.retain(|(_, _, seen_ts)| {
            let ts = *seen_ts;
            ts <= now && now <= ts + REPLAY_WINDOW_SECS
        });

        if !signature_verified {
            return Err(ReplayError::OutsideWindow);
        }
        if !self.in_window(now, ts) {
            return Err(ReplayError::OutsideWindow);
        }
        if self
            .seen
            .iter()
            .any(|(a, i, _)| a == actor && i == activity_id)
        {
            return Err(ReplayError::Replay {
                actor: actor.to_string(),
                activity_id: activity_id.to_string(),
            });
        }
        self.seen
            .insert(0, (actor.to_string(), activity_id.to_string(), ts));
        self.seen.truncate(self.max_entries);
        Ok(())
    }

    pub fn seen_len(&self) -> usize {
        self.seen.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_delivery_accepted_replay_rejected() {
        let mut g = ReplayGuard::new(1000);
        let now: i64 = 1_700_000_000;
        g.accept(now, "octo@other.example", "act-1", now - 10, true)
            .expect("first");
        let err = g
            .accept(now, "octo@other.example", "act-1", now - 10, true)
            .expect_err("replay must be rejected");
        assert!(matches!(err, ReplayError::Replay { .. }));
    }

    #[test]
    fn same_activity_from_different_actor_is_not_a_replay() {
        let mut g = ReplayGuard::new(1000);
        let now: i64 = 1_700_000_000;
        g.accept(now, "alice@a.example", "act-1", now - 10, true)
            .expect("alice");
        g.accept(now, "bob@b.example", "act-1", now - 10, true)
            .expect("bob");
    }

    #[test]
    fn unverified_signature_rejected() {
        let mut g = ReplayGuard::new(1000);
        let now: i64 = 1_700_000_000;
        let err = g
            .accept(now, "a@a.example", "x", now - 10, false)
            .expect_err("unverified must fail");
        assert_eq!(err, ReplayError::OutsideWindow);
    }

    #[test]
    fn out_of_window_timestamps_rejected() {
        let mut g = ReplayGuard::new(1000);
        let now: i64 = 1_700_000_000;
        assert!(
            g.accept(
                now,
                "a@a.example",
                "old",
                now - REPLAY_WINDOW_SECS - 1,
                true
            )
            .is_err()
        );
        assert!(
            g.accept(now, "a@a.example", "future", now + 5, true)
                .is_err()
        );
        // Boundary: exactly at the window edge is accepted.
        g.accept(now, "a@a.example", "edge", now - REPLAY_WINDOW_SECS, true)
            .expect("edge of window");
    }

    #[test]
    fn window_eviction_releases_expired_ids() {
        let mut g = ReplayGuard::new(1000);
        let t0: i64 = 1_700_000_000;
        g.accept(t0, "a@a.example", "act-1", t0, true)
            .expect("accept");
        // Much later, the old entry is out of the window → evicted → the same
        // ID is acceptable again (window semantics, not permanent dedup).
        let later = t0 + REPLAY_WINDOW_SECS + 60;
        g.accept(later, "a@a.example", "act-1", later - 10, true)
            .expect("re-accepted after window");
    }

    #[test]
    fn seen_set_stays_bounded() {
        let mut g = ReplayGuard::new(8);
        let now: i64 = 1_700_000_000;
        for i in 0..100u32 {
            g.accept(now, "a@a.example", &format!("act-{i}"), now, true)
                .expect("ok");
        }
        assert!(
            g.seen_len() <= 8,
            "seen set exceeded bound: {}",
            g.seen_len()
        );
    }
}
