# CivitForge Master Traceability Matrix

**Version:** 0.1.0 | **Date:** 2026-05-30 | **Phase:** Phase 2 Architecture

---

## Yellow Papers → Blue Papers (Forward Traceability)

| Yellow Paper | Blue Paper(s) | Trace Type |
|---|---|---|
| YP-VERSION-CONTROL-GIT-001 (Git Object Model & DAG Consistency) | BP-CORE-API-001 §4, §5, §7 (Git Engine, Smart HTTP, gitoxide) | Requirements → Design |
| YP-VERSION-CONTROL-GIT-001 | BP-VFS-001 §4, §5, §7 (On-demand fetch, gRPC protocol) | Requirements → Design |
| YP-VERSION-CONTROL-GIT-001 | BP-BRAIN-001 §4 (Incremental indexing on push) | Requirements → Design |
| YP-VERSION-CONTROL-GIT-001 | proof_git_dag.lean (DAG acyclicity, Merkle uniqueness) | Requirements → Formal Proof |
| YP-STORAGE-CHUNKING-001 (FastCDC Content-Defined Chunking) | BP-RUNNER-001 §4, §7 (CSI mounts, LFS+ integration) | Requirements → Design |
| YP-STORAGE-CHUNKING-001 | BP-VFS-001 §5 (Placeholder hydration, chunk fetch) | Requirements → Design |
| YP-STORAGE-CHUNKING-001 | proof_chunking.lean (Bounded chunks, determinism) | Requirements → Formal Proof |
| YP-NETWORK-FEDERATION-001 (ForgeFed DAG Sync) | BP-CORE-API-001 §5, §7 (Federation engine, ActivityPub) | Requirements → Design |
| YP-NETWORK-FEDERATION-001 | BP-CRYPTO-001 §7 (mTLS for inter-node) | Requirements → Design |
| YP-NETWORK-FEDERATION-001 | proof_dag_sync.lean (Convergence, causal ordering) | Requirements → Formal Proof |
| YP-SECURITY-RBAC-001 (RBAC/ABAC) | BP-CORE-API-001 §4, §5, §7 (Auth middleware, RBAC evaluation) | Requirements → Design |
| YP-SECURITY-RBAC-001 | BP-RUNNER-001 §7 (Sandbox security context) | Requirements → Design |
| YP-SECURITY-RBAC-001 | BP-CRYPTO-001 §7 (SBOM, Cosign, certificate management) | Requirements → Design |
| YP-SECURITY-RBAC-001 | proof_rbac.lean (Deny-override, termination, inheritance) | Requirements → Formal Proof |
| YP-AI-RAG-001 (RAG over AST) | BP-BRAIN-001 §4, §5, §7 (tree-sitter, embeddings, RAG retrieval) | Requirements → Design |
| YP-AI-RAG-001 | proof_rag.lean (Cosine bounds, top-k distinctness) | Requirements → Formal Proof |

---

## Blue Papers → Yellow Papers (Reverse Traceability)

| Blue Paper | Yellow Paper(s) | Rationale |
|---|---|---|
| BP-CORE-API-001 | YP-VERSION-CONTROL-GIT-001, YP-SECURITY-RBAC-001, YP-NETWORK-FEDERATION-001 | Core API implements Git engine, auth, and federation |
| BP-RUNNER-001 | YP-STORAGE-CHUNKING-001, YP-SECURITY-RBAC-001 | Runner uses chunked storage and sandbox security |
| BP-BRAIN-001 | YP-AI-RAG-001, YP-VERSION-CONTROL-GIT-001 | Brain implements RAG pipeline triggered by Git events |
| BP-VFS-001 | YP-VERSION-CONTROL-GIT-001, YP-STORAGE-CHUNKING-001 | VFS provides on-demand access to Git objects and chunks |
| BP-CRYPTO-001 | YP-SECURITY-RBAC-001, YP-NETWORK-FEDERATION-001 | Crypto provides signing and mTLS for security and federation |

---

## Blue Papers → Interface Contracts

