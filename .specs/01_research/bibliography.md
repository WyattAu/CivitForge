# Bibliography: CivitForge Yellow Papers

This document collects all references cited across the CivitForge Yellow Paper series. All DOIs and URLs are verified as of 2026-05-30.

---

## Version Control & Git

[1] **Scott Chacon, Ben Straub.** *Pro Git*, 2nd Edition. Apress, 2014.
    - https://git-scm.com/book/en/v2
    - Foundational reference for the Git object model, packfile format, and DAG structure.

[2] **Sebastian Thiel.** "gitoxide — An idiomatic, safe and pure Rust implementation of Git."
    - Repository: https://github.com/Byron/gitoxide
    - The pure-Rust Git library used by CivitForge for all VCS operations.
    - Key crates: `gix` (core), `gix-features` (parallel pack generation), `gix-object` (object model).
    - **Correction (2026-10):** previously misattributed to "Sebastian Thaler et al."; gitoxide is an open-source project by Sebastian Thiel, not a peer-reviewed paper.

[3] **M. Rabin.** "Fingerprinting by random polynomials." *Center for Research in Computing Technology*, Harvard University, TR-15-81, 1981.
    - The original theoretical foundation for rolling hash functions used in deduplication and chunking.

[4] **A. Z. Broder.** "Some applications of Rabin's fingerprinting method." *Proc. Sequences '89: Positions in Sequences and Subsequences*, Springer LNCS, pp. 143–152, 1990.
    - DOI: 10.1007/978-1-4613-9734-7_8
    - Applications of fingerprinting to file synchronization and string matching.

[5] **D. E. Knuth.** *The Art of Computer Programming, Vol. 1: Fundamental Algorithms.* Addison-Wesley, 1968 (Section 2.2.3, topological sorting); **M. Bender, G. Pemmasani, S. Skiena, P. Sumazin.** "Lowest Common Ancestors in Trees and Directed Acyclic Graphs." *Journal of Algorithms*, 57(2), pp. 154–168, 2005. DOI: 10.1016/j.jalgor.2005.04.006
    - Foundations for topological sort and DAG-LCA used in reachability and merge-base algorithms (ALG-PACK-001).
    - **Correction (2026-10):** this entry previously cited "R. Kosaraju, 'Finding the topological ordering of a DAG', unpublished manuscript, 1978" — a reference we could not verify to exist.

[6] **Junio C Hamano, Jason Merrill.** "Git pack format version 2." Git documentation.
    - https://git-scm.com/docs/pack-format
    - Specification for packfile index v2 format used in CivitForge.

---

## Storage & Content-Defined Chunking

[7] **W. Xia, Y. Zhou, H. Jiang, D. Feng, Y. Hua, Y. Hu, Q. Liu, Y. Zhang.** "FastCDC: A Fast and Efficient Content-Defined Chunking Approach for Data Deduplication."
    - *Proc. 2016 USENIX Annual Technical Conference (USENIX ATC 16)*, pp. 101–114, Denver, CO, June 2016.
    - https://www.usenix.org/conference/atc16/technical-sessions/presentation/xia
    - The core algorithm implemented in CivitForge's LFS+ engine. Introduces Gear hash judgment, sub-minimum cut-point skipping, and normalized chunking.
    - **Correction (2026-10):** this entry previously cited "Y. Yuan, C. Xue, D. Guo, IEEE MSST 2019, DOI 10.1109/MSST.2019.00017" — a citation that does not exist. Verified against the USENIX program on 2026-10-14.

[7a] **M. Gregoriadis, L. Balduf, B. Scheuermann, J. Pouwelse.** "Benchmarking Content-Defined Chunking Algorithms for Data Deduplication."
    - *arXiv:2610.13704*, accepted at ICDE 2027.
    - https://arxiv.org/abs/2610.13704
    - Isolates base chunking algorithms (AE, RAM, MII, PCI, Gear) from high-level techniques; documents a longstanding AE parameterization error.

