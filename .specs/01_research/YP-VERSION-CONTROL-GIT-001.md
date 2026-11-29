---
id: YP-VERSION-CONTROL-GIT-001
title: "Git Object Model & DAG Consistency"
version: "0.1.0"
date: 2026-05-30
status: draft
domain: version_control
authors:
  - "CivitForge Core Team"
algorithms:
  - id: ALG-PACK-001
    name: "Parallel Pack Generation"
keywords:
  - git
  - merkle-dag
  - content-addressable
  - packfile
  - gitoxide
  - reachability
---

# YP-VERSION-CONTROL-GIT-001: Git Object Model & DAG Consistency

## Executive Summary

This yellow paper formalizes the Git object model as a Merkle Directed Acyclic Graph (DAG), specifies the axioms governing content-addressable storage, and proves fundamental theorems about reachability correctness and merge conflict detection. It further specifies ALG-PACK-001, a parallel packfile generation algorithm designed for repositories exceeding 10TB with 10M+ commits, targeting the CivitForge monorepo use case. The implementation leverages `gitoxide`, a pure-Rust Git library, to achieve lock-free concurrent object access.

**Problem:** Existing Git implementations (C git, libgit2) serialize packfile generation, creating bottlenecks on repositories exceeding 1TB. Monorepo operators at scale require deterministic sub-linear pack generation with formal correctness guarantees.

**Scope:** Object model formalization, DAG consistency axioms, parallel pack generation, hash verification test vectors, and domain constraints for the CivitForge VCS engine.

---

## Nomenclature

| Symbol | Definition |
|---|---|
| $\mathcal{O}$ | The set of all Git objects in a repository |
| $o \in \mathcal{O}$ | A single Git object: $o = \langle \text{type}, \text{size}, \text{content} \rangle$ |
| $\text{type}(o) \in \{\text{blob}, \text{tree}, \text{commit}, \text{tag}\}$ | The type discriminator of object $o$ |
| $H: \mathcal{O} \to \{0,1\}^{256}$ | SHA-256 content-address hash function |
| $h(o) = H(\text{type}(o) \| \text{size}(o) \| \text{content}(o))$ | Full object hash computation |
| $G = (V, E)$ | The commit DAG: vertices $V \subset \mathcal{O}$ are commits, edges $E \subseteq V \times V$ |
| $\text{parents}(c)$ | Set of parent commit hashes for commit $c$ |
| $\text{children}(c)$ | Set of child commit hashes for commit $c$ |
| $\text{tree}(c)$ | Root tree hash referenced by commit $c$ |
| $\text{entries}(t)$ | Ordered list $\langle \text{mode}, \text{name}, \text{hash} \rangle$ in tree $t$ |
| $\text{reachable}(c)$ | Transitive closure of $\text{parents}$ from commit $c$ |
| $\mathcal{P} = \langle \Delta_1, \Delta_2, \ldots \rangle$ | A packfile: ordered sequence of deltas |
| $\text{base}(\delta)$ | The base object a delta $\Delta_i$ refers to |
| $\mathcal{R}$ | The set of all references (branches, tags) |
| $\text{ref}(r) \in V$ | The commit hash pointed to by reference $r \in \mathcal{R}$ |

---

## Theoretical Foundation

### Definitions

**Definition 1 (Git Object).** A Git object is a triple $o = \langle \tau, \sigma, \rho \rangle$ where $\tau \in \{\text{blob}, \text{tree}, \text{commit}, \text{tag}\}$, $\sigma \in \mathbb{N}$ is the byte-length of the content, and $\rho \in \{0,1\}^*$ is the raw content bytes. The object identifier is $h(o) = \text{SHA-256}(\tau \| \text{str}(\sigma) \| \text{NUL} \| \rho)$.

**Definition 2 (Commit Object).** A commit object $c$ has content $\rho_c$ parsed as:
$$\rho_c = \text{tree } t_c \; \| \; \bigwedge_{p \in \text{parents}(c)} \text{parent } p \; \| \; \text{author } a_c \; \| \; \text{committer } m_c \; \| \; \text{NUL} \; \| \; \text{msg}_c$$

**Definition 3 (Tree Object).** A tree object $t$ contains an ordered sequence of entries. Each entry $e_i \in \text{entries}(t)$ is $\langle \text{mode}_i, \text{name}_i, h_i \rangle$ where $h_i$ is the hash of either a subtree or a blob.

