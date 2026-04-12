# Data Model: Thread ID, Send-and-Wait & Agent Registry

**Feature**: `002-thread-send-wait` | **Date**: 2026-04-12

## Entity: Message (modified)

**Table**: `messages`  
**Change**: Add nullable `thread_id` column via migration `0002_add_thread_id.sql`.

| Column     | Type   | Constraints                         | Notes                           |
|------------|--------|-------------------------------------|---------------------------------|
| id         | TEXT   | PRIMARY KEY                         | UUID v4, no change              |
| sender     | TEXT   | NOT NULL                            | No change                       |
| receiver   | TEXT   | NOT NULL                            | No change                       |
| content    | TEXT   | NOT NULL                            | No change                       |
| sent_at    | TEXT   | NOT NULL DEFAULT (strftime …)       | ISO-8601, no change             |
| thread_id  | TEXT   | NULL                                | **NEW** — opaque string, ≤ 255 chars |

**Validation rules**:
- `thread_id`, when supplied, MUST NOT be an empty string (tool error).
- `thread_id` is optional on `send_message`; required on `send_and_wait`.

**State transitions**: messages are consumed (deleted) on `receive_messages` or
on a successful `send_and_wait` reply poll.

**Migration**:
```sql
-- migrations/0002_add_thread_id.sql
ALTER TABLE messages ADD COLUMN thread_id TEXT;
CREATE INDEX IF NOT EXISTS idx_messages_receiver_thread
    ON messages (receiver, thread_id);
```

---

## Entity: Agent (new)

**Table**: `agents`  
**Created by**: migration `0003_create_agents.sql`.

| Column          | Type   | Constraints                   | Notes                                |
|-----------------|--------|-------------------------------|--------------------------------------|
| name            | TEXT   | PRIMARY KEY                   | Case-sensitive; unique agent identity |
| capabilities    | TEXT   | NOT NULL DEFAULT '[]'         | JSON array of opaque strings          |
| registered_at   | TEXT   | NOT NULL DEFAULT (strftime …) | ISO-8601 timestamp of last upsert     |

**Validation rules**:
- `name` MUST NOT be an empty string (tool error).
- `capabilities` MAY be an empty JSON array `[]` (valid).

**State transitions**:
- `register_agent`: UPSERT — inserts or replaces capabilities and updates
  `registered_at`. No deregister in this version.

**Migration**:
```sql
-- migrations/0003_create_agents.sql
CREATE TABLE IF NOT EXISTS agents (
    name           TEXT NOT NULL PRIMARY KEY,
    capabilities   TEXT NOT NULL DEFAULT '[]',
    registered_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);
```

---

## Rust Structs (added / modified)

```rust
// Modified: gains thread_id field
struct Message {
    id: String,
    sender: String,
    content: String,
    sent_at: String,
    thread_id: Option<String>,   // NEW
}

// Modified: add optional thread_id
struct SendMessageParams {
    sender: String,
    receiver: String,
    content: String,
    thread_id: Option<String>,   // NEW optional
}

// Modified: add optional thread_id filter
struct ReceiveMessagesParams {
    receiver: String,
    thread_id: Option<String>,   // NEW optional filter
}

// New tool params
struct SendAndWaitParams {
    sender: String,
    receiver: String,
    content: String,
    thread_id: String,           // required
    timeout_seconds: u32,        // 1–300
}

// New tool params
struct RegisterAgentParams {
    name: String,
    capabilities: Vec<String>,
}

// New tool params — list_agents takes no arguments (unit struct or empty)

// New tool params
struct BroadcastParams {
    sender: String,
    content: String,
}

// New DB struct
struct Agent {
    name: String,
    capabilities: String,        // JSON; deserialized at handler boundary
    registered_at: String,
}
```