| Blue Paper | Interface Contract | Endpoints/Services |
|---|---|---|
| BP-CORE-API-001 | IC-CORE-API-001 | REST (auth, repos, PRs, issues, orgs), gRPC (VFS), SSH |
| BP-CORE-API-001 | IC-FEDERATION-001 | ActivityPub, gRPC FederationSyncService |
| BP-RUNNER-001 | IC-RUNNER-001 | gRPC PipelineService, K8s PipelineRun CRD, REST management |
| BP-BRAIN-001 | IC-BRAIN-001 | gRPC AIService, REST (chat, search, review) |
| BP-VFS-001 | IC-VFS-001 | FUSE callbacks, gRPC VFSFetchService |
| BP-CRYPTO-001 | IC-FEDERATION-001 | mTLS configuration, certificate rotation |

---

## Blue Papers → Formal Proofs

| Blue Paper | Proof File | Properties Proven |
|---|---|---|
| BP-CORE-API-001 | proof_git_dag.lean | DAG acyclicity, Merkle tree uniqueness, reachability transitivity, content-addressable uniqueness |
| BP-RUNNER-001 | proof_chunking.lean | FastCDC bounded chunks, determinism, delta-chunking preservation |
| BP-RUNNER-001 | proof_rbac.lean (sandbox security) | RBAC deny-override |
| BP-BRAIN-001 | proof_rag.lean | Cosine similarity ∈ [-1,1], top-k distinctness, dimensionality bounds |
| BP-CRYPTO-001 | proof_rbac.lean (certificate) | Policy termination |
| BP-CORE-API-001 | proof_dag_sync.lean | Eventual convergence, no data loss, causal ordering |

---

## Product Requirements → Blue Papers

| PRD Requirement | Blue Paper Section | Status |
|---|---|---|
| REQ-1.1: VFS for 5TB+ monorepos | BP-VFS-001 §1, §7 | Addressed |
| REQ-1.2: Rust Git backend (gitoxide) | BP-CORE-API-001 §3, §7 | Addressed |
| REQ-2.1: Block-level deduplication | BP-RUNNER-001 §7 (FastCDC), BP-VFS-001 §7 | Addressed |
| REQ-2.3: Data gravity mounting | BP-RUNNER-001 §7 (CSI) | Addressed |
| REQ-3.1: Rootless Podman execution | BP-RUNNER-001 §3, §7 | Addressed |
| REQ-3.2: K8s orchestration | BP-RUNNER-001 §3, §7 (kube-rs) | Addressed |
| REQ-3.4: SBOM + Cosign | BP-CRYPTO-001 §3, §7 | Addressed |
| REQ-4.1: Air-gapped AI | BP-BRAIN-001 §1, §8 (vLLM local) | Addressed |
| REQ-4.2: Codebase RAG | BP-BRAIN-001 §1, §7 (tree-sitter, Qdrant) | Addressed |
| REQ-4.3: Autonomous agents | BP-BRAIN-001 §7 (ReAct agent loop) | Addressed |
| REQ-5.1: Multi-master replication | BP-CORE-API-001 §7 (Federation engine) | Addressed |

---

## Technical Requirements → Blue Papers

| TRD Section | Blue Paper | Status |
|---|---|---|
| §2.1: Axum + tokio | BP-CORE-API-001 §3 | Addressed |
| §2.2: gitoxide (pure Rust) | BP-CORE-API-001 §3 | Addressed |
| §2.3: ForgeFed DAG sync | BP-CORE-API-001 §7, IC-FEDERATION-001 | Addressed |
| §3.1: CockroachDB | BP-CORE-API-001 §6, BP-RUNNER-001 §6 | Addressed |
| §3.2: FastCDC + S3 | BP-RUNNER-001 §7, BP-CRYPTO-001 §7 | Addressed |
| §3.3: Qdrant | BP-BRAIN-001 §6 | Addressed |
| §4.1: kube-rs Operator | BP-RUNNER-001 §3, §7 | Addressed |
| §4.2: Rootless Podman | BP-RUNNER-001 §3, §7 | Addressed |
| §4.3: Cosign/Sigstore | BP-CRYPTO-001 §3, §7 | Addressed |
| §5.1: tree-sitter AST | BP-BRAIN-001 §3, §7 | Addressed |
| §5.2: vLLM serving | BP-BRAIN-001 §8 | Addressed |
| §6: REST/gRPC/SSH APIs | BP-CORE-API-001 §5, IC-CORE-API-001 | Addressed |
| §7: Zero-trust auth | BP-CORE-API-001 §7, BP-CRYPTO-001 §7 | Addressed |

