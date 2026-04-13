# Data Model: 007-live-table-view

All entities are read from existing SQLite tables. No new tables or columns are introduced.

---

## Response Types (new Rust structs in `ask_human.rs`)

Each handler returns a `Json<Vec<T>>` where `T` is a `#[derive(Serialize, sqlx::FromRow)]`
struct. Field names match the column names so `sqlx::query_as!` macros work without mapping.

### `AgentDataRow`
Maps `agents` table.

| Field | Type | Column | Notes |
|-------|------|--------|-------|
| `name` | `String` | `name` | Agent identifier |
| `capabilities` | `String` | `capabilities` | JSON array string; client parses for display |
| `registered_at` | `String` | `registered_at` | ISO 8601 UTC |

Query: `SELECT name, capabilities, registered_at FROM agents ORDER BY registered_at DESC LIMIT 50`

---

### `MessageDataRow`
Maps `messages` table.

| Field | Type | Column | Notes |
|-------|------|--------|-------|
| `id` | `String` | `id` | UUID v4 |
| `sender` | `String` | `sender` | |
| `receiver` | `String` | `receiver` | |
| `content` | `String` | `content` | Truncated to 120 chars in display |
| `sent_at` | `String` | `sent_at` | ISO 8601 UTC |
| `read` | `bool` | `read` | Mapped from INTEGER (0/1) |
| `thread_id` | `Option<String>` | `thread_id` | Nullable |

Query: `SELECT id, sender, receiver, content, sent_at, read, thread_id FROM messages ORDER BY sent_at DESC LIMIT 50`

---

### `KvDataRow`
Maps `kv_store` table.

| Field | Type | Column | Notes |
|-------|------|--------|-------|
| `key` | `String` | `key` | |
| `value` | `String` | `value` | JSON string; truncated to 120 chars in display |
| `updated_at` | `String` | `updated_at` | ISO 8601 UTC |

Query: `SELECT key, value, updated_at FROM kv_store ORDER BY updated_at DESC LIMIT 50`

---

### `TaskDataRow`
Maps `tasks` table.

| Field | Type | Column | Notes |
|-------|------|--------|-------|
| `id` | `String` | `id` | UUID v4 |
| `description` | `String` | `description` | Truncated to 120 chars in display |
| `status` | `String` | `status` | pending / in-progress / completed / failed |
| `owner_agent` | `Option<String>` | `owner_agent` | Nullable |
| `created_at` | `String` | `created_at` | ISO 8601 UTC |
| `updated_at` | `String` | `updated_at` | ISO 8601 UTC |

Query: `SELECT id, description, status, owner_agent, created_at, updated_at FROM tasks ORDER BY updated_at DESC LIMIT 50`

Note: `metadata`, `result`, and `failure_reason` are intentionally excluded from the display
response to keep table rows concise.

---

### `QuestionDataRow`
Maps `questions` table.

| Field | Type | Column | Notes |
|-------|------|--------|-------|
| `id` | `String` | `id` | UUID v4 |
| `question_text` | `String` | `question_text` | Truncated to 120 chars in display |
| `status` | `String` | `status` | pending / answered / timed-out |
| `submitted_at` | `String` | `submitted_at` | ISO 8601 UTC |

Query: `SELECT id, question_text, status, submitted_at FROM questions ORDER BY submitted_at DESC LIMIT 50`

Note: This is a separate read-only summary endpoint; the interactive `/api/questions` endpoint
(ordered ASC, no limit) is unchanged.

---

## Row Count Display

Each table section shows a "Showing N of M total" indicator. The handler returns the limited
rows; the total count is a second query: `SELECT COUNT(*) FROM <table>`. Both the rows and
the total count are returned in the same JSON response envelope:

```json
{
  "rows": [ ... ],
  "total": 137
}
```

This avoids a second round-trip from the client.

---

## Validation Rules

None — all endpoints are read-only GET requests with no parameters.