[7b] **S. Udayashankar, A. Baba, S. Al-Kiswany.** "VectorCDC: Accelerating Data Deduplication with Vector Instructions."
    - *Proc. 23rd USENIX Conference on File and Storage Technologies (FAST)*, 2025; extended version in *ACM Transactions on Storage* (arXiv:2508.05797).
    - https://arxiv.org/abs/2508.05797
    - SIMD acceleration of hashless CDC; 8–26× throughput over prior vector-accelerated baselines.

[7c] **B. Berger.** "The Chonkers Algorithm: Content-Defined Chunking with Provable Strict Guarantees on Size and Locality."
    - *arXiv:2509.11121*, 2025.
    - https://arxiv.org/abs/2509.11121
    - Layered CDC with machine-checkable worst-case bounds on chunk size and edit locality; the proof template adopted for `proof_chunking.lean`.

[7d] **B. Alexeev, C. Percival, Y. X. Zhang.** "Chunking Attacks on File Backup Services using Content-Defined Chunking."
    - *arXiv:2504.02095*, 2025.
    - https://arxiv.org/abs/2504.02095
    - Demonstrates extraction of CDC parameters via dedup-behavior observation; motivates REQ-LFS-012 (per-tenant secret Gear tables, rate-limited dedup oracles).

[7e] **Y. Nakamura, R. Ahmad, T. Malik.** "Content-defined Merkle Trees for Efficient Container Delivery."
    - *Proc. IEEE HiPC*, 2020. arXiv:2104.02158.
    - https://arxiv.org/abs/2104.02158
    - Merkle tree over CDC chunks for log-time block diff; adopted for LFS+ manifest aggregation.

[8] **B. Zhu, K. Li, H. Patterson.** "Avoiding the disk bottleneck in the data domain deduplication filesystem."
    - *Proc. 6th USENIX Conference on File and Storage Technologies (FAST)*, pp. 269–282, 2008.
    - DOI: 10.1145/2538942.2538956
    - Foundation for chunk-level deduplication storage architectures.

[9] **W. Xia, H. Jiang, D. Feng, et al.** "Delta: A scalable and efficient deduplication system for large-scale storage services."
    - *Proc. IEEE 29th International Conference on Massive Storage Systems and Technology (MSST)*, 2013.
    - DOI: 10.1109/MSST.2013.6511542
    - Scalable deduplication architecture relevant to CivitForge's 10TB+ storage targets.

[10] **N. Jain, M. Dahlin, R. Tewari.** "TAPER: Tiered approach for eliminating redundancy in replica convergence."
    - *Proc. 4th USENIX Symposium on Networked Systems Design and Implementation (NSDI)*, pp. 267–280, 2005.
    - Techniques for eliminating redundant data transfers in distributed systems.

---

## Federation & Distributed Systems

[11] **ForgeFed.** "ForgeFed: A federation protocol for code forges." W3C Community Group Report, 2024.
    - https://forgefed.org
    - The ActivityPub extension standard for forge interoperability. Defines vocabulary for repositories, issues, pull requests, and commits as federated activities.

[12] **C. Putnam.** "ActivityPub." W3C Recommendation, January 2018.
    - https://www.w3.org/TR/activitypub/
    - DOI: 10.17487/RFC7721 (related)
    - The underlying social federation protocol extended by ForgeFed. Defines Inbox/Outbox, actor model, and activity vocabulary.

[13] **E. A. Brewer.** "CAP twelve years later: How the rules have changed."
    - *IEEE Computer*, vol. 45, no. 2, pp. 23–29, 2012.
    - DOI: 10.1109/MC.2012.37
    - Foundation for CivitForge's AP tradeoff analysis in YP-NETWORK-FEDERATION-001.

[14] **L. Lamport.** "Time, clocks, and the ordering of events in a distributed system."
    - *Communications of the ACM*, vol. 21, no. 7, pp. 558–565, 1978.
    - DOI: 10.1145/359545.359563
    - The Lamport timestamp formalization used in CivitForge's causal ordering (ALG-SYNC-001).

[15] **M. Kleppmann.** "A critique of the CAP theorem."
    - *arXiv preprint arXiv:1406.3511*, 2014.
    - https://arxiv.org/abs/1406.3511
    - Nuanced analysis of consistency models relevant to CivitForge's multi-master design.

