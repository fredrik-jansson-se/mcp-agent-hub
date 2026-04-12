# Implementation Plan: Agent History, Key-Value Store, and Task Management

**Branch**: `003-agent-history-kv-tasks` | **Date**: 2026-04-12 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `/specs/003-agent-history-kv-tasks/spec.md`

## Summary

Extend the MCP mailbox server with three new capability groups: (1) `get_history` — returns all messages sent or received by an agent; (2) `get_value` / `set_value` — a global JSON key-value store shared across all agents; (3) `create_task`, `take_task`, `complete_task`, `fail_task`, `requeue_task` — a full task lifecycle with atomic assignment. All features are added as MCP tools in `src/lib.rs`, backed by two new SQLite migration files.

## Technical Context

**Language/Version**: Rust 1.87+ (edition 2024)
**Primary Dependencies**: rmcp 1.4.0, sqlx 0.8.6 (SQLite), tokio 1.51, axum 0.8, schemars 1.0, serde/serde_json, uuid 1, anyhow 1, tracing/tracing-subscriber
**Storage**: SQLite via `DATABASE_URL`; new tables added via `migrations/0004_create_kv_store.sql` and `migrations/0005_create_tasks.sql`
**Testing**: `cargo test && cargo clippy`
**Target Platform**: Linux server
**Project Type**: MCP server (web-service)
**Performance Goals**: Correctness over throughput; no concurrent task double-assignment
**Constraints**: Atomic task claiming (concurrent agents); KV values expected under a few kilobytes; no pagination on `get_history`
**Scale/Scope**: Small multi-agent deployments; indefinite message/task persistence

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. MCP Protocol Compliance | PASS | All 7 new tools will declare JSON Schema via `schemars`, return `CallToolResult` error envelope — no panics |
| II. Async-First Design | PASS | All DB queries use `sqlx` async; no blocking I/O inside async tasks |
| III. Durable SQLite Persistence | PASS | Two new migration files; `sqlx::migrate!()` already called on startup (fail-fast already in place) |
| IV. Input Validation & Error Safety | PASS | All required fields validated at tool boundary before any DB interaction |
| V. Simplicity & Minimal Scope | PASS | No new crate dependencies required; no pagination (per spec assumptions); no direct task assignment |

**Result**: All gates PASS. Proceeding to Phase 0.

## Project Structure

### Documentation (this feature)

```text
specs/003-agent-history-kv-tasks/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output
│   └── tools.md
└── tasks.md             # Phase 2 output (/speckit.tasks command)
```

### Source Code (repository root)

```text
src/
├── lib.rs               # All new tools added here (existing pattern)
└── main.rs

migrations/
├── 0001_create_messages.sql
├── 0002_add_thread_id.sql
├── 0003_create_agents.sql
├── 0004_create_kv_store.sql   # NEW
└── 0005_create_tasks.sql      # NEW

tests/
└── (integration tests for new tools)
```

**Structure Decision**: Single-project layout matching the existing codebase. All new tool implementations go directly into `src/lib.rs` alongside existing tools. New migrations follow the existing numbered sequence.

## Complexity Tracking

> No constitution violations — table omitted.
