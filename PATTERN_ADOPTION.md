# PATTERN_ADOPTION

CivitForge's declared relationship to the WyattAu pattern canon
(`pattern-standards`, references/catalog.md). Machine-checked by
`pattern-standards/scripts/adoption-check.py`.

| Pattern | Status | Evidence |
|---|---|---|
| P72 | partial | crates/civit-shared/src/error.rs:7 (one `ApiError` envelope with a closed `ApiErrorCode` registry mapped to HTTP status), consumed across crates/civit-core/src/api; trace ID and retry semantics are not yet in the envelope |
