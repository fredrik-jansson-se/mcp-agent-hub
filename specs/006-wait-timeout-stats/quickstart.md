# Quickstart: Wait Timeout and Mailbox Stats

**Branch**: `006-wait-timeout-stats`

## Prerequisites

- Rust 1.87+ (`rustup show`)
- A `.env` file (or exported env vars) with `DATABASE_URL=sqlite:mailbox.db`

## Run the Server

```bash
cargo build
cargo run
# MCP server at 0.0.0.0:8080
```

## Use `wait_for_message` with a Timeout

```json
{
  "tool": "wait_for_message",
  "arguments": {
    "receiver": "alice",
    "timeout_seconds": 10
  }
}
```

- Returns immediately when messages are available, or after `timeout_seconds` with an empty list.
- `timeout_seconds` is optional; defaults to 30 if omitted.
- `thread_id` can be combined with `timeout_seconds` to wait for a specific thread.

```json
{
  "tool": "wait_for_message",
  "arguments": {
    "receiver": "alice",
    "thread_id": "req-42",
    "timeout_seconds": 60
  }
}
```

## Use `get_stats` to Diagnose Stuck Messages

```json
{
  "tool": "get_stats",
  "arguments": {}
}
```

Example response:

```json
{
  "mailboxes": {
    "alice": 3,
    "bob": 1
  },
  "tasks": {
    "pending": 2,
    "completed": 5,
    "failed": 1
  },
  "note": "A non-zero mailbox depth usually means the recipient is not currently listening, or the message was sent to the wrong recipient name."
}
```

- Recipients with zero unread messages are omitted from `mailboxes`.
- Task statuses with zero tasks are omitted from `tasks`.
- Call `get_stats` any time to check whether a sent message was picked up.

## Run Tests

```bash
cargo test && cargo clippy
```

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `DATABASE_URL` | (required) | Path to SQLite DB, e.g. `sqlite:mailbox.db` |
| `HTTP_PORT` | `8080` | TCP port for the HTTP server |
