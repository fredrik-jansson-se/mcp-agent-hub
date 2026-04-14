# Implementation Plan: List Tasks by Status

**Branch**: `008-list-tasks` | **Date**: 2026-04-13 | **Spec**: specs/008-list-tasks/spec.md  
**Input**: Feature specification from `/specs/008-list-tasks/spec.md`

## Summary

Add a `list_tasks` MCP tool to `MailboxServer` that accepts an optional `status` filter and returns matching task rows from the existing `tasks` table, ordered by `created_at` descending. No new migrations, no new entities, no new dependencies — the feature is a single new tool method plus a params struct in `src/lib.rs`.

## Technical Context

**Language/Version**: Rust 1.87+, edition 2024  
**Primary Dependencies**: rmcp 1.4.0, sqlx 0.8.6 (SQLite), tokio 1.51, schemars 1.0, serde/serde_json, anyhow 1  
**Storage**: SQLite via `DATABASE_URL`; `tasks` table already exists (migration `0005_create_tasks.sql`), no new migrations required  
**Testing**: `cargo test && cargo clippy`  
**Target Platform**: Linux server (Docker)  
**Project Type**: MCP server (web-service)  
**Performance Goals**: Empty-list response under 500ms (SC-002)  
**Constraints**: Exact lowercase status match; no pagination in v1; valid statuses: `pending`, `in-progress`, `completed`, `failed`  
**Scale/Scope**: Hub deployment; task counts small enough to return without pagination

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Notes |
|-----------|-------|-------|
| I. MCP Protocol Compliance | ✅ PASS | `ListTasksParams` derives `JsonSchema`; errors returned via `CallToolResult::error()` |
| II. Async-First Design | ✅ PASS | SQL query uses `.await`; no blocking operations |
| III. Durable SQLite Persistence | ✅ PASS | Reads from existing `tasks` table via `sqlx`; no new migrations |
| IV. Input Validation & Error Safety | ✅ PASS | Status validated at tool boundary before DB; empty string and unknown values return structured error |
| V. Simplicity & Minimal Scope | ✅ PASS | Zero new crate dependencies; feature is a single method + params struct |

No violations. No complexity justification required.

## Project Structure

### Documentation (this feature)

```text
specs/008-list-tasks/
├── plan.md              # This file
├── data-model.md        # Phase 1 output — entity reference (Task already exists)
├── contracts/           # Phase 1 output — MCP tool contract for list_tasks
│   └── list_tasks.md
├── quickstart.md        # Phase 1 output — manual test scenarios
└── tasks.md             # Phase 2 output (/speckit.tasks command)
```

### Source Code (repository root)

```text
src/
├── lib.rs               # Add ListTasksParams struct + list_tasks tool method
├── protocol_guide.rs    # Already references list_tasks; no update needed
└── ...

migrations/              # No new migration required
```

**Structure Decision**: Single project (Option 1). All changes land in `src/lib.rs`. The `tasks` table already has the required `idx_tasks_status` index (created in `0005_create_tasks.sql`).
