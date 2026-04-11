# Implementation Plan: MCP Mailbox Server

**Branch**: `001-mcp-mailbox-server` | **Date**: 2026-04-11 | **Spec**: `specs/001-mcp-mailbox-server/spec.md`
**Input**: Feature specification from `/specs/001-mcp-mailbox-server/spec.md`

## Summary

Build a Rust MCP server exposing two tools (`send_message`, `receive_messages`) backed by PostgreSQL. The server uses rmcp 1.4.0 with Streamable HTTP transport and sqlx 0.8.6 for async PostgreSQL access. Schema and table are auto-created on startup in the `mcpmailbox` schema.

## Technical Context

**Language/Version**: Rust 1.87+ (edition 2024)
**Primary Dependencies**: rmcp 1.4.0 (MCP SDK), sqlx 0.8.6 (PostgreSQL), tokio 1.51 (async runtime), axum 0.8 (HTTP server), anyhow (error handling), serde/serde_json (serialization), chrono 0.4 (timestamps), uuid 1 (UUID v4)
**Storage**: PostgreSQL via `DATABASE_URL` environment variable; custom schema `mcpmailbox`
**Testing**: `cargo test` (unit tests for validation logic; integration tests require a live DB)
**Target Platform**: Linux server
**Project Type**: MCP server (binary)
**Performance Goals**: Not specified — simple mailbox, low concurrency expected
**Constraints**: Fail-fast on DB connection failure; empty-string inputs return tool errors (not panics)
**Scale/Scope**: Small — single binary, single table, no pagination

## Constitution Check

The project constitution is a blank template with no defined gates or principles. No violations to evaluate.

*Post-design re-check*: Still N/A — constitution remains unspecified.

## Project Structure

### Documentation (this feature)

```text
specs/001-mcp-mailbox-server/
├── plan.md              ← this file
├── research.md          ← Phase 0 output
├── data-model.md        ← Phase 1 output
├── quickstart.md        ← Phase 1 output
├── contracts/
│   └── mcp-tools.md    ← Phase 1 output
└── tasks.md             ← Phase 2 output (/speckit.tasks — NOT created here)
```

### Source Code

```text
src/
└── main.rs              # Single-file implementation (server entry point + tool handlers)

tests/
└── integration.rs       # Integration tests (requires live PostgreSQL)
```

**Structure Decision**: Single project, single binary. The feature is small enough that a single `src/main.rs` is appropriate. No library split needed.

## Complexity Tracking

No constitution violations to justify.

---

## Phase 0: Research (complete)

See `research.md` for full findings. Summary of decisions:

| Topic | Decision |
|-------|----------|
| MCP SDK | rmcp 1.4.0 with `#[tool_router]`/`#[tool]`/`#[tool_handler]` macros |
| Transport | Streamable HTTP (`StreamableHttpService`) at `/mcp` on port 8080 |
| sqlx features | `postgres`, `runtime-tokio`, `tls-native-tls`, `uuid`, `chrono` (no `macros`) |
| Schema | `mcpmailbox.messages`; auto-created on startup |
| UUID type | UUID v4 via `gen_random_uuid()` |
| Validation | App-level empty-string check → `CallToolResult::error` |
| Fail-fast | `PgPool::connect` (eager) + `eprintln!` + `process::exit(1)` |

---

## Phase 1: Design (complete)

### Cargo.toml Changes

```toml
[package]
name = "mcp-mailbox"
version = "0.1.0"
edition = "2024"

[dependencies]
rmcp = { version = "1.4.0", features = [
    "server",
    "macros",
    "transport-streamable-http-server",
] }
axum = "0.8"
tokio = { version = "1.51", features = ["full"] }
tokio-util = "0.7"
sqlx = { version = "0.8.6", default-features = false, features = [
    "postgres",
    "runtime-tokio",
    "tls-native-tls",
    "uuid",
    "chrono",
] }
uuid = { version = "1", features = ["v4"] }
chrono = "0.4"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
schemars = "1.0"
anyhow = "1"
```

### `src/main.rs` Structure

```
1. Imports
2. Message struct (sqlx::FromRow + serde::Serialize)
3. MailboxServer struct (holds PgPool + ToolRouter<Self>)
4. #[tool_router] impl MailboxServer
   - new(pool: PgPool) -> Self
   - send_message tool (async, Parameters<SendMessageParams>)
   - receive_messages tool (async, Parameters<ReceiveMessagesParams>)
5. #[tool_handler] impl ServerHandler for MailboxServer
   - get_info() -> ServerInfo
6. async fn init_db(pool: &PgPool) -> anyhow::Result<()>
   - CREATE SCHEMA IF NOT EXISTS mcpmailbox
   - CREATE TABLE IF NOT EXISTS mcpmailbox.messages (...)
   - CREATE INDEX IF NOT EXISTS ...
7. #[tokio::main] async fn main()
   - Read DATABASE_URL
   - PgPool::connect (fail-fast)
   - init_db (fail-fast)
   - Build StreamableHttpService
   - axum::serve on 0.0.0.0:8080
```

### Tool Implementation Notes

**`send_message`**:
1. Validate `sender`, `receiver`, `content` are non-empty → tool error if any is empty
2. `INSERT INTO mcpmailbox.messages (sender, receiver, content) VALUES ($1, $2, $3)`
3. Return `CallToolResult::success(vec![Content::text("Message sent")])`
4. DB error → `CallToolResult::error(vec![Content::text(&e.to_string())])`

**`receive_messages`**:
1. Validate `receiver` is non-empty → tool error if empty
2. `SELECT id, sender, content, sent_at FROM mcpmailbox.messages WHERE receiver = $1 ORDER BY sent_at ASC`
3. Serialize result to JSON string via `serde_json::to_string(&msgs)`
4. Return `CallToolResult::success(vec![Content::text(&json)])`
5. DB error → `CallToolResult::error(vec![Content::text(&e.to_string())])`

### Data Model

See `data-model.md`.

### Contracts

See `contracts/mcp-tools.md`.