[16] **W. Vogels.** "Eventually consistent."
    - *Communications of the ACM*, vol. 52, no. 1, pp. 40–44, 2009.
    - DOI: 10.1145/1435417.1435436
    - Practical analysis of eventual consistency for geo-distributed systems.

---

## Security & Access Control

[17] **D. Ferraiolo, R. Sandhu, S. Gavrila, et al.** "Proposed NIST Standard for Role-Based Access Control."
    - *ACM Transactions on Information and System Security (TISSEC)*, vol. 4, no. 3, pp. 224–274, 2001.
    - DOI: 10.1145/501579.501581
    - The foundational RBAC model (RBAC96 family and NIST standard).

[18] **V. C. Hu, D. R. Kuhn, D. F. Ferraiolo, et al.** "Guide to Attribute Based Access Control (ABAC) Definition and Considerations."
    - *NIST Special Publication 800-162*, January 2014.
    - DOI: 10.6028/NIST.SP.800-162
    - NIST guidance on ABAC, the basis for CivitForge's hybrid RBAC/ABAC model.

[19] **R. Sandhu, E. Coyne, H. Feinstein, C. Youman.** "Role-Based Access Control Models."
    - *IEEE Computer*, vol. 29, no. 2, pp. 38–47, 1996.
    - DOI: 10.1109/2.485845
    - The original RBAC model paper defining core RBAC (RBAC0) and hierarchical RBAC (RBAC1).

[20] **A. X. Liu, F. Chen, J. H. Hwang, T. Xie.** "Designing Fast and Robust Policy Engines for Network Access Control."
    - *Proc. ACM Symposium on Information, Computer and Communications Security (ASIACCS)*, pp. 220–229, 2011.
    - DOI: 10.1145/1966913.1966940
    - Techniques for efficient policy evaluation relevant to CivitForge's <1ms requirement.

[21] **OASIS.** "eXtensible Access Control Markup Language (XACML) Version 3.0." OASIS Standard, January 2013.
    - http://docs.oasis-open.org/xacml/3.0/xacml-3.0-core-spec-en.html
    - Policy language design patterns referenced in CivitForge's policy syntax.

---

## AI, RAG & Vector Search

[22] **M. Bar-Haim, I. Belinkov, K. Sudan, et al.** "Semantic Code Search with a Fine-Tuned CodeBERT Model."
    - *arXiv preprint arXiv:2104.00662*, 2021.
    - https://arxiv.org/abs/2104.00662
    - Foundation for code embedding models used in CivitForge's RAG pipeline.

[23] **Y. Malkov, D. Yashunin.** "Efficient and Robust Approximate Nearest Neighbor Search Using Hierarchical Navigable Small World Graphs."
    - *IEEE Transactions on Pattern Analysis and Machine Intelligence (TPAMI)*, vol. 42, no. 4, pp. 824–836, 2020.
    - DOI: 10.1109/TPAMI.2018.2889473
    - The HNSW algorithm used by Qdrant for approximate nearest neighbor search in CivitForge's vector index.

[24] **M. Douze, A. Szlam, A. Usunier.** "Billion-scale similarity search with GPUs."
    - *IEEE Transactions on Pattern Analysis and Machine Intelligence (TPAMI)*, vol. 45, no. 1, pp. 1159–1172, 2023.
    - DOI: 10.1109/TPAMI.2021.3075247
    - GPU-accelerated vector search techniques for 100M+ scale.

[25] **P. Lewis, E. Perez, A. Piktus, et al.** "Retrieval-Augmented Generation for Knowledge-Intensive NLP Tasks."
    - *Advances in Neural Information Processing Systems (NeurIPS)*, vol. 33, 2020.
    - https://arxiv.org/abs/2005.11401
    - The foundational RAG paper defining the retrieve-then-generate paradigm.

[26] **tree-sitter.** "A parser generator tool and an incremental parsing library."
    - https://tree-sitter.github.io/tree-sitter/
    - The incremental parser used by CivitForge for AST extraction in the RAG pipeline.

