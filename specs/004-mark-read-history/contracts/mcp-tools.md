# MCP Tool Contracts: Mark Messages as Read with Full History Access

**Feature**: 004-mark-read-history  
**Phase**: 1 — Design  
**Format**: MCP tool input/output schemas (informal; matches `schemars`-generated JSON Schema)

Only tools whose **behaviour or output shape changes** are documented here.

---

## `receive_messages` — changed behaviour, same output shape

**Input** (unchanged):
```json
{
  "receiver": "string (non-empty)",
  "thread_id": "string | null"
}
```

**Behaviour change**:
- Before: fetches all rows for `receiver` (optionally filtered by `thread_id`), then deletes them.
- After: fetches rows where `read = 0` for `receiver` (optionally filtered by `thread_id`), then marks them `read = 1`.

**Output** (unchanged shape):
```json
[
  {
    "id": "uuid",
    "sender": "string",
    "content": "string",
    "sent_at": "ISO-8601",
    "thread_id": "string | null"
  }
]
```

**Edge cases**:
- If no unread messages exist: returns `[]` (same as before).
- Calling twice for the same receiver: second call returns `[]` (messages were marked read on first call).

---

## `get_history` — new `read` field in output

**Input** (unchanged):
```json
{
  "agent": "string (non-empty)"
}
```

**Behaviour change**:
- Before: returned only messages still in the store (read/consumed messages were deleted and invisible).
- After: returns ALL messages for the agent (read and unread), since nothing is deleted.

**Output** (new `read` field added):
```json
[
  {
    "id": "uuid",
    "direction": "sent | received",
    "sender": "string",
    "receiver": "string",
    "content": "string",
    "sent_at": "ISO-8601",
    "thread_id": "string | null",
    "read": true | false
  }
]
```

**Ordering**: chronological, oldest first (`ORDER BY sent_at ASC`).

**Edge cases**:
- Agent with no messages: returns `[]`.
- Unknown agent: returns `[]` (no error).
- Message sent by this agent to another: `direction = "sent"`, `read` reflects whether the *receiver* has consumed it — but since `read` is set by the receiver via `receive_messages`, a sent message will show `read = false` until the recipient calls `receive_messages`. This is correct and expected.

---

## `send_and_wait` — internal change only, output shape unchanged

No change to input or output contract. The consumed reply message is now marked `read = 1` instead of deleted. External callers see no difference.

---

## Unchanged tools

`send_message`, `register_agent`, `list_agents`, `broadcast`, `get_value`, `set_value`, `create_task`, `take_task`, `complete_task`, `fail_task`, `requeue_task` — no changes to input, output, or behaviour.
