# Research: Wait Timeout and Mailbox Stats

**Branch**: `006-wait-timeout-stats` | **Date**: 2026-04-12

## Polling Strategy for `wait_for_message`

**Decision**: Reuse the 250 ms polling loop pattern from `send_and_wait`, wrapped in `tokio::time::timeout`.

**Rationale**: `wait_for_message` currently does a one-shot SELECT and returns immediately. Adding a polling loop (same as `send_and_wait`) gives it bounded-wait semantics with no new dependencies and consistent behaviour across the two tools. The 250 ms interval is already proven in the codebase.

**Alternatives considered**:
- `tokio::sync::Notify` / `watch`: requires a server-side broadcast infrastructure for every write to `messages`; adds complexity with no throughput benefit for this use case.
- `tokio::sync::oneshot` (like `ask_human`): only works when exactly one producer is expected; `wait_for_message` can accept from any sender so a broadcast mechanism would be required, increasing complexity.
- 100 ms interval: lower latency but 2.5× more DB queries; not justified for interactive agent coordination.

**Pattern** (mirroring `send_and_wait`):
```rust
let poll_result = tokio::time::timeout(
    Duration::from_secs(u64::from(timeout)),
    async {
        loop {
            // fetch unread messages for receiver (with optional thread_id filter)
            let msgs = fetch_messages(&pool, &receiver, thread_id.as_deref()).await?;
            if !msgs.is_empty() {
                mark_read(&pool, &receiver, thread_id.as_deref()).await?;
                return Ok(msgs);
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    },
)
.await;
```

On timeout the tool returns an empty list (not an error), matching FR-003.

---

## `get_stats` SQL Queries

**Decision**: Two independent queries — one for unread mailbox depths, one for task status counts. No JOIN or CTE needed.

**Rationale**: The two result sets (`mailboxes` and `tasks`) come from different tables with unrelated schemas. Two focused queries are simpler, faster to explain, and independently testable.

**Query 1 — unread mailbox depths**:
```sql
SELECT receiver, COUNT(*) AS cnt
FROM messages
WHERE read = 0
GROUP BY receiver
ORDER BY receiver
```
Recipients with zero unread messages are naturally absent (WHERE filters them out).

**Query 2 — task counts by status**:
```sql
SELECT status, COUNT(*) AS cnt
FROM tasks
GROUP BY status
```
Returns only statuses that have at least one task; callers should treat missing statuses as zero.

**Alternatives considered**:
- Single CTE with UNION ALL: possible but harder to read; the result shapes are different anyway so they'd need to be parsed separately.
- Returning all four task statuses always (LEFT JOIN against a values list): adds complexity; the spec does not require zero-count statuses to be present.

---

## `get_stats` Return Type

**Decision**: A concrete Rust struct `GetStatsResponse` with three fields: `mailboxes: std::collections::HashMap<String, i64>`, `tasks: std::collections::HashMap<String, i64>`, `note: String`. Serialized to JSON as a `CallToolResult::success` text payload.

**Rationale**: Matches the structured-object contract specified in the clarifications. `HashMap<String, i64>` serialises to a JSON object, which is the natural representation for "name → count" maps. `i64` accommodates SQLite's `COUNT(*)` return type via sqlx.

**Note text** (static, per FR-007):
> "A non-zero mailbox depth usually means the recipient is not currently listening, or the message was sent to the wrong recipient name."

---

## Backwards Compatibility of `wait_for_message`

**Decision**: `timeout_seconds` is `Option<u32>` with a default of 30 s applied in the handler. Existing callers that omit the field continue to work (JSON deserialisation of `null` / absent field → `None`).

**Rationale**: SC-003 requires zero-breakage for existing callers. `Option<u32>` with a schemars `#[schemars(default)]` annotation keeps the JSON Schema optional while the handler fills in the default.

**Validation**: `timeout_seconds = 0` or `> 300` → MCP tool error (FR-004). `None` → treated as 30 (FR-002).
