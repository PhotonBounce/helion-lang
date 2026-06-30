# Plan: Helion Standard Library Design

## Stage 1 — Design & Implement Core Modules (parallel)
- Load skill: none (custom orchestration)
- Sub-agents: write each .hel module independently
- Output: `stdlib/core.hel`, `stdlib/collections.hel`, `stdlib/io.hel`, `stdlib/net.hel`, `stdlib/ai.hel`, `stdlib/concurrent.hel`

## Stage 2 — Documentation
- Write `docs/stdlib.md` covering all modules, design rationale, and usage examples

## Stage 3 — Validation & Commit
- Verify syntax against SPEC.md
- Ensure all Helion unique features are demonstrated
- Commit with specified message

## Design Principles for Each Module
1. **Borrowed-by-default** — arguments are `&T` implicitly, explicit `&mut` and `^T` where needed
2. **Linear capabilities** — resource handles use `Cap<T>` or linear structs
3. **Effect annotations** — all I/O/net/AI functions declare their effects
4. **Refinement types** — length-indexed vectors, positive indices, non-empty guarantees
5. **QTT multiplicities** — phantom data uses `0`, capabilities use `1`
6. **AI primitives** — `by` operator, `intent` declarations, semantic search
7. **CRDT types** — distributed collections with merge semantics
8. **Actor model** — networking built on actor primitives