---

## Compliance → Blue Papers

| Standard | Blue Paper(s) | Section |
|---|---|---|
| SLSA L3/L4 | BP-RUNNER-001, BP-CRYPTO-001 | §11 Compliance Matrix |
| SOC2 CC6/CC7/CC8 | BP-CORE-API-001, BP-RUNNER-001, BP-BRAIN-001 | §11 Compliance Matrix |
| ISO 27001 | BP-CORE-API-001, BP-RUNNER-001, BP-BRAIN-001, BP-CRYPTO-001 | §11 Compliance Matrix |
| NIST SP 800-53 | BP-CORE-API-001, BP-RUNNER-001, BP-CRYPTO-001 | §11 Compliance Matrix |
| NIST SP 800-218 (SSDF) | BP-CRYPTO-001 | §11 Compliance Matrix |
| NTIA Minimum Elements | BP-CRYPTO-001 | §11 Compliance Matrix |
| EO 14028 | BP-CRYPTO-001 | §11 Compliance Matrix |
| FINRA 4530/4512 | BP-CORE-API-001, BP-BRAIN-001 | §11 Compliance Matrix |
| EU AI Act | BP-BRAIN-001 | §11 Compliance Matrix |

---

## Gap Analysis

| Area | Coverage | Gaps |
|---|---|---|
| Version Control | Full | None identified |
| Storage/Chunking | Full | None identified |
| Federation | Full | None identified |
| Security/RBAC | Full | None identified |
| AI/RAG | Full | None identified |
| VFS | Full | None identified |
| Supply Chain (SBOM/Cosign) | Full | None identified |
| CI/CD Orchestration | Full | None identified |
| Deployment (K8s) | Full | None identified |
| Compliance | Substantial | Penetration testing planned Phase 4 |
| Performance Benchmarks | Partial | Load testing blocked on staging env |

---

## 2026-10 Spec Research Loop — New Traceability Entries

