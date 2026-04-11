# Research: MCP Mailbox Server

**Branch**: `001-mcp-mailbox-server` | **Date**: 2026-04-11

## MCP Rust SDK

**Decision**: `rmcp` v1.4.0 with `#[tool_router]` / `#[tool]` / `#[tool_handler]` macros
**Rationale**: Official Rust SDK from the `modelcontextprotocol` organization. The three coordinating macros generate all boilerplate for tool registration and dispatch. `ToolRouter<Self>` is stored as a field, populated via `Self::tool_router()` which `#[tool_router]` generates.
**Alternatives considered**: Manual `ServerHandler::call_tool` dispatch — verbose with no benefit.

**Cargo features**:
```toml
rmcp = { version = "1.4.0", features = [
    "server",                           # core + schemars + transport-async-rw
    "macros",                           # #[tool], #[tool_router], #[tool_handler]
    "transport-streamable-http-server", # StreamableHttpService (SSE/HTTP)
] }
axum = "0.8"
tokio-util = "0.7"
schemars = "1.0"
```

## Transport

**Decision**: Streamable HTTP via `StreamableHttpService` mounted at `/mcp`
**Rationale**: rmcp 1.4.0 implements MCP 2025 Streamable HTTP, which supersedes the legacy `/sse` endpoint. The `transport-streamable-http-server` feature exposes `StreamableHttpService` as a Tower `Service` mountable in axum. The spec requires SSE transport; Streamable HTTP is the current SSE-based MCP transport.
**Alternatives considered**: stdio — simpler but the spec explicitly requires SSE transport.

**Server startup pattern**:
```rust
let service = StreamableHttpService::new(
    move || Ok(MailboxServer::new(pool.clone())),
    LocalSessionManager::default().into(),
    StreamableHttpServerConfig::default(),
);
let router = axum::Router::new().nest_service("/mcp", service);
let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
axum::serve(listener, router).await?;
```

## Database

**Decision**: PostgreSQL via `sqlx` 0.8.6, runtime `query_as` (no compile-time macros)
**Rationale**: Already a dependency. `query_as` with `#[derive(sqlx::FromRow)]` avoids requiring `DATABASE_URL` at build time.
**Alternatives considered**: `query_as!` macro (compile-time checked) — impractical; requires DB at build time.

**Cargo features**:
```toml
sqlx = { version = "0.8.6", default-features = false, features = [
    "postgres",
    "runtime-tokio",
    "tls-native-tls",
    "uuid",
    "chrono",
] }
uuid = { version = "1", features = ["v4"] }
chrono = "0.4"
```

## Schema

**Decision**: Custom schema `mcpmailbox`, all tables fully qualified as `mcpmailbox.messages`
**Rationale**: Spec explicitly requires all tables in the `mcpmailbox` schema with no changes to `public`. Fully-qualified SQL (`mcpmailbox.messages`) keeps schema intent visible at every call site.
**Alternatives considered**: `SET search_path` on pool connections — less explicit, harder to audit.

**Schema init on startup** (auto-create, no external migration tooling):
```sql
CREATE SCHEMA IF NOT EXISTS mcpmailbox;
CREATE TABLE IF NOT EXISTS mcpmailbox.messages (
    id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    sender    TEXT        NOT NULL,
    receiver  TEXT        NOT NULL,
    content   TEXT        NOT NULL,
    sent_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

## Message IDs

**Decision**: UUID v4 via `gen_random_uuid()` (PostgreSQL default) + `uuid` crate for Rust side
**Rationale**: Spec explicitly requires UUID v4. `gen_random_uuid()` is available in PostgreSQL 13+ without extensions.
**Alternatives considered**: UUID v7 (time-ordered) — the spec does not require time-ordering by UUID; `sent_at` handles ordering.

## Fail-Fast Startup

**Decision**: `PgPool::connect` (not `connect_lazy`) + explicit error log + `std::process::exit(1)`
**Rationale**: `PgPool::connect` opens ≥1 real connection eagerly, surfacing connectivity errors immediately. Spec requires logging a clear error and exiting with non-zero code on failure.

```rust
let pool = PgPool::connect(&database_url).await.unwrap_or_else(|e| {
    eprintln!("Failed to connect to database: {e}");
    std::process::exit(1);
});
```

## Validation

**Decision**: Application-level empty-string checks, return `CallToolResult::error` (not panic)
**Rationale**: Spec requires tool error responses for empty `sender`/`receiver`/`content`, not panics or server exits.

```rust
if sender.is_empty() || receiver.is_empty() || content.is_empty() {
    return Ok(CallToolResult::error(vec![Content::text("sender, receiver, and content must be non-empty")]));
}
```

## Async Runtime

**Decision**: `tokio` 1.51 with `features = ["full"]`
**Rationale**: Required by both `rmcp` and `sqlx`. `full` enables all tokio utilities.
