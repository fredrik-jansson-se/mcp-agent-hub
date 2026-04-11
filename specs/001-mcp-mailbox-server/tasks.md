---
description: "Task list for MCP Mailbox Server implementation"
---

# Tasks: MCP Mailbox Server

**Input**: Design documents from `/specs/001-mcp-mailbox-server/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/mcp-tools.md, quickstart.md

**Organization**: Tasks are grouped by user story to enable independent implementation and testing.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1 = send_message, US2 = receive_messages)
- All implementation targets `src/main.rs` (single-file project per plan.md)

---

## Phase 1: Setup

**Purpose**: Project initialization — get a compiling binary skeleton before any feature work.

- [X] T001 Configure Cargo.toml with all required dependencies: rmcp 1.4.0 (server, macros, transport-streamable-http-server), axum 0.8, tokio 1.51 (full), tokio-util 0.7, sqlx 0.8.6 (postgres, runtime-tokio, tls-native-tls, uuid, chrono), uuid 1 (v4), chrono 0.4, serde 1 (derive), serde_json 1, schemars 1.0, anyhow 1 in Cargo.toml

**Checkpoint**: `cargo build` compiles with all dependencies resolved.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Server skeleton and database layer that MUST be complete before any tool can be implemented.

**⚠️ CRITICAL**: Both user story phases depend on this phase completing successfully.

- [X] T00 Add all use/extern imports at top of src/main.rs (rmcp types, axum, sqlx::PgPool, uuid::Uuid, chrono::DateTime, serde, anyhow, std::process)
- [X] T00 Define `Message` struct with `#[derive(Debug, serde::Serialize, sqlx::FromRow)]` and fields `id: uuid::Uuid`, `sender: String`, `content: String`, `sent_at: chrono::DateTime<chrono::Utc>` in src/main.rs
- [X] T00 Implement `async fn init_db(pool: &PgPool) -> anyhow::Result<()>` that runs `CREATE SCHEMA IF NOT EXISTS mcpmailbox`, `CREATE TABLE IF NOT EXISTS mcpmailbox.messages (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), sender TEXT NOT NULL, receiver TEXT NOT NULL, content TEXT NOT NULL, sent_at TIMESTAMPTZ NOT NULL DEFAULT now())`, and `CREATE INDEX IF NOT EXISTS idx_mcpmailbox_messages_receiver ON mcpmailbox.messages (receiver)` via `sqlx::query` in src/main.rs
- [X] T00 Define `MailboxServer` struct with fields `pool: sqlx::PgPool` and `tool_router: rmcp::handler::server::tool::ToolRouter<Self>` in src/main.rs
- [X] T00 Implement `#[tokio::main] async fn main()` that reads `DATABASE_URL` from env (exit 1 if missing), calls `PgPool::connect` with fail-fast (`eprintln!` + `process::exit(1)` on error), calls `init_db` with fail-fast, constructs `StreamableHttpService` with `move || Ok(MailboxServer::new(pool.clone()))`, mounts at `/mcp` via `axum::Router::new().nest_service`, binds `TcpListener` on `0.0.0.0:8080`, and calls `axum::serve` in src/main.rs

**Checkpoint**: Server compiles and starts; connects to DB and auto-creates schema on startup; exits non-zero if `DATABASE_URL` is unset or DB is unreachable.

---

## Phase 3: User Story 1 — `send_message` Tool (Priority: P1) 🎯 MVP

**Goal**: An MCP client can call `send_message` with sender/receiver/content and have the message persisted to `mcpmailbox.messages`.

**Independent Test**: Start server, call `send_message` tool with valid args → receive `"Message sent"`; call with empty sender → receive tool error; query DB directly to confirm row inserted.

### Implementation for User Story 1

- [X] T00 [US1] Define `SendMessageParams` struct with `#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]` and fields `sender: String`, `receiver: String`, `content: String` in src/main.rs
- [X] T00 [US1] Open the `#[tool_router]` impl block on `MailboxServer`; add `fn new(pool: PgPool) -> Self` that stores the pool and calls `Self::tool_router()` in src/main.rs
- [X] T00 [US1] Implement `send_message` as a `#[tool]` async method on `MailboxServer` taking `Parameters<SendMessageParams>`: validate all three fields non-empty (return `CallToolResult::error` if any is empty), execute `INSERT INTO mcpmailbox.messages (sender, receiver, content) VALUES ($1, $2, $3)` via `sqlx::query`, return `CallToolResult::success(vec![Content::text("Message sent")])` on success or `CallToolResult::error(vec![Content::text(&e.to_string())])` on DB error in src/main.rs