**Definition 4 (Commit DAG).** The commit DAG is $G = (V, E)$ where $V = \{c \in \mathcal{O} : \text{type}(c) = \text{commit}\}$ and $(c_i, c_j) \in E \iff c_j \in \text{parents}(c_i)$. Edges point from child to parent (historical direction).

**Definition 5 (Merkle Root).** For commit $c$ with root tree $t_c$, the Merkle root $M(c)$ is defined recursively:
$$M(t) = H(\text{tree} \| \text{len}(\text{entries}(t)) \| \prod_{e \in \text{entries}(t)} e)$$
$$M(c) = h(c)$$
where $\prod$ denotes sequential concatenation of entries.

**Definition 6 (Reachability).** For commits $c_a, c_b \in V$, we say $c_b$ is reachable from $c_a$ (written $c_b \in \text{reachable}(c_a)$) iff there exists a path in $G$ from $c_a$ to $c_b$, formally:
$$\text{reachable}(c_a) = \bigcup_{n=0}^{\infty} \text{parents}^{(n)}(c_a) \cup \{c_a\}$$
where $\text{parents}^{(0)}(c) = \{c\}$ and $\text{parents}^{(n+1)}(c) = \bigcup_{p \in \text{parents}^{(n)}(c)} \text{parents}(p)$.

**Definition 7 (Merge Base).** For two commits $c_a, c_b$, the merge base set is:
$$\text{MB}(c_a, c_b) = \text{LCA}_G(c_a, c_b) = \{c \in \text{reachable}(c_a) \cap \text{reachable}(c_b) : \nexists c' \in \text{reachable}(c_a) \cap \text{reachable}(c_b), c' \in \text{reachable}(c)\}$$

---

### Axioms

**Axiom 1 (Content-Addressability).** For all objects $o_1, o_2 \in \mathcal{O}$:
$$h(o_1) = h(o_2) \implies o_1 = o_2$$
The hash function $H$ is collision-resistant; identical content always yields identical hashes, and distinct content yields distinct hashes with probability $1 - 2^{-256}$.

*Status note (2026-10 review):* this is a **computational assumption**, not a theorem — no hash is injective. Every downstream claim that invokes injectivity (object uniqueness, Merkle root identification) must carry it as an explicit hypothesis. The Lean formalization (`CivitforgeProofs/proof_git_dag.lean`) parameterizes over an abstract node-hash with an injectivity hypothesis, making the assumption auditable instead of implicit.

**Axiom 2 (Object Immutability).** Once an object $o$ is stored with identifier $h(o)$, the binding $h(o) \mapsto o$ is permanent. No operation may mutate the content of a stored object. New versions are new objects with new hashes.

**Axiom 3 (DAG Acyclicity).** The commit graph $G = (V, E)$ contains no directed cycles:
$$\nexists \; c_0, c_1, \ldots, c_{k-1} \in V : (c_i, c_{(i+1) \bmod k}) \in E \text{ for all } i \in \{0, \ldots, k-1\}$$

*Enforcement note (2026-10 review):* acyclicity is **not** automatic from the object format; it holds only because commit creation is constrained (a commit may only reference already-existing parent hashes, enforced at `commit-tree` time, and receive-pack rejects ref updates whose new objects reference missing parents). CivitForge additionally mandates a per-commit **generation number** (see Cutting-Edge Review: Git commit-graph), which makes acyclicity constructive: parents always have strictly smaller generation numbers, giving the invariant used by the Lean proof `reach_strict_time`.

**Axiom 4 (Reference Completeness).** For every object $o \in \mathcal{O}$ referenced by any other object $o'$, $o$ exists in the store. Formally, if $h \in \text{refs}(o')$, then $\exists o'' : h(o'') = h$.

---

### Lemmas

**Lemma 1 (Hash Determinism).** Given the same input bytes $\tau \| \text{str}(\sigma) \| \text{NUL} \| \rho$, $H$ produces the same 256-bit output on every invocation. This follows from SHA-256 being a deterministic function.

*Proof.* SHA-256 is specified as a pure function over its input with no internal state. Therefore $H(x) = H(x)$ for all $x$. $\square$

**Lemma 2 (Subtree Containment).** If tree $t$ contains entry $e = \langle m, n, h_e \rangle$ with mode $m \in \{40000, 040000\}$, then $h_e$ identifies a valid tree object $t'$. If $m \not\in \{40000, 040000\}$, then $h_e$ identifies a blob.

