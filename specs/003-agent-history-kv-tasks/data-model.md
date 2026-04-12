# Data Model: Agent History, Key-Value Store, and Task Management

**Phase**: 1 | **Date**: 2026-04-12

---

## Existing Tables (unchanged)

### `messages`
| Column | Type | Notes |
|--------|------|-------|
| `id` | `TEXT PK` | UUID v4 |
| `sender` | `TEXT NOT NULL` | Sending agent name |
| `receiver` | `TEXT NOT NULL` | Receiving agent name |
| `content` | `TEXT NOT NULL` | Message body |
| `sent_at` | `TEXT NOT NULL` | ISO-8601 UTC timestamp |
| `thread_id` | `TEXT` | Optional thread grouping |

Used by `get_history`: query `WHERE sender = ? OR receiver = ?`.

---

## New Tables

### `kv_store` (migration: `0004_create_kv_store.sql`)

```sql
CREATE TABLE IF NOT EXISTS kv_store (
    key        TEXT NOT NULL PRIMARY KEY,
    value      TEXT NOT NULL,             -- JSON serialized value
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);
```

| Column | Type | Notes |
|--------|------|-------|
| `key` | `TEXT PK` | Arbitrary string key; globally shared namespace |
| `value` | `TEXT NOT NULL` | JSON-encoded value (any valid JSON) |
| `updated_at` | `TEXT NOT NULL` | ISO-8601 UTC; set on every write |

**Validation rules**: `key` must be non-empty. `value` must be valid JSON (validated at Rust layer via `serde_json::Value`).

**Upsert behavior**: `INSERT ... ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = ...`

---

### `tasks` (migration: `0005_create_tasks.sql`)

```sql
CREATE TABLE IF NOT EXISTS tasks (
    id             TEXT NOT NULL PRIMARY KEY,
    description    TEXT NOT NULL,
    metadata       TEXT,                  -- optional JSON blob
    status         TEXT NOT NULL DEFAULT 'pending'
                       CHECK (status IN ('pending', 'in-progress', 'completed', 'failed')),
    owner_agent    TEXT,                  -- NULL when pending or after requeue
    result         TEXT,                  -- optional JSON blob set on completion
    failure_reason TEXT,                  -- set on fail, cleared on requeue
    created_at     TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    updated_at     TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

CREATE INDEX IF NOT EXISTS idx_tasks_status ON tasks (status);
```

| Column | Type | Notes |
|--------|------|-------|
| `id` | `TEXT PK` | UUID v4 |
| `description` | `TEXT NOT NULL` | Human-readable work description |
| `metadata` | `TEXT` | Optional JSON; `NULL` if not provided |
| `status` | `TEXT NOT NULL` | One of: `pending`, `in-progress`, `completed`, `failed` |
| `owner_agent` | `TEXT` | `NULL` when available; set on `take_task`, cleared on `requeue_task` |
| `result` | `TEXT` | Optional JSON; set on `complete_task` |
| `failure_reason` | `TEXT` | Free-text; set on `fail_task`, cleared on `requeue_task` |
| `created_at` | `TEXT NOT NULL` | ISO-8601 UTC; immutable after insert |
| `updated_at` | `TEXT NOT NULL` | ISO-8601 UTC; updated on every status transition |

**Status transitions**:
```
pending  ──take_task──▶  in-progress  ──complete_task──▶  completed  (terminal)
                                      ──fail_task──────▶  failed
failed   ──requeue_task─▶  pending
```

**Atomicity**: `take_task` uses a single `UPDATE ... WHERE id = (SELECT id FROM tasks WHERE status = 'pending' ORDER BY created_at ASC LIMIT 1) RETURNING *` inside a `BEGIN IMMEDIATE` transaction.

---

## Rust Response Types

### `HistoryEntry`
```rust
pub struct HistoryEntry {
    pub id: String,
    pub direction: String,       // "sent" or "received"
    pub sender: String,
    pub receiver: String,
    pub content: String,
    pub sent_at: String,
    pub thread_id: Option<String>,
}
```

### `KvEntry` (internal; not returned directly — value returned as raw JSON string)

### `Task`
```rust
pub struct Task {
    pub id: String,
    pub description: String,
    pub metadata: Option<String>,     // raw JSON string
    pub status: String,
    pub owner_agent: Option<String>,
    pub result: Option<String>,       // raw JSON string
    pub failure_reason: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}
```
