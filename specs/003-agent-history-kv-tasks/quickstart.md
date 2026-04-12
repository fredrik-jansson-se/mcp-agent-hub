# Quickstart: Agent History, Key-Value Store, and Task Management

**Feature**: `003-agent-history-kv-tasks` | **Date**: 2026-04-12

## Prerequisites

- Rust 1.87+ (edition 2024)
- A running mcp-mailbox server (see `specs/001-mcp-mailbox-server/quickstart.md`)
- `DATABASE_URL` pointing to a SQLite `.db` file (e.g. `sqlite:./mailbox.db`)

## New Migrations

Two new migration files are added (applied automatically on server startup):

```
migrations/0004_create_kv_store.sql   — global key-value store
migrations/0005_create_tasks.sql      — task lifecycle table
```

No manual migration steps are needed. The server calls `sqlx::migrate!()` on startup.

## Build & Test

```bash
# Verify zero clippy warnings (required before every build)
cargo clippy

# Run all tests
cargo test

# Combined gate (matches CI)
cargo test && cargo clippy
```

## New MCP Tools (7 total)

| Tool | Description |
|------|-------------|
| `get_history` | Returns all messages sent or received by an agent (oldest-first) |
| `get_value` | Retrieves a JSON value from the global KV store by key |
| `set_value` | Stores a JSON value under a key in the global KV store (upsert) |
| `create_task` | Creates a new pending task with description and optional metadata |
| `take_task` | Atomically claims the oldest pending task for the calling agent |
| `complete_task` | Marks an owned in-progress task as completed (optional result) |
| `fail_task` | Marks an owned in-progress task as failed (with reason) |
| `requeue_task` | Transitions a failed task back to pending for retry |

## Example Flows

### Agent retrieves its history
```json
{ "tool": "get_history", "arguments": { "agent": "agent-a" } }
// Returns: [ { "id": "...", "direction": "sent", "sender": "agent-a", ... }, ... ]
```

### Store and retrieve a value
```json
{ "tool": "set_value", "arguments": { "key": "config/threshold", "value": 42 } }
// Returns: "Value stored"

{ "tool": "get_value", "arguments": { "key": "config/threshold" } }
// Returns: "42"

{ "tool": "get_value", "arguments": { "key": "missing-key" } }
// Returns: "not found"
```

### Task lifecycle
```json
// 1. Orchestrator creates a task
{ "tool": "create_task", "arguments": { "description": "Summarize document X", "metadata": { "doc_id": "123" } } }
// Returns: { "task_id": "550e8400-..." }

// 2. Worker agent claims it
{ "tool": "take_task", "arguments": { "agent": "worker-1" } }
// Returns: { "id": "550e8400-...", "status": "in-progress", "owner_agent": "worker-1", ... }

// 3a. Worker completes it
{ "tool": "complete_task", "arguments": { "agent": "worker-1", "task_id": "550e8400-...", "result": { "summary": "..." } } }
// Returns: "Task completed"

// 3b. Or worker fails it
{ "tool": "fail_task", "arguments": { "agent": "worker-1", "task_id": "550e8400-...", "reason": "Document not accessible" } }
// Returns: "Task failed"

// 4. Any agent requeues the failed task
{ "tool": "requeue_task", "arguments": { "task_id": "550e8400-..." } }
// Returns: "Task requeued"
```

## Key Constraints

- `get_history` returns only messages **still in the mailbox** — messages consumed via `receive_messages` are no longer visible.
- The KV store is **globally shared** — any agent can overwrite any key.
- `take_task` is **atomic** — concurrent agents will never both claim the same task.
- Only `failed` tasks can be requeued; `completed` tasks are terminal.
- Only the owning agent can complete or fail a task.