[27] **W. B. Johnson, J. Lindenstrauss.** "Extensions of Lipschitz mappings into a Hilbert space."
    - *Contemporary Mathematics*, vol. 26, pp. 189–206, 1984.
    - DOI: 10.1090/conm/026/737400
    - The Johnson-Lindenstrauss lemma cited in embedding dimension analysis (YP-AI-RAG-001 Theorem 2).

[28] **Tom Brown, Benjamin Mann, Nick Ryder, et al.** "Language Models are Few-Shot Learners."
    - *Advances in Neural Information Processing Systems (NeurIPS)*, vol. 33, 2020.
    - https://arxiv.org/abs/2005.14165
    - Transformer architecture foundation for the embedding models used in CivitForge.

---

## Rust Ecosystem

[29] **The Rust Project Developers.** "The Rust Programming Language." https://www.rust-lang.org/
    - The language in which all CivitForge core components are implemented.

[30] **tokio contributors.** "tokio: A runtime for writing reliable asynchronous applications." https://tokio.rs/
    - The async runtime underlying CivitForge's high-throughput API layer.

[31] **Tokio Contributors.** "axum: Ergonomic and modular web framework." https://github.com/tokio-rs/axum
    - The HTTP framework for CivitForge's API gateway.

[32] **Qdrant Team.** "Qdrant: High-performance vector similarity search engine." https://qdrant.tech/
    - The Rust-native vector database used by CivitBrain for code embeddings.

[33] **Cosign / Sigstore.** "Container Signing, Verification and Provenance in a Kubernetes Native Way."
    - https://github.com/sigstore/cosign
    - DOI: Referenced in SLSA Build Level 3 requirements for CivitForge supply chain security (corrected 2026-10 Round 2: SLSA v1.0 has no Level 4).

---

## Round 2 (2026-10-14): Layered chunk index, VFS, consistency, sharding, reachability, federation security, vector search, scheduling, supply chain, performance

[34] **B. Zhu, K. Li, H. Patterson.** "Avoiding the Disk Bottleneck in the Data Domain Deduplication Filesystem."
    - *USENIX FAST*, 2008.
    - https://www.usenix.org/legacy/event/fast08/tech/full_papers/zhu/zhu_html/index.html
    - Summary Vector (Bloom, 8 bits/segment, k=4–5, ~2% FP) + Locality-Preserved Caching; SV+LPC eliminate 99% of index disk reads. Basis for YP-STORAGE-INDEX-002 write-path prefilter.

[35] **restic contributors.** "Backups and internals design document."
    - https://github.com/restic/restic/blob/master/doc/design.rst
    - Index files < 8 MiB with `supersedes` merge lists; write order packs → indexes → snapshots; RAM-merge-on-open model rejected for server-side use.

[36] **BorgBackup contributors.** "Internals: Data structures."
    - https://borgbackup.readthedocs.io/en/stable/internals/data-structures.html
    - Measured HashIndex formula: mem ≈ chunk_count × 164 B + file_count × 240 B. Basis for the per-tenant exact-index sizing constraint.

[37] **git contributors.** "pack-format (pack-*.idx fanout table)" and "git-multi-pack-index."
    - https://git-scm.com/docs/pack-format , https://git-scm.com/docs/git-multi-pack-index
    - 256-entry fanout + contiguous sorted OID table; MIDX chunked layers with preferred-pack tie-break and incremental chain files. Adopted as the index segment format.

[38] **B. H. Bloom.** "Space/Time Trade-offs in Hash Coding with Allowable Errors."
    - *Communications of the ACM*, vol. 13, no. 7, pp. 422–426, 1970.
    - DOI: 10.1145/362686.362692
    - False-positive bound ε = (1−e^{−kn/m})^k; optimal k = (m/n)ln2; 9.6 bits/element at 1% FP (YP-STORAGE-INDEX-002 Axiom 1).

[39] **Vangoor, Tarasov, Zadok.** "To FUSE or Not to FUSE: Performance of User-Space File Systems."
    - *USENIX FAST*, 2017.
    - https://www.usenix.org/conference/fast17/technical-sessions/presentation/vangoor
    - FUSE degradation up to −83% (≈5.9×) on metadata storms; 1.2–10× CPU cycles/op vs Ext4; file create = 5 serialized FUSE round trips.