| Artifact | Traces To | Type |
|---|---|---|
| REQ-LFS-012 (chunking parameter secrecy) | YP-STORAGE-CHUNKING-001 §Cutting-Edge Review; Alexeev/Percival/Zhang arXiv:2504.02095 | Requirement → Research |
| REQ-LFS-013 (pluggable chunker trait) | YP-STORAGE-CHUNKING-001; Gregoriadis et al. arXiv:2610.13704 | Requirement → Research |
| REQ-VCS-014 (generation numbers) | YP-VERSION-CONTROL-GIT-001 Axiom 3 enforcement note; Git commit-graph | Requirement → Design |
| REQ-FED-014 (anti-entropy) | YP-NETWORK-FEDERATION-001 Theorem 1; Demers et al. 1987 | Requirement → Research |
| REQ-FED-015 (conflict semantics) | YP-NETWORK-FEDERATION-001 Theorem 3; Shapiro et al. 2011 | Requirement → Research |
| REQ-SEC-007 (policy engine semantics) | YP-SECURITY-RBAC-001 Axioms 1–2; Cedar/AWS 2023 | Requirement → Research |
| CivitforgeProofs/proof_runner.lean | YP-RUNNER-CDC-001; BP-RUNNER-001 | Formal Proof |
| CivitforgeProofs/proof_auth_jwt.lean | YP-AUTH-JWT-001; RFC 7519 / RFC 8725 | Formal Proof |
| CivitforgeProofs/proof_crypto.lean | BP-CRYPTO-001; NIST SP 800-38D | Formal Proof |
| CivitforgeProofs/proof_pipeline.lean | BP-RUNNER-001 §5 (matrix strategy) | Formal Proof |
| Bibliography corrections ([2],[5],[7], YP-local lists) | Verified USENIX ATC'16 program, Knuth TAOCP, Bender et al. 2005 | Citation Hygiene |
| REQ-LFS-015/016 (layered index + refcount GC) | YP-STORAGE-INDEX-002; Zhu/Li/Patterson FAST 2008; git MIDX; restic/borg prior art | Requirement → Research |
| CivitforgeProofs/proof_index.lean | YP-STORAGE-INDEX-002 Theorems 1/2/4 | Formal Proof |
| crates/civit-storage/src/chunking.rs | YP-STORAGE-CHUNKING-001 ALG-CDC-001/001b; YP-STORAGE-INDEX-002 ALG-INDEX-002 | Implementation |
| REQ-VCS-015/016 (VFS metadata fidelity, status restriction) | YP-VFS-002; GVFS Protocol; ProjFS cache-state; EdenFS docs | Requirement → Research |
| BP-VFS-001 INV-V3 correction | YP-VFS-002 Definitions 2–3 (spec defect: ENODATA/size-0 contract) | Spec Correction |
| CivitforgeProofs/proof_vfs.lean | YP-VFS-002 Theorems 1–5 | Formal Proof |
| crates/civit-vfs/src/hydration.rs | YP-VFS-002 ALG-VFS-002 | Implementation |
| REQ-DB-001..004 (metadata isolation, causal token, stale-replica fallback, audit path) | YP-DATA-001; CockroachDB docs; HAT PVLDB 2013; Jepsen beta-20160829 | Requirement → Research |
| CivitforgeProofs/proof_consistency.lean | YP-DATA-001 Theorems 1–4 (MR/RYW/WFR by construction, router coverage) | Formal Proof |
| REQ-SHARD-001 (bounded loads) | YP-SHARDING-003; CH-BL; Lamping/Veach arXiv:1406.2294 | Requirement → Research |
| CivitforgeProofs/proof_sharding.lean | YP-SHARDING-003 Theorems 1–3 (walk safety, capacity, minimal disruption) | Formal Proof |
| crates/civit-shard/src/ring.rs `assign_bounded` | YP-SHARDING-003 ALG-SHARD-003 | Implementation |
| YP-VERSION-CONTROL-GIT-001 Round-2 review | commit-graph docs (corrected 2018/2022 history); Cohen/GRAIL/Bulteau 2024; gittuf NDSS'25 | Research |
| CivitforgeProofs/proof_git_dag.lean (gated section) | REQ-VCS-014; commit-graph soundness property | Formal Proof |
| crates/civit-git/src/generation.rs | REQ-VCS-014 (generation numbers, gated queries) | Implementation |
| REQ-FED-016/017 (replay protection, RFC 9421) | YP-NETWORK-FEDERATION-001 Round-2 review; RFC 9421; ForgeFed Codeberg | Requirement → Research |
| CivitforgeProofs/proof_dag_sync.lean (InboxReplay section) | REQ-FED-016 (replay rejection, signature requirement, window eviction) | Formal Proof |
| crates/civit-federation/src/replay.rs | REQ-FED-016 ALG (windowed seen-set) | Implementation |
| REQ-AI-012 (quantized index + exact re-rank) | YP-AI-RAG-001 Round-2 review; Extended-RaBitQ arXiv:2409.09913 | Requirement → Research |
| CivitforgeProofs/proof_rag.lean (quantization section) | YP-AI-RAG-001 (quantize_err_sqnorm, dotP_perturb_bound) | Formal Proof |
| crates/civit-brain/src/quantization.rs | REQ-AI-012 | Implementation |
| REQ-CI-011 correction + YP-RUNNER-SCHED-004 | Quincy/Firmament [49]; REQ-CI-004 consistency | Spec Correction |
| CivitforgeProofs/proof_runner.lean (Scheduler section) | YP-RUNNER-SCHED-004 Theorems 1–2 | Formal Proof |
| crates/civit-runner/src/scheduling.rs `balanced_round_robin` | YP-RUNNER-SCHED-004 ALG-SCHED-004 | Implementation |
| REQ-CI-008 correction (SLSA Build L3) + YP-ATTEST-005 | SLSA v1.0 spec [50]; in-toto [51]; gittuf [63] | Spec Correction |
| CivitforgeProofs/proof_attest.lean | YP-ATTEST-005 Theorems 1–3 | Formal Proof |
| NFR-PERF-002/003 corrections | Little's law [52]; tail-at-scale; REQ-VCS-014 gating | Spec Correction |
| CivitforgeProofs/proof_queue.lean | NFR-PERF-002/004 measurement-model obligations (conservation, Little, stability) | Formal Proof |