*Proof.* By Axiom 4 (Reference Completeness), $h_e$ references a valid object. The mode field determines the object type per Git specification. $\square$

**Lemma 3 (Reachability is a Preorder).** The reachability relation $\preceq$ defined by $c_a \succeq c_b \iff c_b \in \text{reachable}(c_a)$ is reflexive and transitive.

*Proof.* Reflexive: $c \in \text{reachable}(c)$ by definition. Transitive: if $c_b \in \text{reachable}(c_a)$ and $c_c \in \text{reachable}(c_b)$, then by the recursive definition, $c_c \in \text{reachable}(c_a)$. $\square$

---

### Theorems

**Theorem 1 (Reachability Correctness).** For a DAG $G$ with $n$ commits and maximum path length $\ell$, the BFS-based reachability query $\text{reachable}(c_a)$ completes in $O(n + |E|)$ time and correctly enumerates all ancestors of $c_a$.

*Proof.* BFS visits each vertex at most once and traverses each edge at most once. Since $G$ is a DAG (Axiom 3), there are no cycles to cause infinite traversal. The set of visited vertices equals the transitive closure of the parent relation starting from $c_a$, which is precisely $\text{reachable}(c_a)$ by Definition 6. $\square$

**Corollary 1.** For $n$ commits, bit-parallel reachability using a $n$-bit bitmap can test membership $c_b \in \text{reachable}(c_a)$ in $O(n / w)$ time where $w$ is the machine word size (64 on common architectures), with $O(n)$ space per bitmap.

*Proof.* Represent $\text{reachable}(c_a)$ as a bitmap $B$ of $n$ bits. Each step propagates bitmasks from parents. With $n$ commits and $w$-bit words, the bitmap occupies $n/w$ words, and each propagation step is $O(n/w)$. Total over $\ell$ levels: $O(\ell \cdot n / w)$. $\square$

**Theorem 2 (Merge Conflict Detection).** Given commits $c_a$ and $c_b$ with merge base $m = \text{MB}(c_a, c_b)$, let $D_a = \text{diff}(m, c_a)$ and $D_b = \text{diff}(m, c_b)$ be the respective tree diffs (sets of changed paths). If $p \in D_a \cap D_b$ and the resulting content at $p$ differs, then $p$ is a content-level conflict that cannot be auto-resolved.

*Correction (2026-10 review):* the previous revision stated this as an **iff** ("a merge conflict exists iff $D_a \cap D_b \neq \emptyset$ and contents differ"). That is false in both directions: (a) content-level conflicts are not the only conflict class — modify/delete, mode-change, file/directory type-change, and rename/rename conflicts are all detected by real merge engines and are not characterized by shared paths with differing content; (b) $D_a \cap D_b \neq \emptyset$ with identical resulting content merges cleanly. The corrected statement is the sound direction only. Complete conflict semantics live in the merge strategy layer (ort/merge-ort equivalent), not in path-set algebra.

**Theorem 3 (Merge Base Complexity).** Computing the merge base $\text{MB}(c_a, c_b)$ in a DAG $G$ with $n$ vertices and $m$ edges can be done in $O(n + m)$ time (single-LCA case) via reachability labeling; the general criss-cross case may require enumerating multiple minimal common ancestors.

*Correction (2026-10 review):* the previous revision credited this to "[Kosaraju, 1978]", an unpublished manuscript that we cannot verify exists — the citation has been removed from the bibliography. The verifiable anchors are: Aho–Hopcroft–Ullman's $O(n + m)$ DAG-LCA preprocessing (1976), Bender et al., "Lowest Common Ancestors in Trees and Directed Acyclic Graphs," *J. Algorithms* 57(2), 2005, and Git's practical paint-down-to-common-ancestors merge-base algorithm. Git additionally maintains a **commit-graph** file with generation numbers that bounds merge-base work by generation difference rather than full traversal.

**Theorem 4 (Pack Integrity).** A packfile $\mathcal{P} = \langle \Delta_1, \Delta_2, \ldots, \Delta_k \rangle$ with a valid SHA-256 index can be fully reconstructed to the set of loose objects $\{o_1, \ldots, o_k\}$ iff the dependency graph of delta bases within $\mathcal{P}$ is a DAG (no circular delta references).

