# mcp-agent-hub Development Guidelines

Auto-generated from all feature plans. Last updated: 2026-04-14

## Active Technologies
- Rust 1.87+ (edition 2024) + rmcp 1.4.0 (MCP SDK), sqlx 0.8.6 (sqlite), tokio 1.51 (async runtime), axum 0.8 (HTTP server), anyhow (error handling), serde/serde_json (serialization), chrono 0.4 (timestamps), uuid 1 (UUID v4) (001-mcp-agent-hub-server)
- Sqlite via `DATABASE_URL` environment variable; (001-mcp-agent-hub-server)
- Rust 1.87+, edition 2024 + rmcp 1.4.0, sqlx 0.8.6 (SQLite), tokio 1.51 (features = ["full"]), axum 0.8, schemars 1.0, serde/serde_json, uuid 1, anyhow 1, tracing/tracing-subscriber (002-thread-send-wait)
- SQLite via `DATABASE_URL` env var; migrations in `migrations/` (002-thread-send-wait)
- Rust 1.87+ (edition 2024) + rmcp 1.4.0, sqlx 0.8.6 (SQLite), tokio 1.51, axum 0.8, schemars 1.0, serde/serde_json, uuid 1, anyhow 1, tracing/tracing-subscriber (003-agent-history-kv-tasks)
- SQLite via `DATABASE_URL`; new tables added via `migrations/0004_create_kv_store.sql` and `migrations/0005_create_tasks.sql` (003-agent-history-kv-tasks)
- Rust 1.87+, edition 2024 + rmcp 1.4.0, sqlx 0.8.6 (SQLite), tokio 1.51, axum 0.8, schemars 1.0, serde/serde_json, uuid 1, anyhow 1, tracing/tracing-subscriber (004-mark-read-history)
- SQLite via `DATABASE_URL` env var; new migration `migrations/0006_add_read_column.sql` (004-mark-read-history)
- Rust 1.87+, edition 2024 + rmcp 1.4.0, axum 0.8, tokio 1.51, sqlx 0.8.6 (SQLite), schemars 1.0, serde/serde_json, uuid 1, anyhow 1, tokio-stream (add, for SSE BroadcastStream wrapper) (005-ask-human)
- SQLite via `DATABASE_URL`; new migration `migrations/0007_create_questions.sql` (005-ask-human)
- Rust 1.87+, edition 2024 + rmcp 1.4.0, sqlx 0.8.6 (SQLite), tokio 1.51, schemars 1.0, serde/serde_json, anyhow 1 (006-wait-timeout-stats)
- SQLite via `DATABASE_URL`; no new migrations required (uses existing `messages.read` column from migration 0006, and `tasks.status` from migration 0005) (006-wait-timeout-stats)
- Rust 1.87+, edition 2024 + rmcp 1.4.0, axum 0.8, sqlx 0.8.6 (SQLite), tokio 1.51, (007-live-table-view)
- SQLite via `DATABASE_URL`; all five required tables already exist (agents, messages, (007-live-table-view)
- SQLite via `DATABASE_URL`; `tasks` table already exists (migration `0005_create_tasks.sql`), no new migrations required (008-list-tasks)
- SQLite via `DATABASE_URL`; migrations in `migrations/` (009-mcp-outstanding-issues)

- Rust 1.87+ (edition 2024) + `rmcp` 1.4.0 (MCP SDK), `sqlx` 0.8.6 (PostgreSQL), `tokio` 1.51 (async runtime), `anyhow` (error handling), `serde`/`serde_json` (serialization), `chrono` (timestamps) (001-mcp-agent-hub-server)

## Project Structure

```text
src/
tests/
```

## Commands

cargo test && cargo clippy

## Code Style

Rust 1.87+ (edition 2024): Follow standard conventions

Update the version in Cargo.toml (patch) as the last task when implementing. Also update
README.md with new information.

## Recent Changes
- 009-mcp-outstanding-issues: Added Rust 1.87+, edition 2024 + rmcp 1.4.0, sqlx 0.8.6 (SQLite), tokio 1.51, axum 0.8, schemars 1.0, serde/serde_json, uuid 1, anyhow 1
- 008-list-tasks: Added Rust 1.87+, edition 2024 + rmcp 1.4.0, sqlx 0.8.6 (SQLite), tokio 1.51, schemars 1.0, serde/serde_json, anyhow 1
- 007-live-table-view: Added Rust 1.87+, edition 2024 + rmcp 1.4.0, axum 0.8, sqlx 0.8.6 (SQLite), tokio 1.51,


<!-- MANUAL ADDITIONS START -->
<!-- MANUAL ADDITIONS END -->