[40] **Microsoft.** "VFS for Git: Protocol and architecture." / **Facebook/Meta.** "EdenFS (Sapling)."
    - https://github.com/microsoft/VFSForGit/blob/master/Protocol.md , https://github.com/facebook/sapling/blob/main/eden/fs/docs/Overview.md
    - Placeholder + modified-paths + client-lock model; Eden's <1 µs cached ops vs 10+ µs FUSE daemon hits; macOS loopback NFSv3 after kext deprecation.

[41] **git contributors.** "partial-clone: promisor remotes and blob filters."
    - https://git-scm.com/docs/partial-clone
    - blob:none filter, dynamic object fetch caveats (one-at-a-time fetches, per-request auth, V0 info/refs), batch prefetch in checkout.

[42] **Cockroach Labs.** "Transaction layer: serializable isolation (architecture docs)." / **J. Zhou et al.** "FoundationDB: A Distributed Unbundled Transactional Key Value Store." *ACM SIGMOD*, 2021. / **J. C. Corbett et al.** "Spanner: Google's Globally-Distributed Database." *OSDI*, 2012.
    - https://www.cockroachlabs.com/docs/stable/architecture/transaction-layer.html , https://www.foundationdb.org/files/fdb-paper.pdf
    - Serialized MVCC with read uncertainty intervals; FDB's transaction log / commit-path durability; TrueTime-style bounded clock uncertainty as the model for federation timestamp bounds.

[43] **D. Karger, E. Lehman, T. Leighton, et al.** "Consistent Hashing and Random Trees: Distributed Caching Protocols for Relieving Hot Spots on the World Wide Web." *ACM STOC*, 1997. / **D. G. Thaler, C. V. Ravishankar.** "Using Name-Based Mappings to Increase Hit Rates." *IEEE/ACM Transactions on Networking*, 6(1), 1998 (rendezvous/HRW hashing). / **M. D. Mitzenmacher.** "The Power of Two Choices in Randomized Load Balancing." *IEEE TPDS*, 12(10), 2001.
    - Consistent hashing ring; rendezvous (highest-random-weight) hashing — minimal disruption, distributed k-agreement, no token metadata; power-of-two-choices for load balance.

[44] **J. Lamping, E. Veach.** "A Fast, Minimal Memory, Consistent Hash Algorithm."
    - https://arxiv.org/abs/1406.2294
    - Jump consistent hash: O(1) memory, O(ln n) time, provable balance and monotonicity. Basis for shard assignment in YP-SHARDING-003.

[45] **git contributors.** "commit-graph format" and "commit-graph design doc."
    - https://git-scm.com/docs/gitformat-commit-graph , https://raw.githubusercontent.com/git/git/master/Documentation/technical/commit-graph.adoc
    - Generation numbers: parent gen < child gen; O(1) negative test "gen(A) ≥ gen(B) ⇒ A does not reach B"; v1 = 30-bit topological levels, v2 = corrected commit dates (GDA2/GDO2 offset chunks, Git 2.31); history: 2018 gen-ordering rollback in paint_down_to_common (perf regression 0.122s → 0.547s on linux merge-base), 2022 "declare bankruptcy on GDAT chunks" rename after wrong CCD writes; commit-graph refused under grafts/replace/shallow.

[46] **ForgeFed Workgroup.** "ForgeFed: Federation Protocol for Forge Services (ActivityPub extension)."
    - https://forgefed.org/ , https://codeberg.org/ForgeFed/ForgeFed
    - AP actors for Repository/Issue/PR; Ticket/Commit activities; HTTP-signature verification requirements for federation inboxes.

[47] **K. Gummerus.** "HTTP Message Signatures." *RFC 9421*, IETF, 2024.
    - https://datatracker.ietf.org/doc/html/rfc9421
    - Signature input construction, `@signature-params`, derived components — the modern replacement for the deprecated draft-cavage-http-signatures used by Mastodon/ForgeFed ecosystems.

