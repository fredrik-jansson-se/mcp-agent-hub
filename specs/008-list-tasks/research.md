# Research: List Tasks by Status

**Feature Branch**: `008-list-tasks`  
**Date**: 2026-04-13  
**Status**: Complete — no unknowns

## Summary

This feature introduces no new technology. All decisions below are derived from the existing codebase and constitution.

---

## Decision: SQL query strategy for optional status filter

**Decision**: Use two separate `sqlx::query_as!` queries — one for the filtered case (`WHERE status = ?`) and one for the unfiltered case — rather than building a dynamic query string.

**Rationale**: `sqlx::query_as!` provides compile-time query verification and type-safe mapping. The macro cannot accept a dynamically-built query string, so two static queries are the idiomatic approach. The branching is minimal and readable.

**Alternatives considered**:
- `sqlx::query_as` (runtime, no compile-time check): Rejected — the project consistently uses the macro form for safety.
- Dynamic SQL via string concatenation: Rejected — constitution principle IV prohibits patterns that could introduce injection vectors, even with bound parameters, when a safer pattern is available.

---

## Decision: Status validation approach

**Decision**: Validate the `status` field at the tool boundary using a match against the four known values (`pending`, `in-progress`, `completed`, `failed`). Return `CallToolResult::error(...)` immediately for any unrecognized value, including empty string.

**Rationale**: The database has a `CHECK` constraint on `status`, so invalid values would fail at the DB level anyway. But constitution principle IV requires validation at the tool boundary, not deep in storage. An early return also avoids an unnecessary round-trip to the database.

**Alternatives considered**:
- Rely on DB CHECK constraint: Rejected — constitution principle IV requires boundary validation.
- Use a Rust enum with serde deserialization: Viable, but would require custom error messages in schemars output. String validation at the boundary is simpler and consistent with how other tools in this codebase validate inputs.

---

## Decision: No new migrations

**Decision**: No migration required. The `tasks` table schema (with `idx_tasks_status` index) already covers all columns needed by `list_tasks`.

**Rationale**: `data-model.md` confirms the `Task` entity is fully defined. The `created_at DESC` ordering uses the existing column with no additional index needed.

---

## NEEDS CLARIFICATION: None

All items resolved. Ready for Phase 1 design.
