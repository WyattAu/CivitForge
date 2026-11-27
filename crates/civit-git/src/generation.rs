//! Generation numbers and gated reachability (REQ-VCS-014;
//! YP-VERSION-CONTROL-GIT-001 Round 2, Iteration 15).
//!
//! Mirrors Git's commit-graph invariants: every commit carries a generation
//! (topological height) with `generation(parent) < generation(child)`, giving
//! the O(1) negative ancestor test `gen(A) ≥ gen(B) ⇒ A is not an ancestor of
//! B` (proved in `CivitforgeProofs/proof_git_dag.lean`,
//! `not_ancestor_by_generation`) and the bounded walk completeness obligation
//! (`walk_cutoff_completes`).

#![forbid(unsafe_code)]

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GenError {
    /// parent of child missing from the commit set
    MissingParent(String, String),
    /// commit cycle detected
    Cycle(String),
    /// unknown commit
    UnknownCommit(String),
}

#[derive(Debug, Clone)]
pub struct GenCommit {
    pub hash: String,
    pub parents: Vec<String>,
    pub generation: u64,
}

/// Commit DAG with generation numbers assigned in topological order.
#[derive(Debug, Clone, Default)]
pub struct GenGraph {
    commits: HashMap<String, GenCommit>,
}

impl GenGraph {
    /// Build from (hash, parents) pairs (Kahn's algorithm). Rejects missing
    /// parents and cycles, and enforces `generation(parent) <
    /// generation(child)` by construction (receive-pack check of REQ-VCS-014).
    pub fn build(input: Vec<(String, Vec<String>)>) -> Result<Self, GenError> {
        let set: std::collections::HashSet<String> = input.iter().map(|(h, _)| h.clone()).collect();
        for (h, parents) in &input {
            for parent in parents {
                if !set.contains(parent) {
                    return Err(GenError::MissingParent(parent.clone(), h.clone()));
                }
            }
        }

        let mut graph = GenGraph::default();
        let mut pending: HashMap<String, usize> =
            input.iter().map(|(h, p)| (h.clone(), p.len())).collect();
        let mut children_of: HashMap<String, Vec<String>> = HashMap::new();
        for (h, parents) in &input {
            for parent in parents {
                children_of
                    .entry(parent.clone())
                    .or_default()
                    .push(h.clone());
            }
        }

        let mut queue: std::collections::VecDeque<String> = input
            .iter()
            .filter(|(_, p)| p.is_empty())
            .map(|(h, _)| h.clone())
            .collect();

        let parent_gens = |graph: &GenGraph, parents: &[String]| -> u64 {
            parents
                .iter()
                .filter_map(|p| graph.commits.get(p).map(|c| c.generation + 1))
                .max()
                .unwrap_or(0)
        };

        while let Some(hash) = queue.pop_front() {
            let parents = input
                .iter()
                .find(|(h, _)| *h == hash)
                .map(|(_, p)| p.clone())
                .ok_or_else(|| GenError::UnknownCommit(hash.clone()))?;
            let generation = parent_gens(&graph, &parents);
            graph.commits.insert(
                hash.clone(),
                GenCommit {
                    hash: hash.clone(),
                    parents,
                    generation,
                },
            );
            if let Some(children) = children_of.get(&hash) {
                for child in children {
                    if let Some(count) = pending.get_mut(child) {
                        *count -= 1;
                        if *count == 0 {
                            queue.push_back(child.clone());
                        }
                    }
                }
            }
        }

        if graph.commits.len() < input.len() {
            let stuck = input
                .iter()
                .find(|(h, _)| !graph.commits.contains_key(h))
                .map(|(h, _)| h.clone())
                .unwrap_or_default();
            return Err(GenError::Cycle(stuck));
        }
        Ok(graph)
    }

    pub fn generation(&self, hash: &str) -> Option<u64> {
        self.commits.get(hash).map(|c| c.generation)
    }

    /// O(1) negative ancestor test: `Some(true)` means `anc` is *provably not*
    /// an ancestor of `desc` (generation gate, `not_ancestor_by_generation`);
    /// `Some(false)` means inconclusive — a walk is required; `None` for
    /// unknown commits.
    pub fn can_reject_ancestor(&self, anc: &str, desc: &str) -> Option<bool> {
        let (ga, gd) = (self.generation(anc)?, self.generation(desc)?);
        Some(ga >= gd)
    }

    /// Bounded reachability walk: expands only commits whose generation
    /// strictly exceeds `generation(anc)` (REQ-VCS-014: generation-bounded,
    /// not full-graph). Returns `None` for unknown commits.
    pub fn is_ancestor_bounded(&self, anc: &str, desc: &str) -> Option<bool> {
        let cutoff = self.generation(anc)?;
        if anc == desc {
            return Some(true);
        }
        let mut stack = vec![desc.to_string()];
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        while let Some(current) = stack.pop() {
            if !seen.insert(current.clone()) {
                continue;
            }
            // Generation gate: any commit at or below the cutoff cannot reach
            // `anc` except `anc` itself, which is checked by equality above.
            if self.generation(&current)? <= cutoff {
                continue;
            }
            let commit = self.commits.get(&current)?;
            for parent in &commit.parents {
                if parent == anc {
                    return Some(true);
                }
                stack.push(parent.clone());
            }
        }
        Some(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> GenGraph {
        // a <- b <- c (linear), d <- e with e's parent d and b (merge)
        GenGraph::build(vec![
            ("a".into(), vec![]),
            ("b".into(), vec!["a".into()]),
            ("c".into(), vec!["b".into()]),
            ("d".into(), vec![]),
            ("e".into(), vec!["d".into(), "b".into()]),
        ])
        .expect("valid dag")
    }

    #[test]
    fn parent_generation_strictly_smaller() {
        let g = sample();
        assert_eq!(g.generation("a"), Some(0));
        assert_eq!(g.generation("b"), Some(1));
        assert_eq!(g.generation("c"), Some(2));
        assert_eq!(g.generation("e"), Some(2)); // max(gen d + 1, gen b + 1)
    }

    #[test]
    fn generation_gate_rejects_ancestors() {
        let g = sample();
        // gen(a)=0 >= gen(b)=1? no — inconclusive → Some(false)
        assert_eq!(g.can_reject_ancestor("a", "b"), Some(false));
        // gen(c)=2 >= gen(b)=1 → c is provably NOT an ancestor of b
        assert_eq!(g.can_reject_ancestor("c", "b"), Some(true));
    }

    #[test]
    fn bounded_walk_matches_transitive_closure() {
        let g = sample();
        assert_eq!(g.is_ancestor_bounded("a", "e"), Some(true));
        assert_eq!(g.is_ancestor_bounded("b", "e"), Some(true));
        assert_eq!(g.is_ancestor_bounded("d", "e"), Some(true));
        assert_eq!(g.is_ancestor_bounded("c", "e"), Some(false));
        assert_eq!(g.is_ancestor_bounded("e", "a"), Some(false));
        assert_eq!(g.is_ancestor_bounded("a", "a"), Some(true));
    }

    #[test]
    fn cycle_is_rejected_at_build() {
        let r = GenGraph::build(vec![
            ("x".into(), vec!["y".into()]),
            ("y".into(), vec!["x".into()]),
        ]);
        assert!(matches!(r, Err(GenError::Cycle(_))));
    }

    #[test]
    fn missing_parent_is_rejected_at_build() {
        let r = GenGraph::build(vec![("q".into(), vec!["ghost".into()])]);
        assert!(matches!(r, Err(GenError::MissingParent(_, _))));
    }
}
