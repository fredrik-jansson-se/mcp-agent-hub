# mcp-mailbox Development Guidelines

Auto-generated from all feature plans. Last updated: 2026-04-11

## Active Technologies
- Rust 1.87+ (edition 2024) + rmcp 1.4.0 (MCP SDK), sqlx 0.8.6 (PostgreSQL), tokio 1.51 (async runtime), axum 0.8 (HTTP server), anyhow (error handling), serde/serde_json (serialization), chrono 0.4 (timestamps), uuid 1 (UUID v4) (001-mcp-mailbox-server)
- PostgreSQL via `DATABASE_URL` environment variable; custom schema `mcpmailbox` (001-mcp-mailbox-server)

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
- 001-mcp-mailbox-server: Added Rust 1.87+ (edition 2024) + rmcp 1.4.0 (MCP SDK), sqlx 0.8.6 (PostgreSQL), tokio 1.51 (async runtime), axum 0.8 (HTTP server), anyhow (error handling), serde/serde_json (serialization), chrono 0.4 (timestamps), uuid 1 (UUID v4)

- 001-mcp-mailbox-server: Added Rust 1.87+ (edition 2024) + `rmcp` 1.4.0 (MCP SDK), `sqlx` 0.8.6 (PostgreSQL), `tokio` 1.51 (async runtime), `anyhow` (error handling), `serde`/`serde_json` (serialization), `chrono` (timestamps)

<!-- MANUAL ADDITIONS START -->
<!-- MANUAL ADDITIONS END -->
