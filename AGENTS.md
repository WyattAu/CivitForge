# AGENTS.md: CivitForge

<!-- gen-agents-md v1 managed: begin (regenerate with scripts/gen-agents-md.py) -->
Generated 2026-12-09 from engineering-standards/estate.yml.

**What this is**: Federated forge.

| Registry | |
|---|---|
| area | app |
| status | core |
| crates.io | none published |
| site | <https://civitforge.wyattau.com/> |
| docs tier | a |

**Canon**: validation ladder and invariants live in engineering-standards/
AGENTS.md; fleet rules in ~/.config/opencode/instructions/; key pattern
in the estate-keys skill. Dogfood before writing: `gh search code --owner WyattAu`.
<!-- gen-agents-md v1 managed: end -->

<!-- hand-authored: preserved on regeneration -->
## Where the truth lives

| Question | Answer |
| --- | --- |
| Build and test entry | `Makefile` |
| Requirements and oracles | `requirements.md` |
| Architecture map | `architecture.md` |
| Crate layout | `crates` |
| Decisions and design notes | `docs` |
| CI workflows | `.github/workflows` |
| Release history | `CHANGELOG.md` |
| LLM contract | `llms.txt` |
| Dependency manifest | `Cargo.toml` |

## Hard rules

- (repo-specific rules; what would break if an agent ignored them?)

## Known traps

- (lessons that cost real debugging time)
<!-- end hand-authored -->
