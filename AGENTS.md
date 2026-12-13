# AGENTS.md: estate-engine-core

<!-- gen-agents-md v1 managed: begin (regenerate with scripts/gen-agents-md.py) -->
Generated 2026-12-13 from engineering-standards/estate.yml.

**What this is**: the IO engine contract (trait, tokens, buffer pool, IO vectors).

| Registry | |
|---|---|
| area | conc |
| status | draft |
| crates.io | unpublished |
| docs tier | k |

**Canon**: validation ladder and invariants live in engineering-standards/
AGENTS.md; fleet rules in ~/.config/opencode/instructions/; key pattern
in the estate-keys skill. Dogfood before writing: `gh search code --owner WyattAu`.
<!-- gen-agents-md v1 managed: end -->

<!-- hand-authored: preserved on regeneration -->
## Hard rules

- No syscalls, no unsafe: implementations belong to engine crates.
- The contract is the portability edge: a new method needs a default (or a
  documented reason why every engine must implement it).

## Known traps

- `IoVec` holds a raw pointer: it is a contract type, not an owner.
<!-- end hand-authored -->
