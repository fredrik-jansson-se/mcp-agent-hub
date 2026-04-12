# Implementation Plan: Wait Timeout and Mailbox Stats

**Branch**: `006-wait-timeout-stats` | **Date**: 2026-04-12 | **Spec**: [spec.md](spec.md)  
**Input**: Feature specification from `/specs/006-wait-timeout-stats/spec.md`

## Summary

Add an optional `timeout_seconds` parameter (1–300, default 30) to `wait_for_message` so it polls until messages arrive or the timeout elapses — matching the behaviour already present in `send_and_wait`. Add a new `get_stats` tool that returns a structured snapshot of unread mailbox depths per recipient and task counts per status, with a diagnostic advisory note.

## Technical Context

**Language/Version**: Rust 1.87+, edition 2024  
**Primary Dependencies**: rmcp 1.4.0, sqlx 0.8.6 (SQLite), tokio 1.51, schemars 1.0, serde/serde_json, anyhow 1  
**Storage**: SQLite via `DATABASE_URL`; no new migrations required (uses existing `messages.read` column from migration 0006, and `tasks.status` from migration 0005)  
**Testing**: `cargo test` (in-memory SQLite, tokio async tests)  
**Target Platform**: Linux server  
**Project Type**: MCP server (library + binary)  
**Performance Goals**: Poll interval 250 ms (matching `send_and_wait`); `get_stats` is a single two-query snapshot  
**Constraints**: `timeout_seconds` range 1–300 (matching `send_and_wait`); default 30 s to preserve backwards compatibility  
**Scale/Scope**: Single-instance; no schema changes

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-checked after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. MCP Protocol Compliance | PASS | Both tools declare JSON Schema via `#[derive(JsonSchema)]`; errors use `CallToolResult::error` |
| II. Async-First Design | PASS | Polling loop uses `tokio::time::timeout` + `tokio::time::sleep`; no blocking I/O |
| III. Durable SQLite Persistence | PASS | No schema changes; reads existing `messages` and `tasks` tables |
| IV. Input Validation & Error Safety | PASS | `timeout_seconds` validated at tool boundary (0 or >300 → error); no unwrap in hot path |
| V. Simplicity & Minimal Scope | PASS | No new crates; reuses existing poll pattern from `send_and_wait`; `get_stats` is read-only |

## Project Structure

### Documentation (this feature)

```text
specs/006-wait-timeout-stats/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output
└── tasks.md             # Phase 2 output (/speckit.tasks)
```

### Source Code (repository root)

```text
src/
├── lib.rs               # ReceiveMessagesParams + wait_for_message modified; get_stats + GetStatsResponse added
└── (no other files changed)

tests/
└── integration_test.rs  # New test cases for timeout behaviour and get_stats
```

**Structure Decision**: Single project — all changes are in `src/lib.rs` and `tests/integration_test.rs`. No new files, no new migrations, no new crates.

## Complexity Tracking

No constitution violations.