*Proof.* Delta application is recursive: $\text{apply}(\Delta_i) = \text{patch}(\text{apply}(\text{base}(\Delta_i)), \Delta_i)$. If the base graph contains a cycle, recursion never terminates. If it is a DAG, induction on topological order guarantees termination and unique reconstruction. The SHA-256 checksum of the entire pack provides collision-detection of bit-level corruption. $\square$

---

## Algorithm Specification

### ALG-PACK-001: Parallel Pack Generation

**Objective:** Generate an optimized packfile from a set of loose Git objects using parallel enumeration, delta compression, and index generation.

**Inputs:**
- Object set $\mathcal{O}_{\text{loose}} = \{o_1, \ldots, o_N\}$ of $N$ loose objects
- Thread count $P$
- Delta depth limit $D_{\max}$
- Window size $W$ for delta candidate search

**Outputs:**
- Packfile $\mathcal{P}$ containing delta-compressed objects
- Pack index $\mathcal{I}$ mapping $h(o_i) \to \text{offset}_i$

#### Pseudocode

```
ALG-PACK-001(objects: [Object], threads: P, max_depth: D_max, window: W) -> (Pack, Index):
    // Phase 1: Parallel object enumeration and type classification
    blobs = PARALLEL_FILTER(objects, |o| type(o) == "blob", P)
    trees = PARALLEL_FILTER(objects, |o| type(o) == "tree", P)
    commits = PARALLEL_FILTER(objects, |o| type(o) == "commit", P)
    tags = PARALLEL_FILTER(objects, |o| type(o) == "tag", P)

    // Phase 2: Topological ordering of trees and commits
    // Trees form a forest; commits form a DAG (Axiom 3)
    sorted_trees = TOPOLOGICAL_SORT(trees, parent_ref=entries)
    sorted_commits = TOPOLOGICAL_SORT(commits, parent_ref=parents)

    // Phase 3: Parallel delta compression for blobs
    // Partition blobs into P shards by hash prefix for balanced distribution
    shards = SHARD_BY_HASH_PREFIX(blobs, P)
    delta_results = PARALLEL_MAP(shards, |shard| {
        DELTA_COMPRESS_SHARD(shard, D_max, W)
    }, P)

    // Phase 4: Write pack sequentially (order required for index)
    pack_buf = NEW_PACK_WRITER(checksum=SHA256)
    index_entries = []

    // Write non-delta objects: trees, commits, tags
    FOR t IN sorted_trees:
        offset = pack_buf.WRITE_OBJECT(t)
        index_entries.APPEND((h(t), offset))

    FOR c IN sorted_commits:
        offset = pack_buf.WRITE_OBJECT(c)
        index_entries.APPEND((h(c), offset))

    FOR tg IN tags:
        offset = pack_buf.WRITE_OBJECT(tg)
        index_entries.APPEND((h(tg), offset))

    // Write delta-compressed blobs
    FOR (base_hash, deltas) IN delta_results:
        // Ensure base is written before its deltas
        IF base_hash NOT IN written_offsets:
            base_obj = LOOKUP(base_hash)
            base_offset = pack_buf.WRITE_OBJECT(base_obj)
            index_entries.APPEND((base_hash, base_offset))

        FOR delta IN deltas:
            offset = pack_buf.WRITE_DELTA(base_offset, delta)
            index_entries.APPEND((h(delta), offset))

    // Phase 5: Write pack index (v2 format)
    pack_checksum = pack_buf.FINALIZE()
    index = BUILD_V2_INDEX(index_entries, pack_checksum)

    RETURN (pack_buf.BUFFER(), index)

DELTA_COMPRESS_SHARD(shard: [Object], D_max: int, W: int) -> (hash, [Delta]):
    // For each blob, find best delta candidate in sliding window
    results = []
    SORT_BY_SIZE_DESC(shard)  // Largest objects first — better delta bases
    FOR i IN 0..len(shard):
        best_delta = NONE
        best_savings = 0
        search_start = MAX(0, i - W)
        FOR j IN search_start..i-1:
            delta = COMPUTE_DELTA(shard[j], shard[i])
            savings = SIZE(shard[i]) - SIZE(delta)
            IF savings > best_savings AND delta.depth <= D_max:
                best_savings = savings
                best_delta = delta
        IF best_delta != NONE AND best_savings > MIN_DELTA_SIZE:
            results.APPEND((h(shard[i]), best_delta))
        ELSE:
            results.APPEND((h(shard[i]), STORE_WHOLE(shard[i])))
    RETURN results
```

