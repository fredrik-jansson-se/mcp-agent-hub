# Data Model: Wait Timeout and Mailbox Stats

**Branch**: `006-wait-timeout-stats` | **Date**: 2026-04-12

## No New Tables or Migrations

This feature requires no schema changes. It reads from existing tables (`messages` with the `read` column added in migration 0006, and `tasks` added in migration 0005).

---

## Modified Struct: `ReceiveMessagesParams`

Adds an optional `timeout_seconds` field. The existing `receiver` and `thread_id` fields are unchanged.

```rust
#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReceiveMessagesParams {
    /// The name or identifier of the recipient to fetch messages for.
    pub receiver: String,
    /// Optional filter: return only messages with this thread_id.
    pub thread_id: Option<String>,
    /// How long to wait for messages in seconds (1–300). Defaults to 30 if omitted.
    pub timeout_seconds: Option<u32>,
}
```

**Validation rules** (applied in `wait_for_message` handler):
- `receiver` must be non-empty (existing rule).
- If `timeout_seconds` is `Some(0)` or `Some(n)` where `n > 300` → MCP tool error: `"timeout_seconds must be between 1 and 300"`.
- If `timeout_seconds` is `None` → use 30 s.

---

## New Struct: `GetStatsResponse`

Returned as a JSON-serialised string in `CallToolResult::success`.

```rust
#[derive(Debug, Serialize, JsonSchema)]
pub struct GetStatsResponse {
    /// Unread message count per recipient. Recipients with zero unread messages are omitted.
    pub mailboxes: std::collections::HashMap<String, i64>,
    /// Task count per status. Statuses with zero tasks are omitted.
    pub tasks: std::collections::HashMap<String, i64>,
    /// Advisory note for diagnosing stuck messages.
    pub note: String,
}
```

**Advisory note** (constant string):
```
"A non-zero mailbox depth usually means the recipient is not currently listening, or the message was sent to the wrong recipient name."
```

---

## Existing Tables Referenced

### `messages`

| Column | Type | Relevance |
|--------|------|-----------|
| `receiver` | TEXT | GROUP BY key for mailbox depth |
| `read` | INTEGER (0/1) | WHERE `read = 0` to count only unconsumed messages |

### `tasks`

| Column | Type | Relevance |
|--------|------|-----------|
| `status` | TEXT | GROUP BY key for task counts; values: `pending`, `in-progress`, `completed`, `failed` |

---

## Polling Behaviour (`wait_for_message`)

No new state is introduced. The handler polls the `messages` table every 250 ms until messages are found or `tokio::time::timeout` fires. On timeout, an empty list is returned (not an error).

```
call arrives
     │
     ▼
 check messages (SELECT)
     │
     ├─ messages found ──► mark read, return list
     │
     └─ empty ──► sleep 250 ms ──► (loop back, until timeout)
                                            │
                                    timeout fires
                                            │
                                            ▼
                                    return [] (empty list, success)
```
