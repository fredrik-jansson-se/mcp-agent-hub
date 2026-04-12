# Implementation Plan: Thread ID, Send-and-Wait & Agent Registry

**Branch**: `002-thread-send-wait` | **Date**: 2026-04-12 | **Spec**: [spec.md](spec.md)  
**Input**: Feature specification from `/specs/002-thread-send-wait/spec.md`

## Summary

Add `thread_id` support to `send_message` and `receive_messages`, a new
`send_and_wait` blocking-poll tool, an agent registry (`register_agent`,
`list_agents`), and a `broadcast` tool. All changes target the existing SQLite
backend and `rmcp`-based MCP server in `src/main.rs`, with two new database
migrations and no additional crate dependencies.

## Technical Context

**Language/Version**: Rust 1.87+, edition 2024  
**Primary Dependencies**: rmcp 1.4.0, sqlx 0.8.6 (SQLite), tokio 1.51 (features = ["full"]), axum 0.8, schemars 1.0, serde/serde_json, uuid 1, anyhow 1, tracing/tracing-subscriber  
**Storage**: SQLite via `DATABASE_URL` env var; migrations in `migrations/`  
**Testing**: `cargo test` (integration tests against a real SQLite in-memory or temp-file DB)  
**Target Platform**: Linux server (single process, HTTP MCP endpoint)  
**Project Type**: MCP server (web-service)  
**Performance Goals**: `send_and_wait` returns within 500 ms of reply arriving; broadcast to 10 agents stores all messages within 1 second  
**Constraints**: `timeout_seconds` max 300; polling interval 250 ms; no blocking I/O in async tasks  
**Scale/Scope**: Infrastructure utility; single-process; no pagination needed

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-checked after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. MCP Protocol Compliance | ✅ PASS | All new tools expose JSON Schema via `#[derive(JsonSchema)]`; errors use `CallToolResult::error` |
| II. Async-First Design | ✅ PASS | `send_and_wait` uses `tokio::time::sleep` + `tokio::time::timeout`; no blocking sleep |
| III. Durable SQLite Persistence | ✅ PASS | Two new `sqlx migrate` files; `CREATE TABLE IF NOT EXISTS` for agents table |
| IV. Input Validation & Error Safety | ✅ PASS | All validation at tool handler boundary before any DB call |
| V. Simplicity & Minimal Scope | ✅ PASS | No new crate dependencies; no features beyond spec |

**Post-Phase-1 re-check**: All principles still pass. `DELETE … RETURNING` is
standard SQLite ≥ 3.35.0 (shipped 2021; well within any modern Linux distro).

## Project Structure

### Documentation (this feature)

```text
specs/002-thread-send-wait/
├── plan.md          ← this file
├── research.md      ← Phase 0 output
├── data-model.md    ← Phase 1 output
├── quickstart.md    ← Phase 1 output
├── contracts/
│   └── mcp-tools.md ← Phase 1 output
└── tasks.md         ← Phase 2 output (/speckit.tasks — not yet created)
```

### Source Code (repository root)

```text
migrations/
├── 0001_create_messages.sql   (existing)
├── 0002_add_thread_id.sql     (NEW — ALTER TABLE messages ADD COLUMN thread_id)
└── 0003_create_agents.sql     (NEW — CREATE TABLE agents)

src/
└── main.rs                    (all changes here; single-file server)

tests/
└── integration_test.rs        (NEW — integration tests for all new tools)
```

**Structure Decision**: Single-project layout. All server logic remains in
`src/main.rs`; no module split is warranted for this scope. Tests go in
`tests/integration_test.rs` against a temporary SQLite file.

## Complexity Tracking

No constitution violations — no complexity justification required.