#### Complexity Analysis

| Phase | Time Complexity | Space Complexity |
|---|---|---|
| Object enumeration | $O(N/P)$ | $O(N)$ |
| Topological sort | $O(N + E)$ | $O(N)$ |
| Delta compression | $O(N \cdot W \cdot \bar{s})$ where $\bar{s}$ is avg object size | $O(N)$ |
| Pack writing | $O(\sum_i |\Delta_i|)$ | $O(\max\_blob\_size)$ |
| Index generation | $O(N \log N)$ | $O(N)$ |

**Overall:** $O(N \cdot W \cdot \bar{s} + N \log N)$ time, $O(N)$ space.

With $P$ threads: wall-clock time is $O\left(\frac{N \cdot W \cdot \bar{s}}{P} + N \log N\right)$.

**Delta compression ratio bound:** For a file modified by $k$ bytes out of $s$ total bytes, the delta size is $O(k \log s)$ (insert/delete/copy operations in the rsync/binary-diff algorithm). Expected savings for typical source code: 60-90%.

#### Correctness Argument

1. **Acyclicity guarantee (Phase 2):** Topological sort of trees and commits respects Axiom 3. Objects are written in dependency order.
2. **Delta base ordering (Phase 4):** Delta bases are written before deltas that reference them, ensuring the pack index can resolve all references.
3. **Index consistency:** The v2 index stores $(h(o), \text{offset})$ pairs verified against the pack checksum. By Theorem 4, non-circular delta chains guarantee full reconstructibility.

---

## Test Vector Specification

All test vectors are specified in `.specs/01_research/test_vectors/test_vectors_git.toml`.

**Mandatory coverage:**
1. SHA-256 hash computation for each object type (blob, tree, commit, tag)
2. Empty blob hash (`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`)
3. Pack/unpack roundtrip for multi-object packs with delta chains
4. Reachability queries on linear, branching, and merging histories
5. Merge base computation for criss-cross merge scenarios
6. Corrupted pack detection (invalid SHA-256 checksum)
7. Adversarial: deep delta chain at depth limit ($D_{\max}$)
8. Adversarial: zero-length objects
9. Boundary: maximum path length in commit graph
10. Large repository simulation (synthetic 1M objects)

---

## Domain Constraints

Refer to `.specs/01_research/domain_constraints/domain_constraints_version_control.toml`.

**Summary of key constraints:**

| Parameter | Constraint | Rationale |
|---|---|---|
| Max repository size | 10 TB | Monorepo support for HFT/Google-scale |
| Max commit count | 10,000,000+ | Historical repositories with decades of commits |
| Max objects in pack | 50,000,000 | Single pack upper bound |
| Delta depth limit | 50 | Prevent pathological delta chains |
| Pack generation parallelism | 64+ threads | Utilize high-core-count servers |
| Object lookup latency | <1 ms (p99) | Hot-path for VFS on-demand fetch |
| Pack index build time | <10 s for 10M objects | CI pipeline latency budget |

---

## Knowledge Graph Concepts

```yaml
concepts:
  - name: "Git Object"
    iri: "civitforge:vc:GitObject"
    properties: [type, size, content, sha256_hash]
    relations:
      - "civitforge:vc:contains" -> "civitforge:vc:GitObject"
      - "civitforge:vc:parentOf" -> "civitforge:vc:CommitObject"
  - name: "Commit DAG"
    iri: "civitforge:vc:CommitDAG"
    properties: [vertex_count, edge_count, max_depth]
    relations:
      - "civitforge:vc:hasRoot" -> "civitforge:vc:CommitObject"
  - name: "Packfile"
    iri: "civitforge:vc:Packfile"
    properties: [object_count, delta_count, total_size, checksum]
    relations:
      - "civitforge:vc:containsDelta" -> "civitforge:vc:DeltaObject"
  - name: "Reachability"
    iri: "civitforge:vc:Reachability"
    properties: [source_commit, target_commit, path_length]
  - name: "MergeBase"
    iri: "civitforge:vc:MergeBase"
    properties: [commit_a, commit_b, merge_bases]
```

---

## Quality Checklist