**Checkpoint**: User Story 1 fully functional — `send_message` stores messages and rejects empty inputs.

---

## Phase 4: User Story 2 — `receive_messages` Tool (Priority: P2)

**Goal**: An MCP client can call `receive_messages` with a receiver name and get back a JSON array of all messages sent to that mailbox, oldest-first; empty mailbox returns `[]`.

**Independent Test**: Call `receive_messages` for a receiver with known messages → JSON array ordered by `sent_at` ASC with correct fields; call for unknown receiver → `[]`; call with empty receiver → tool error.

### Implementation for User Story 2

- [X] T01 [US2] Define `ReceiveMessagesParams` struct with `#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]` and field `receiver: String` in src/main.rs
- [X] T01 [US2] Implement `receive_messages` as a `#[tool]` async method on `MailboxServer` taking `Parameters<ReceiveMessagesParams>`: validate receiver non-empty (return `CallToolResult::error` with `"receiver must be non-empty"` if empty), execute `SELECT id, sender, content, sent_at FROM mcpmailbox.messages WHERE receiver = $1 ORDER BY sent_at ASC` via `sqlx::query_as::<_, Message>`, serialize result with `serde_json::to_string`, return `CallToolResult::success(vec![Content::text(&json)])` on success or `CallToolResult::error(vec![Content::text(&e.to_string())])` on DB/serialization error in src/main.rs
- [X] T01 [US2] Add `#[tool_handler]` impl block for `ServerHandler` on `MailboxServer` with `get_info()` returning `ServerInfo` with name `"mcp-mailbox"` and version `"0.1.0"` in src/main.rs

**Checkpoint**: Both user stories functional — full send/receive cycle works end-to-end; empty mailbox returns `[]`.

---

## Phase 5: Polish & Cross-Cutting Concerns

**Purpose**: Code quality and validation pass.

- [X] T01 Run `cargo clippy` and fix all warnings in src/main.rs and Cargo.toml
- [X] T01 Validate against quickstart.md scenarios: build release binary, start with valid `DATABASE_URL`, send a message as "alice" to "bob", receive messages for "bob" (confirm message appears), receive messages for an unknown receiver (confirm `[]`), send with empty sender (confirm tool error)

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies — start immediately
- **Foundational (Phase 2)**: Depends on Phase 1 — BLOCKS both user stories
- **US1 (Phase 3)**: Depends on Phase 2 — implement send_message
- **US2 (Phase 4)**: Depends on Phase 3 (shares same `#[tool_router]` impl block) — add receive_messages
- **Polish (Phase 5)**: Depends on Phases 3 and 4

### Within Each Phase

- T002 → T003 → T004 → T005 → T006 (all sequential, single file)
- T007 → T008 → T009 (US1 sequential, same impl block)
- T010 → T011 → T012 (US2 sequential, same impl block)

### Parallel Opportunities

Since this is a single-file project (`src/main.rs`), most tasks are sequential to avoid merge conflicts. True parallelism is limited to conceptually independent read/research steps. No `[P]` markers apply to implementation tasks in this single-file project.

---

## Parallel Example: N/A for single-file project

All implementation tasks write to `src/main.rs`. Sequential execution is required to avoid conflicts. Work through phases in order: Setup → Foundational → US1 → US2 → Polish.

---

## Implementation Strategy

### MVP (User Story 1 Only)

1. Complete Phase 1: Setup (Cargo.toml)
2. Complete Phase 2: Foundational (server skeleton + DB init)
3. Complete Phase 3: User Story 1 (send_message)
4. **STOP and VALIDATE**: Confirm send_message stores messages correctly
5. Continue to Phase 4 if ready

### Incremental Delivery

1. Phase 1 + Phase 2 → Server boots, connects to DB, auto-creates schema
2. Phase 3 → `send_message` works → MVP demo possible
3. Phase 4 → `receive_messages` works → full feature complete
4. Phase 5 → Clippy clean, quickstart validated → ship-ready

---

## Notes

- No test tasks: tests were not requested in the feature specification
- Single binary (`src/main.rs`) — all Rust code lives in one file per plan.md decision
- `receiver` is intentionally excluded from the `Message` struct (filter field, not returned to caller)
- Use `sqlx::query_as::<_, Message>` (runtime, not compile-time macro) to avoid requiring `DATABASE_URL` at build time
- The `#[tool_router]` impl block must contain ALL tool methods — US1 and US2 tools live in the same block
