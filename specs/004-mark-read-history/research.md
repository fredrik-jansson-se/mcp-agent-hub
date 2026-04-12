# Research: Mark Messages as Read with Full History Access

**Feature**: 004-mark-read-history  
**Phase**: 0 — Research  
**Status**: Complete — no NEEDS CLARIFICATION items found

## Summary

All implementation decisions are directly derivable from the existing codebase and spec. No external research was needed.

---

## Decision 1: Soft-delete strategy (mark-as-read vs. archive table)

**Decision**: Add a `read INTEGER NOT NULL DEFAULT 0` column to the existing `messages` table. Replace `DELETE` statements in `receive_messages` and `send_and_wait` with `UPDATE messages SET read = 1`.

**Rationale**: The messages table already has the full schema (id, sender, receiver, content, sent_at, thread_id). Adding one column is the minimal change. A separate archive table would add join complexity for no benefit at this scale.

**Alternatives considered**:
- Separate `read_messages` table: rejected — duplicates schema, complicates `get_history` query, no advantage given single-process SQLite.
- `deleted_at TIMESTAMP` soft-delete column: rejected — feature requires binary read/unread; a timestamp is unnecessary data.

---

## Decision 2: `receive_messages` filter — unread only vs. all messages

**Decision**: `receive_messages` continues to return only unread messages (`WHERE read = 0`), then marks them as read. This preserves consume-on-read semantics without deleting.

**Rationale**: If `receive_messages` returned all messages (read + unread), agents would re-process already-consumed messages on every call. The "mark as read" approach is the standard mailbox pattern for soft-delete.

**Alternatives considered**:
- Return all messages always: rejected — breaks existing consumer behaviour; agents would receive duplicate messages.

---

## Decision 3: `HistoryEntry` shape — add `read` field

**Decision**: Add `read: bool` to `HistoryEntry`. The `Message` struct used by `receive_messages` does NOT need a `read` field (all returned messages are freshly marked read; the status is implicit).

**Rationale**: `get_history` is the explicit consumer of read status per FR-006. `receive_messages` callers have no use for the field — they just consumed those messages.

**Alternatives considered**:
- Add `read` to `Message` too: rejected — unnecessary; `receive_messages` return value doesn't require it per spec.

---

## Decision 4: `send_and_wait` consume behaviour

**Decision**: Replace `DELETE FROM messages WHERE id = ?` in the `send_and_wait` poll loop with `UPDATE messages SET read = 1 WHERE id = ?`.

**Rationale**: Consumed reply messages are part of the agent's history and should persist. Consistent with FR-001.

---

## No unknowns remaining

All NEEDS CLARIFICATION items resolved. Proceeding to Phase 1.
