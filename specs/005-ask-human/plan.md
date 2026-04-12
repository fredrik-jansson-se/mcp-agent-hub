# Implementation Plan: Ask Human

**Branch**: `005-ask-human` | **Date**: 2026-04-12 | **Spec**: [spec.md](./spec.md)
**Input**: Feature specification from `/specs/005-ask-human/spec.md`

## Summary

Add an `ask_human` MCP tool that allows agents to submit a text question and block until a human provides an answer via a new web page. The server stores pending questions in SQLite (survive restarts), tracks answered/timed-out questions in memory for the process lifetime, and pushes live updates to the browser via Server-Sent Events (SSE). Questions time out after a configurable duration (default 10 minutes), unblocking the agent with a timeout error.

## Technical Context

**Language/Version**: Rust 1.87+, edition 2024
**Primary Dependencies**: rmcp 1.4.0, axum 0.8, tokio 1.51, sqlx 0.8.6 (SQLite), schemars 1.0, serde/serde_json, uuid 1, anyhow 1, tokio-stream (add, for SSE BroadcastStream wrapper)
**Storage**: SQLite via `DATABASE_URL`; new migration `migrations/0007_create_questions.sql`
**Testing**: `cargo test && cargo clippy`
**Target Platform**: Linux server (local network)
**Project Type**: web-service (MCP server + axum HTTP)
**Performance Goals**: N/A (low-concurrency, human-in-the-loop)
**Constraints**: Pending questions survive restarts; agents unblocked within 5 s of timeout expiry (SC-006)
**Scale/Scope**: Single human operator; trusted local network; no auth

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. MCP Protocol Compliance | ✅ PASS | `ask_human` will declare JSON Schema via `schemars`; result uses `CallToolResult` envelope |
| II. Async-First Design | ✅ PASS | Blocking wait uses `tokio::time::timeout` + oneshot channel; SSE stream is async; no `std::thread::sleep` |
| III. Durable SQLite Persistence | ✅ PASS | Pending questions persisted via new migration; answered/timed-out cleared from SQLite on startup |
| IV. Input Validation & Error Safety | ✅ PASS | Empty question rejected at tool boundary before DB interaction |
| V. Simplicity & Minimal Scope | ✅ PASS | SSE and in-memory state justified by FR-009 and FR-011; only adds `tokio-stream` dependency |

No violations. Complexity tracking table not required.

## Project Structure

### Documentation (this feature)

```text
specs/005-ask-human/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output
│   ├── ask_human_tool.md
│   └── http_api.md
└── tasks.md             # Phase 2 output (/speckit.tasks)
```

### Source Code (repository root)

```text
src/
├── lib.rs               # MailboxServer (add ask_human tool + AskHumanState)
├── ask_human.rs         # AskHumanState, HTTP handlers, SSE, HTML page
└── protocol_guide.rs    # Unchanged

migrations/
└── 0007_create_questions.sql   # New: questions table
```

**Structure Decision**: Single-project layout (existing). The `ask_human` logic is extracted into its own module (`ask_human.rs`) to keep `lib.rs` focused on MCP tool dispatch. The axum router is extended with `/`, `/api/questions`, `/api/questions/{id}/answer`, and `/api/questions/events` routes.
