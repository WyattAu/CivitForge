#![forbid(unsafe_code)]

pub mod archive;
pub mod blame;
pub mod diff;
pub mod generation;
pub mod graph;
pub mod operations;
pub mod tree;

pub use archive::{ArchiveFormat, ArchiveResult, generate_archive};
pub use blame::{BlameLine, BlameResult, git_blame};
pub use diff::{DiffEntry, DiffResult, generate_diff};
pub use graph::{CommitGraph, CommitGraphEdge, CommitGraphNode, GraphBranchInfo};
pub use operations::{CloneResult, CommitInfo, GitService, MergeResult, MergeStrategy};
pub use tree::{BlobResult, LanguageStats, TreeEntry, language_stats, read_blob, read_tree};
