# Research: Thread ID, Send-and-Wait & Agent Registry

**Feature**: `002-thread-send-wait` | **Date**: 2026-04-12

## Findings

### 1. send_and_wait Polling Strategy

**Decision**: Poll SQLite at 250 ms intervals using `tokio::time::sleep`; wrap
the entire wait loop in `tokio::time::timeout`.

**Rationale**: The spec requires async polling (Constitution §II prohibits
blocking). SQLite does not support server-push notification, so polling is the
only option. 250 ms is specified in the spec assumptions. `tokio::time::timeout`
wraps the loop cleanly and the elapsed time accurately reflects wall-clock time.

**Alternatives considered**:
- `tokio::time::interval` (tick-based): equivalent but slightly more complex for
  a simple polling loop; `sleep` is simpler.
- Push via `tokio::sync::Notify`: would require sharing a notifier across MCP
  sessions; overkill for a polling-based server.

### 2. Atomic Message Consume (send_and_wait)

**Decision**: Use SQLite `DELETE … RETURNING` (requires SQLite ≥ 3.35.0, 2021).

```sql
DELETE FROM messages
WHERE id = (
    SELECT id FROM messages
    WHERE receiver = ? AND thread_id = ?
    ORDER BY sent_at ASC
    LIMIT 1
)
RETURNING id, sender, content, thread_id, sent_at;
```

**Rationale**: A single statement that atomically selects the oldest matching
message and removes it. Prevents the TOCTOU race described in the spec edge
cases ("two concurrent send_and_wait calls … only one gets it"). SQLite's
default `WAL` or serializable isolation ensures only one transaction wins.

**Alternatives considered**:
- SELECT then DELETE: two-step, leaves a window for concurrent reads to grab
  the same row.
- Advisory locks: not available in SQLite.

### 3. Schema Migration Strategy

**Decision**: New SQLite migration files using `sqlx migrate`:
- `0002_add_thread_id.sql`: `ALTER TABLE messages ADD COLUMN thread_id TEXT;`
- `0003_create_agents.sql`: new `agents` table.

**Rationale**: `sqlx migrate!()` is already wired in `main.rs`. Adding numbered
files is the lowest-friction path. `ALTER TABLE … ADD COLUMN` is safe on an
existing SQLite file with data.

**Alternatives considered**:
- Drop-and-recreate: would lose existing messages — rejected.
- Inline `CREATE TABLE IF NOT EXISTS` in `main.rs`: bypasses migration tracking
  — rejected (constitution §III requires `sqlx migrate`).

### 4. Agent Capabilities Storage

**Decision**: Store capabilities as a JSON text array in a single `TEXT` column
(`capabilities TEXT NOT NULL DEFAULT '[]'`).

**Rationale**: `sqlx` + SQLite have no native array type. JSON serialization via
`serde_json` is already a project dependency. Capabilities are read back and
deserialized into `Vec<String>` at the handler level. This avoids a separate
join table for a simple list of opaque strings.

**Alternatives considered**:
- Separate `agent_capabilities` join table: adds a join on every `list_agents`
  call; unnecessary for this scale.
- Comma-separated string: harder to deserialize and fragile with commas in
  capability names.

### 5. receive_messages Thread-ID Filter

**Decision**: Add an optional `thread_id: Option<String>` field to
`ReceiveMessagesParams`. When `Some`, use `WHERE receiver = ? AND thread_id = ?`;
when `None`, use existing `WHERE receiver = ?`.

**Rationale**: `sqlx::query!` macros require static SQL strings. Two separate
query branches (with/without filter) is idiomatic. The spec says filtering is
exact-match only, so no dynamic SQL needed.

**Alternatives considered**:
- Dynamic SQL with `QueryBuilder`: works but bypasses compile-time query
  checking — rejected for safety.

### 6. No New Crate Dependencies

**Decision**: All five new features can be implemented with the existing
dependency set.

**Rationale**: `tokio::time` is already available via `tokio = { features =
["full"] }`. `serde_json` handles capability serialization. No new crates needed
— satisfies Constitution §V (minimal scope).
