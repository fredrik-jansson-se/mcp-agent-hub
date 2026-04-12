# Quickstart: Mark Messages as Read with Full History Access

**Feature**: 004-mark-read-history

## What changes

1. Messages are no longer deleted when read — they are marked `read = 1`.
2. `receive_messages` now only returns **unread** messages (same effective result for callers, but messages persist).
3. `get_history` now returns **all** messages for an agent (previously invisible after consumption), each with a `read` field.

## Running locally

```bash
export DATABASE_URL=sqlite:./mailbox.db
cargo run
```

The migration `0006_add_read_column.sql` runs automatically on startup and adds `read INTEGER NOT NULL DEFAULT 0` to the `messages` table.

## Verifying the feature

```bash
# 1. Send a message
curl -X POST http://localhost:8080/mcp \
  -H 'Content-Type: application/json' \
  -d '{"method":"tools/call","params":{"name":"send_message","arguments":{"sender":"alice","receiver":"bob","content":"hello"}}}'

# 2. Bob reads it (marks as read, does NOT delete)
curl -X POST http://localhost:8080/mcp \
  -H 'Content-Type: application/json' \
  -d '{"method":"tools/call","params":{"name":"receive_messages","arguments":{"receiver":"bob"}}}'

# 3. Bob reads again — empty (already consumed)
# Same call as above → returns []

# 4. Check history — message still visible with read: true
curl -X POST http://localhost:8080/mcp \
  -H 'Content-Type: application/json' \
  -d '{"method":"tools/call","params":{"name":"get_history","arguments":{"agent":"bob"}}}'
# Returns: [{ "id": "...", "direction": "received", ..., "read": true }]
```

## Running tests

```bash
cargo test && cargo clippy
```
