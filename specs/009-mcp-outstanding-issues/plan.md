# Implementation Plan: MCP Outstanding Issues — Bug Fixes and Feature Gaps

**Branch**: `009-mcp-outstanding-issues` | **Date**: 2026-04-14 | **Spec**: `specs/009-mcp-outstanding-issues/spec.md`
**Input**: Feature specification from `/specs/009-mcp-outstanding-issues/spec.md`

## Summary

Five independent bug fixes and feature gaps in the MCP message-bus server: (1) correct the `set_shared_value` tool registration name typo, (2) extend `get_history` with `thread_id` and `role` filter parameters, (3) add capability-scoped task claiming, (4) add `deregister_agent` tool and `last_seen` timestamp, (5) add `get_task` single-task lookup. All changes are in `src/lib.rs` with two new SQLite migrations; no new crates are required.

## Technical Context

**Language/Version**: Rust 1.87+, edition 2024  
**Primary Dependencies**: rmcp 1.4.0, sqlx 0.8.6 (SQLite), tokio 1.51, axum 0.8, schemars 1.0, serde/serde_json, uuid 1, anyhow 1  
**Storage**: SQLite via `DATABASE_URL`; migrations in `migrations/`  
**Testing**: `cargo test && cargo clippy`  
**Target Platform**: Linux server  
**Project Type**: MCP server / web-service  
**Performance Goals**: Low-scale multi-agent coordination; no specific throughput requirements  
**Constraints**: No new crate dependencies; backward-compatible changes where possible  
**Scale/Scope**: Single-server, in-process agent hub; SQLite is sufficient

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. MCP Protocol Compliance | ✅ PASS | All five changes stay within the rmcp tool/handler pattern; every tool already uses `CallToolResult::error` for validation failures |
| II. Async-First Design | ✅ PASS | All new tool methods follow the existing `async fn` + `sqlx` async query pattern; no blocking calls introduced |
| III. Durable SQLite Persistence | ✅ PASS | Two new migrations (tasks.required_capabilities, agents.last_seen) follow CREATE/ALTER pattern; fail-fast behaviour is unchanged |
| IV. Input Validation & Error Safety | ✅ PASS | Each new/modified tool validates empty inputs at the tool boundary and returns `CallToolResult::error`; no unwraps on user input |
| V. Simplicity & Minimal Scope | ✅ PASS | No new crates; no speculative features; changes are surgically scoped to each user story |

## Project Structure

### Documentation (this feature)

```text
specs/009-mcp-outstanding-issues/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output
└── tasks.md             # Phase 2 output (/speckit-tasks command)
```

### Source Code (repository root)

```text
src/
├── lib.rs               # All tool implementations (single-file pattern; extend in-place)
├── main.rs
├── protocol_guide.rs    # Protocol guide text — update for US2, US3, US4, US5
├── ask_human.rs
└── ask_human.html

migrations/
├── 0001_create_messages.sql
├── 0002_add_thread_id.sql
├── 0003_create_agents.sql
├── 0004_create_kv_store.sql
├── 0005_create_tasks.sql
├── 0006_add_read_column.sql
├── 0007_create_questions.sql
├── 0008_add_required_capabilities.sql   # NEW — US3
└── 0009_add_agent_last_seen.sql         # NEW — US4
```

**Structure Decision**: Single-project; all changes are in `src/lib.rs` following the established in-place extension pattern. Two new migration files are required for schema changes.

## Complexity Tracking

> No Constitution violations requiring justification.
