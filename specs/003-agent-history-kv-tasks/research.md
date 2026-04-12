# Research: Agent History, Key-Value Store, and Task Management

**Phase**: 0 | **Date**: 2026-04-12

## 1. Atomic Task Claiming in SQLite

**Decision**: Use a single `UPDATE ... WHERE id = (SELECT id FROM tasks WHERE status = 'pending' ORDER BY created_at ASC LIMIT 1) RETURNING *` statement inside a `BEGIN IMMEDIATE` transaction.

**Rationale**: SQLite supports `RETURNING` since version 3.35.0 (2021-03-12); `sqlx` exposes this via `query_as!(...).fetch_optional`. A single-statement UPDATE on the subquery result is inherently serialized by SQLite's writer lock (`BEGIN IMMEDIATE` guarantees no other writer holds the lock during the update). This prevents two agents from simultaneously claiming the same task without any application-level locking.

**Alternatives considered**:
- `SELECT FOR UPDATE` — not supported in SQLite.
- Two-step SELECT then UPDATE in separate statements — creates a TOCTOU race window even inside the same transaction because another connection could insert between the read and the write.
- Application-level mutex — would serialize all tool calls across all connections, not just task operations; too coarse.

**How to apply**: In `take_task`, open a transaction with `pool.begin()`, issue the `UPDATE ... RETURNING` query, and commit. If zero rows are returned, no pending task was available.

---

## 2. `get_history` Query Shape

**Decision**: Query the `messages` table for all rows where `sender = agent OR receiver = agent`, ordered by `sent_at ASC`. Add a synthetic `direction` field (`"sent"` / `"received"`) in the Rust response struct, not in the DB.

**Rationale**: The spec requires "type (sent/received), content, and timestamp." The existing `messages` table already stores `sender`, `receiver`, `content`, `sent_at`, and `thread_id`. No schema change is needed for history; the direction is derived at query time from whether the agent matches `sender` or `receiver`.

**Alternatives considered**:
- Storing history in a separate table — unnecessary duplication; the `messages` table is the source of truth, except that `receive_messages` deletes messages on read. This means history will reflect only messages still in the mailbox, not consumed ones. **This is a key constraint**: `get_history` cannot reconstruct consumed messages. The spec assumption ("history includes mailbox messages") is consistent with what is stored — agents are expected to use history for context that is still in the DB, not as a full audit log of consumed messages. This is acceptable per spec scope.
- Adding an `events` audit table — out of scope per spec (Assumption: "History includes mailbox messages (sent/received threads); any additional event types are out of scope").

**How to apply**: In `get_history`, run:
```sql
SELECT id, sender, receiver, content, sent_at, thread_id
FROM messages
WHERE sender = ? OR receiver = ?
ORDER BY sent_at ASC
```
Map to a `HistoryEntry` struct with `direction: "sent"` when `sender == agent`, else `"received"`.

---

## 3. KV Store Value Type

**Decision**: Store values as `TEXT` in SQLite (JSON serialized to string). Return as raw JSON string to the caller. The `serde_json::Value` type is used at the Rust boundary.

**Rationale**: SQLite has a `JSON` affinity but stores it as `TEXT` internally. Storing serialized JSON as `TEXT` is idiomatic for SQLite + sqlx. The spec says "values are stored and returned as JSON, allowing structured data natively."

**Alternatives considered**:
- SQLite's `json()` function for validation on insert — provides DB-level validation but adds complexity with no benefit since sqlx/serde already validates at the Rust layer.
- `BLOB` storage — no benefit over `TEXT` for JSON.

---

## 4. No New Crate Dependencies

**Decision**: All seven new tools can be implemented with the existing dependency set (sqlx, serde_json, uuid, anyhow, rmcp, schemars).

**Rationale**: `serde_json::Value` handles arbitrary JSON values for the KV store. `uuid` v4 handles task IDs. No additional crates needed, consistent with Principle V.

---

## 5. Task Status State Machine

**Decision**:

```
pending → in-progress → completed  (terminal)
                     → failed → pending (via requeue_task)
```

Enforcement:
- `take_task`: only claims `status = 'pending'` rows.
- `complete_task` / `fail_task`: only apply to rows where `status = 'in-progress' AND owner_agent = ?`.
- `requeue_task`: only applies to rows where `status = 'failed'`; sets `status = 'pending'`, clears `owner_agent`, `failure_reason`.
- Attempting to requeue `completed` or `in-progress` tasks → structured MCP error.

**Alternatives considered**:
- Allowing any agent to requeue — spec says "any agent calls requeue"; this is by design (no ownership check on requeue).
- Re-queueing completed tasks — explicitly rejected by spec ("completed tasks are terminal").