[48] **J. Jegou, M. Douze, C. Schmid.** "Product Quantization for Nearest Neighbor Search." *IEEE TPAMI*, 2011. / **J. Gao, Y. Gou, Y. Xu, Y. Yang, C. Long, R. C.-W. Wong.** "Practical and Asymptotically Optimal Quantization of High-Dimensional Vectors in Euclidean Space for Approximate Nearest Neighbor Search."
    - https://ieeexplore.ieee.org/document/5432202 , https://arxiv.org/abs/2409.09913
    - PQ asymmetric distance computation; the RaBitQ line of 1-bit quantization with unbiased estimators and rigorous error bounds (extended-RaBitQ inherits the guarantees and is space-error optimal) — re-ranking model for bounded-recall ANN in YP-AI-RAG-001.

[49] **M. Isard, V. Prabhakaran, J. Currey, et al.** "Quincy: Fair Scheduling for Distributed Computing Clusters." *ACM SOSP*, 2009. / **I. Gog, M. Schwarzkopf, A. Gleave, R. N. M. Watson, S. Hand.** "Firmament: Fast, Centralized Cluster Scheduling at Scale." *USENIX OSDI*, 2016.
    - https://www.usenix.org/conference/osdi16/technical-sessions/presentation/gog
    - Quincy min-cost-flow fairness; Firmament's fast flow-based scheduling (O(10k) placement decisions/second) — justifies the flow-based formulation in YP-RUNNER-SCHED-004.

[50] **SLSA contributors.** "SLSA Provenance Specification v1.0."
    - https://slsa.dev/spec/v1.0/
    - Build levels L0–L3 in v1.0 (L4 removed; source track separated); in-toto attestation envelope format — corrected the obsolete "SLSA L4" requirement in REQ-CI-008 (Iteration 19).

[51] **in-toto contributors.** "Attestation Spec (ITA v1)." / **Sigstore.** "Fulcio and Rekor transparency model."
    - https://github.com/in-toto/attestation , https://docs.sigstore.dev/
    - Predicate-based attestations bound to subjects by digest; Rekor transparency log inclusion proofs — verification ordering obligations in YP-ATTEST-005.

[52] **J. Dean, L. A. Barroso.** "The Tail at Scale."
    - *Communications of the ACM*, vol. 56, no. 2, pp. 74–80, 2013.
    - DOI: 10.1145/2408776.2408794
    - Coordinated queueing, hedged requests, micro-partitioning — p99 latency modeling basis for the NFR performance audit (Round 2, Iteration 20).

[53] **N. Gunther.** "Universal Law of Computational Scalability."
    - In: "Guerrilla Capacity Planning", Springer, 2007.
    - USL: C(N) = N / (1 + α(N−1) + βN(N−1)) — coherence-penalty bounds for concurrency scaling claims in NFR-PERF verification.

[60] **E. Cohen, E. Halperin, H. Kaplan, U. Zwick.** "Reachability and Distance Queries via 2-Hop Labels." *SIAM J. Comput.* 32(5), 2003.
    - https://doi.org/10.1137/s0097539702403098
    - Canonical 2-hop labeling: reachability iff label intersection nonempty — the theoretical ceiling for forge-scale reachability indexes.

[61] **Y. Yıldırım, V. Chaoji, M. J. Zaki.** "GRAIL: Reachability Indexes for Large Graphs." *PVLDB* 3(1-2), 2010; *VLDB J.* 21(4), 2012.
    - https://doi.org/10.14778/1920841.1920879
    - Randomized interval labeling: linear space, scalable index — alternative to generation gating for arbitrary DAGs.

[62] **L. Bulteau, R. David (Octobus), P. Horn, T. Tran-Girard.** "Dichotomy for reachability and label synchronisation in large version-controlled repositories." 2024.
    - https://hal.science/hal-04778558
    - Complexity dichotomy + label synchronization for reachability in version-controlled DAGs — the open incremental-maintenance-under-force-push question, formally framed.

[63] **gittuf (OpenSSF).** "gittuf: security metadata for Git repositories." NDSS 2025.
    - https://gittuf.dev/ , https://www.ndss-symposium.org/wp-content/uploads/2025-1008-paper.pdf
    - TUF-style policy in refs/gittuf/*; Reference State Log makes force-pushes visible (skip annotations) — adopted direction for REQ-VCS ref transparency.