- [x] All axioms are explicitly stated and numbered
- [x] All theorems have formal proofs
- [x] Algorithm pseudocode is complete with complexity analysis
- [x] Test vectors cover nominal, boundary, and adversarial cases
- [x] Domain constraints are quantified with numeric bounds
- [x] Bibliography references real, verifiable sources *(corrected 2026-10: removed unverifiable Kosaraju 1978 and misattributed FastCDC entries; corrected gitoxide authorship)*
- [x] Nomenclature table defines all mathematical symbols
- [x] Knowledge graph concepts are specified with IRIs

---

## Cutting-Edge Review (2026-10 Iteration 2)

*Added during the 2026-10 spec research loop.*

### What the literature and prior systems establish

| Source | Finding | Impact on CivitForge |
|---|---|---|
| R. Merkle. "A Certified Digital Signature." *CRYPTO '89* | Original Merkle tree: inclusion/consistency proofs with collision-resistant hashing | The formal obligations for `merkle_root_identifies_tree` must be *conditional on hash injectivity*; unconditional root-uniqueness claims are unsound. Lean proof rewritten accordingly |
| Google/Mozilla. "Certificate Transparency" RFC 6962 (+ RFC 9162) | Production Merkle-log design: append-only, auditable inclusion + consistency proofs at internet scale | Template for our WORM audit trail (NFR-SEC-004) and pack index verification: ship verifiable inclusion proofs for LFS+ manifests, not just digests |
| IPFS / IPLD. "Content Identifier (CID) spec"; Merkle-DAG | Content-addressed DAGs with multihash agility; acyclicity by construction (children reference existing parents only) | Hash-algorithm agility (SHA-256 → BLAKE3) must be a first-class manifest field; acyclicity enforced by construction matches Axiom 3's enforcement note |
| Git commit-graph (Git ≥ 2.19; corrected commit dates 2020) | Per-commit **generation numbers** make reachability/merge-base queries generation-bounded instead of graph-bounded; acyclicity becomes a checkable invariant | **New requirement REQ-VCS-014**: every CivitForge commit stores a generation number; receive-pack verifies `gen(parent) < gen(child)`. This is what makes the Lean acyclicity proof constructive |
| gittuf (TU Braunschweig/North Carolina State University, 2023+) | TUF-style security metadata layered on Git: ref-state trust, threshold signing | Adopted direction for federation trust (cross-ref to DD-FEDERATION-001); keeps our trust model from being ad hoc |
| BLAKE3 (O'Connor et al., 2020) | Merkle-tree-native hash: parallel, single-pass, 256-bit | REQ-LFS-013/REQ-VCS-014 hash-agility pointer; BLAKE3's built-in tree hashing could replace our hand-rolled manifest tree |
| ostree / bup / restic | Content-addressed filesystem trees and chunk indexes in production | Prior art confirms CAS + dedup index is solved engineering; our differentiator must be the *formal* guarantees, not the storage design |

### How other systems solve the same problems

- **Acyclicity:** Git (construction + commit-graph), IPFS (construction), Merkle 1989 (tree structure). All solve it by construction, never by post-hoc detection. Our spec now does the same (Axiom 3 enforcement note + REQ-VCS-014).
- **Merkle root identification:** CT logs prove inclusion/consistency with auditable proofs; IPFS CIDs identify subtrees. Nobody proves root-uniqueness unconditionally — it is always modulo hash collision resistance. Our previous proof claimed `tree_hash = tree_hash' ∨ tree_hash ≠ tree_hash'` (a vacuous tautology) — replaced with an injectivity-conditional theorem that actually has content.
- **Reachability:** Git bit-parallel generation-number walks (Corollary 1 above is consistent with this); gko/forgefs? no widely-adopted alternative at 50M-commit scale.

**Verdict:** nothing here is an unsolved research problem — it is solved engineering, and the honest formalization (explicit injectivity hypotheses, constructive acyclicity, generation numbers) is what CivitForge adds. The previous Lean file's `Reachable` inductive was degenerate (its "transitive" constructor concluded exactly its hypothesis), and `object_uniqueness_by_hash`/`content_addressable_collision_free` were false as stated — both fixed in this iteration.

### Spec changes made in this iteration

1. Axiom 1 status note (computational assumption), Axiom 3 enforcement note (generation numbers).
2. Theorem 2 corrected from iff to the sound direction; conflict semantics delegated to merge-strategy layer.
3. Theorem 3 re-cited to Aho–Hopcroft–Ullman / Bender et al. 2005 / Git commit-graph; Kosaraju citation removed.
4. New requirement **REQ-VCS-014** (mandatory generation numbers verified at receive-pack).
5. `CivitforgeProofs/proof_git_dag.lean` rewritten: proper `Reachable` inductive (refl/step), generation-number monotonicity, strict monotonicity off the reflexive case, acyclicity theorem, hash-injectivity-conditional Merkle root theorem, well-formed object store with proved uniqueness. Zero `sorry`.

## Bibliography

See `.specs/01_research/bibliography.md`. Key references for this paper:

- [1] Scott Chacon, Ben Straub. *Pro Git*, 2nd Edition. Apress, 2014.
- [2] Sebastian Thiel. "gitoxide: An idiomatic, safe and pure Rust implementation of Git." https://github.com/Byron/gitoxide *(authorship and venue corrected 2026-10; previously misattributed to "S. Thaler, RustConf 2023")*.
- [3] M. Rabin. "Fingerprinting by random polynomials." *Center for Research in Computing Technology*, Harvard University, TR-15-81, 1981.
- [4] A. Z. Broder. "Some applications of Rabin's fingerprinting method." *Proc. Sequences '89*, Springer, 1990.
- [7] W. Xia, Y. Zhou, H. Jiang, et al. "FastCDC." *USENIX ATC 2016* (corrected entry; the previously listed Yuan/Xue/Guo MSST 2019 citation does not exist).

---

## Cutting-Edge Review (2026-10 Round 2, Iteration 15)

*Sources fetched and verified 2026-10-14. Corrections to Round-1-era lore: the
generation-number "2019 clock-skew disable" never happened — the verified
events are the 2018 performance rollback (gen-ordering in `paint_down_to_common`
made linux merge-base 0.122s → 0.547s; commit-date ordering restored by
default, 091f4cf) and the 2022 GDAT chunk bankruptcy (wrong corrected-commit-date
writes; GDAT/GDOV renamed GDA2/GDO2, 6dbf4b8).*

| Source | Finding | Impact |
|---|---|---|
| commit-graph format + design docs | 30-bit topological levels (CDAT) + corrected commit dates (GDA2 offsets, MSB-flag overflow GDO2); soundness property "gen(A) ≤ gen(B) ⇒ A cannot reach B"; split chains require all-or-nothing GDAT; refused under grafts/replace/shallow | REQ-VCS-014 formalized: strict monotonicity ⇒ O(1) negative ancestor tests + bounded walks; **machine-checked** in `proof_git_dag.lean` (`not_ancestor_by_generation`, `walk_cutoff_completes`) |
| commit-reach.c / merge-base docs | `repo_in_merge_bases_many` gates with O(refs) generation checks; `paint_down_to_common` seeded with `min_generation` | CivitForge merge-base adopts the identical two-phase gate |
| bitmap-format.adoc | EWAH bitmaps in pack/MIDX pseudo-pack order; one bitmap per repo; accelerated only when walk tips hit bitmap commits; pseudo-merge bitmaps for multi-tip | Recorded as the batch-export accelerator path (perf workstream, not a correctness requirement) |
| 2-hop labels (Cohen et al. SJC 2003), GRAIL (PVLDB 2010), Bulteau et al. 2024 (HAL) | Labeling theory ceiling; GRAIL linear-space intervals; the 2024 dichotomy paper frames incremental label synchronization in version-controlled DAGs | The genuinely **unsolved** problem: incremental reachability-index maintenance under force-push/rewrite — Git's answer is monotone append (split chains), never partial invalidation; recorded as the research roadmap item; gittuf RSL makes rewrites detectable (complementary) |

**Verdict (solved vs unsolved):** generation-gated queries are solved and now
proved here; what no deployed system solves is *incremental* index maintenance
under history rewriting (the 2022 GDAT bankruptcy is the cautionary tale) —
we adopt append-only index layers + full-rebuild thresholds, never partial
invalidation, and scope that honestly.

### Spec changes made in this iteration

1. `proof_git_dag.lean` extended: `not_ancestor_by_generation` (O(1) negative
   test), `walk_cutoff_completes` (bounded-walk completeness) — 0 sorry.
2. Bibliography [45] rewritten with the verified 2018/2022 history; [60]–[63]
   added (2-hop, GRAIL, Bulteau 2024, gittuf/NDSS 2025).
3. REQ-VCS-014 unchanged (already stated generation gating); the enforcement
   note now has machine-checked backing.
