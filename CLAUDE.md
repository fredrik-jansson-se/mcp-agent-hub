# mcp-mailbox Development Guidelines

Auto-generated from all feature plans. Last updated: 2026-04-12

## Active Technologies
- Rust 1.87+ (edition 2024) + rmcp 1.4.0 (MCP SDK), sqlx 0.8.6 (sqlite), tokio 1.51 (async runtime), axum 0.8 (HTTP server), anyhow (error handling), serde/serde_json (serialization), chrono 0.4 (timestamps), uuid 1 (UUID v4) (001-mcp-mailbox-server)
- Sqlite via `DATABASE_URL` environment variable; (001-mcp-mailbox-server)
- Rust 1.87+, edition 2024 + rmcp 1.4.0, sqlx 0.8.6 (SQLite), tokio 1.51 (features = ["full"]), axum 0.8, schemars 1.0, serde/serde_json, uuid 1, anyhow 1, tracing/tracing-subscriber (002-thread-send-wait)
- SQLite via `DATABASE_URL` env var; migrations in `migrations/` (002-thread-send-wait)

- Rust 1.87+ (edition 2024) + `rmcp` 1.4.0 (MCP SDK), `sqlx` 0.8.6 (PostgreSQL), `tokio` 1.51 (async runtime), `anyhow` (error handling), `serde`/`serde_json` (serialization), `chrono` (timestamps) (001-mcp-mailbox-server)

## Project Structure

```text
src/
tests/
```

## Commands

cargo test && cargo clippy

## Code Style

Rust 1.87+ (edition 2024): Follow standard conventions

## Recent Changes
- 002-thread-send-wait: Added Rust 1.87+, edition 2024 + rmcp 1.4.0, sqlx 0.8.6 (SQLite), tokio 1.51 (features = ["full"]), axum 0.8, schemars 1.0, serde/serde_json, uuid 1, anyhow 1, tracing/tracing-subscriber
- 002-thread-send-wait: Added [if applicable, e.g., PostgreSQL, CoreData, files or N/A]
- 001-mcp-mailbox-server: Added Rust 1.87+ (edition 2024) + rmcp 1.4.0 (MCP SDK), sqlx 0.8.6 (PostgreSQL), tokio 1.51 (async runtime), axum 0.8 (HTTP server), anyhow (error handling), serde/serde_json (serialization), chrono 0.4 (timestamps), uuid 1 (UUID v4)


<!-- MANUAL ADDITIONS START -->
<!-- MANUAL ADDITIONS END -->
