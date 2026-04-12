# Quickstart: Thread ID, Send-and-Wait & Agent Registry

**Feature**: `002-thread-send-wait` | **Date**: 2026-04-12

## Prerequisites

- Rust 1.87+ (`rustup update stable`)
- A writable directory for the SQLite database file
- (Optional) `.env` file at project root with `DATABASE_URL`

## Setup

```bash
# Clone and enter repo
git clone <repo-url>
cd mcp-mailbox
git checkout 002-thread-send-wait

# Create .env with SQLite path
echo 'DATABASE_URL=sqlite:./dev.db' > .env

# Run migrations and start server
cargo run
# Server listens on 0.0.0.0:8080 by default (override with HTTP_PORT=...)
```

Migrations run automatically on startup:
- `0001_create_messages.sql` — messages table (existing)
- `0002_add_thread_id.sql` — adds `thread_id` column to messages
- `0003_create_agents.sql` — creates agents table

## Using the New Tools

Connect any MCP client to `http://localhost:8080/mcp`.

### Thread-grouped messages

```json
// send_message with thread_id
{ "tool": "send_message", "arguments": {
    "sender": "alice", "receiver": "bob",
    "content": "Hello!", "thread_id": "conv-1"
}}

// receive_messages with thread_id filter
{ "tool": "receive_messages", "arguments": {
    "receiver": "bob", "thread_id": "conv-1"
}}
```

### Blocking send-and-wait

```json
// Agent A: send and wait up to 30 s for a reply
{ "tool": "send_and_wait", "arguments": {
    "sender": "alice", "receiver": "bob",
    "content": "ping", "thread_id": "req-42",
    "timeout_seconds": 30
}}

// Agent B (concurrently): send the reply
{ "tool": "send_message", "arguments": {
    "sender": "bob", "receiver": "alice",
    "content": "pong", "thread_id": "req-42"
}}
// Agent A's send_and_wait returns the reply and consumes it.
```

### Agent registry

```json
// Register
{ "tool": "register_agent", "arguments": {
    "name": "alice", "capabilities": ["summarize", "search"]
}}

// List
{ "tool": "list_agents", "arguments": {} }
```

### Broadcast

```json
{ "tool": "broadcast", "arguments": {
    "sender": "alice", "content": "System notice: maintenance window starting"
}}
// Returns: "Message broadcast to 2 agents"
// (alice is excluded; all other registered agents receive it)
```

## Running Tests

```bash
cargo test && cargo clippy
```

Tests in `tests/integration_test.rs` spin up an in-process server against a
temporary SQLite file and exercise all acceptance scenarios from the spec.
