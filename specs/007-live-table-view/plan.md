# Implementation Plan: Live Data Table View

**Branch**: `007-live-table-view` | **Date**: 2026-04-13 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `/specs/007-live-table-view/spec.md`

## Summary

Add a live-updating data table section at the bottom of the `/` web page. Five read-only JSON
endpoints (`/api/data/{agents,messages,kv,tasks,questions}`) return the 50 most-recent rows per
table. Client-side JavaScript polls all five endpoints every 5 seconds and renders them as HTML
tables, with truncation, empty-state messaging, and a connection status indicator. No new crate
dependencies and no database migrations are required.

## Technical Context

**Language/Version**: Rust 1.87+, edition 2024  
**Primary Dependencies**: rmcp 1.4.0, axum 0.8, sqlx 0.8.6 (SQLite), tokio 1.51,
serde/serde_json, anyhow 1, tracing/tracing-subscriber — **no new crates needed**  
**Storage**: SQLite via `DATABASE_URL`; all five required tables already exist (agents, messages,
kv_store, tasks, questions) — **no new migrations**  
**Testing**: `cargo test`  
**Target Platform**: Linux server  
**Project Type**: web-service (MCP over HTTP + axum web UI)  
**Performance Goals**: 5 s poll interval; ≤50 rows per table — trivially achievable with SQLite  
**Constraints**: No auth, no pagination beyond 50-row cap, read-only endpoints, single-column
layout  
**Scale/Scope**: Operational monitoring dashboard for internal network use

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. MCP Protocol Compliance | ✅ Pass | No new MCP tools; HTTP-only addition |
| II. Async-First Design | ✅ Pass | New handlers are `async fn`; polling is client-side (no blocking) |
| III. Durable SQLite Persistence | ✅ Pass | Read-only queries; no schema changes |
| IV. Input Validation & Error Safety | ✅ Pass | No user input on new GET endpoints; errors returned as JSON |
| V. Simplicity & Minimal Scope | ✅ Pass | No new crates; 5 handler functions + HTML update |

**Post-Phase-1 re-check**: Passes. Design stays within existing `AskHumanState` state boundary;
no new layers, middleware, or abstractions introduced.

## Project Structure

### Documentation (this feature)

```text
specs/007-live-table-view/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/
│   └── http-api.md      # Phase 1 output — new /api/data/* endpoints
└── tasks.md             # Phase 2 output (/speckit.tasks command)
```

### Source Code (repository root)

```text
src/
├── lib.rs               # run(): add 5 new routes under /api/data/*
├── ask_human.rs         # 5 new handler functions + new Row types for DB queries
├── ask_human.html       # Add CSS + HTML section + JS polling for data tables
├── main.rs              # unchanged
└── protocol_guide.rs    # unchanged

tests/                   # existing integration tests; no new test files for this feature
migrations/              # no new migrations
```

**Structure Decision**: Single-project layout (existing). All changes are additive to existing
files; no new source files needed.

## Complexity Tracking

> No constitution violations — table omitted.
