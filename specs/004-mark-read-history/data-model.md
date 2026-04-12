# Data Model: Mark Messages as Read with Full History Access

**Feature**: 004-mark-read-history  
**Phase**: 1 — Design  
**Status**: Complete

---

## Schema Change

### Migration: `migrations/0006_add_read_column.sql`

```sql
ALTER TABLE messages ADD COLUMN read INTEGER NOT NULL DEFAULT 0;
CREATE INDEX IF NOT EXISTS idx_messages_receiver_unread ON messages (receiver, read);
```

- `read = 0` → unread (default for all existing and new rows)
- `read = 1` → read/consumed
- Index on `(receiver, read)` supports the common hot path: `WHERE receiver = ? AND read = 0`

---

## Rust Type Changes (`src/lib.rs`)

### `Message` struct — no change required

`receive_messages` returns `Message`; all returned messages are freshly consumed (implicit `read = 1`). No need to expose the field.

### `HistoryEntry` struct — add `read` field

```rust
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct HistoryEntry {
    pub id: String,
    pub direction: String,   // "sent" | "received"
    pub sender: String,
    pub receiver: String,
    pub content: String,
    pub sent_at: String,
    pub thread_id: Option<String>,
    pub read: bool,           // NEW: true if message has been consumed
}
```

---

## Behaviour Changes

### `receive_messages`

| Before | After |
|--------|-------|
| SELECT unread rows (no `read` column — all rows were unread or already deleted) | SELECT WHERE `read = 0` |
| DELETE matched rows | UPDATE matched rows SET `read = 1` |
| Return `Message` JSON | Return `Message` JSON (same shape) |

Thread-filtered path and unfiltered path both change the same way.

### `send_and_wait` (poll loop)

| Before | After |
|--------|-------|
| `DELETE FROM messages WHERE id = ?` | `UPDATE messages SET read = 1 WHERE id = ?` |

### `get_history`

| Before | After |
|--------|-------|
| SELECT only rows still in store (deleted rows invisible) | SELECT all rows (no rows deleted anymore) — behaviour becomes correct automatically |
| `HistoryEntry` without `read` | `HistoryEntry` with `read: bool` from `CAST(read AS BOOLEAN)` |

---

## State Transitions

```
[message inserted] → read = 0 (unread)
        │
        ▼ receive_messages / send_and_wait consumes it
[message updated] → read = 1 (read)
        │
        ▼ get_history queries
[visible in history with read = true]
```

No further state transitions (no un-read, no delete).

---

## Entity Summary

| Entity | Table | Key Fields |
|--------|-------|-----------|
| Message | `messages` | id (PK), sender, receiver, content, sent_at, thread_id, **read** (NEW) |
| Agent | `agents` | name (PK), capabilities, registered_at — unchanged |
| KV entry | `kv_store` | key (PK), value, updated_at — unchanged |
| Task | `tasks` | id (PK), description, metadata, status, owner_agent, result, failure_reason, created_at, updated_at — unchanged |
