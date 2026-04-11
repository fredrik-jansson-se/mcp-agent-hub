# Feature Spec: MCP Mailbox Server

**Branch**: `001-mcp-mailbox-server` | **Date**: 2026-04-11

## Summary

Build an MCP (Model Context Protocol) server in Rust that provides a simple mailbox system. Agents or users can send messages to named mailboxes and retrieve them. The server exposes two MCP tool endpoints backed by a PostgreSQL database.

## Requirements

### Functional Requirements

1. **`send_message` tool**
   - Arguments: `sender` (string), `receiver` (string), `content` (string)
   - Stores a message from `sender` to `receiver` with the given `content`
   - Returns a success text confirmation (e.g. `"Message sent"`)

2. **`receive_messages` tool**
   - Arguments: `receiver` (string)
   - Returns all messages sent to `receiver`
   - Each message includes: `id` (UUID v4), `sender`, `content`, `sent_at` timestamp
   - Returns messages ordered oldest first (ascending `sent_at`)
   - Returns an empty array `[]` when no messages exist for the receiver (success, not an error)

3. Database
   - All tables are stored in a schema called mcpmailbox
   - No changes are made to the public schema

### Edge Cases & Error Handling

- `sender`, `receiver`, and `content` must be non-empty strings; empty values return a tool error response (not a panic or server exit)

### Non-Functional Requirements

- Implemented in Rust using async/await (tokio)
- Persists messages in PostgreSQL (via sqlx); connection configured via `DATABASE_URL` environment variable
- Communicates over MCP protocol (SSE transport)
- Minimal dependencies, production-quality error handling
- On startup, automatically creates the `messages` table if it does not exist (`CREATE TABLE IF NOT EXISTS`); no external migration tooling required
- If the PostgreSQL connection cannot be established on startup, log a clear error and exit with a non-zero code (fail fast)

## Out of Scope

- Authentication/authorization
- Message deletion or marking as read
- Pagination of results
- GUI or HTTP interface

## Clarifications

### Session 2026-04-11

- Q: What should `receive_messages` return when the mailbox is empty? → A: Return an empty JSON array `[]` with a success status
- Q: What type should the `id` field be for stored messages? → A: UUID v4
- Q: In what order should `receive_messages` return messages? → A: Oldest first (ascending `sent_at`) — confirmed 2026-04-11
- Q: How should the PostgreSQL connection be configured? → A: Single `DATABASE_URL` environment variable
- Q: What should `send_message` return in its confirmation response? → A: Success text string only (e.g. `"Message sent"`)

### Session 2026-04-11 (clarify pass)

- Q: Ordering contradiction — oldest-first vs newest-first for `receive_messages`? → A: Oldest first (ascending `sent_at`)
- Q: Should the server auto-create the DB schema on startup or assume it pre-exists? → A: Auto-create with `CREATE TABLE IF NOT EXISTS` on startup
- Q: What should happen when the PostgreSQL connection fails on startup? → A: Fail fast — log error and exit with non-zero code
- Q: Should empty `sender`/`receiver`/`content` strings be rejected? → A: Yes — return a tool error for empty strings
- Q: Should messages persist indefinitely or have a TTL/count limit? → A: Persist indefinitely — no TTL or count limit
