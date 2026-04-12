# MCP Tool Contract: get_stats

**Tool name**: `get_stats`  
**Version introduced**: 0.4.0 (branch 006-wait-timeout-stats)

## Description

Return a diagnostic snapshot of the current system state: unread message counts per recipient and task counts per status. Useful for identifying stuck messages or inactive listeners.

## Input Schema

```json
{
  "type": "object",
  "properties": {}
}
```

No parameters required.

## Success Response

`CallToolResult::success` with a single text content item containing a JSON object.

```json
{
  "mailboxes": {
    "alice": 3,
    "bob": 1
  },
  "tasks": {
    "pending": 2,
    "in-progress": 1,
    "completed": 5,
    "failed": 1
  },
  "note": "A non-zero mailbox depth usually means the recipient is not currently listening, or the message was sent to the wrong recipient name."
}
```

**Field semantics**:

| Field | Type | Description |
|-------|------|-------------|
| `mailboxes` | `{ [recipient: string]: number }` | Unread (`read = 0`) message count per recipient. Recipients with zero unread are omitted. |
| `tasks` | `{ [status: string]: number }` | Task count per lifecycle status. Statuses with zero tasks are omitted. |
| `note` | `string` | Static advisory string (constant across calls). |

## Error Responses

| Condition | Error text |
|-----------|-----------|
| DB error on either query | `"<sqlx error message>"` |

## Behaviour

1. Executes `SELECT receiver, COUNT(*) FROM messages WHERE read = 0 GROUP BY receiver` to build the `mailboxes` map.
2. Executes `SELECT status, COUNT(*) FROM tasks GROUP BY status` to build the `tasks` map.
3. Combines both maps with the static `note` string into `GetStatsResponse`.
4. Serialises to JSON and returns as `CallToolResult::success`.

This tool is read-only and does not modify any state.
