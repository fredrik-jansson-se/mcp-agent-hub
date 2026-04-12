# MCP Tool Contract: wait_for_message (updated)

**Tool name**: `wait_for_message`  
**Version introduced**: 0.1.0 (branch 001-mcp-mailbox-server)  
**Updated**: 0.4.0 (branch 006-wait-timeout-stats) — `timeout_seconds` parameter added

## Description

Retrieve and consume all unread messages for a named receiver, oldest-first. Polls until at least one message is available or the timeout elapses. Optionally filtered by `thread_id`.

## Input Schema

```json
{
  "type": "object",
  "required": ["receiver"],
  "properties": {
    "receiver": {
      "type": "string",
      "description": "The name or identifier of the recipient to fetch messages for."
    },
    "thread_id": {
      "type": "string",
      "description": "Optional filter: return only messages with this thread_id."
    },
    "timeout_seconds": {
      "type": "integer",
      "minimum": 1,
      "maximum": 300,
      "description": "How long to wait for messages in seconds (1–300). Defaults to 30 if omitted."
    }
  }
}
```

## Success Response

`CallToolResult::success` with a single text content item containing a JSON array of message objects. Returns an empty array `[]` when the timeout elapses with no messages.

```json
[
  {
    "id": "3f7a9b...",
    "sender": "carol",
    "content": "Task done.",
    "sent_at": "2026-04-12T10:00:00Z",
    "thread_id": "req-42"
  }
]
```

## Error Responses

| Condition | Error text |
|-----------|-----------|
| `receiver` is empty | `"receiver must be non-empty"` |
| `timeout_seconds` is 0 or > 300 | `"timeout_seconds must be between 1 and 300"` |
| DB error | `"<sqlx error message>"` |

## Behaviour

1. Validates `receiver` is non-empty.
2. Validates `timeout_seconds` range if provided; defaults to 30 if omitted.
3. Polls the `messages` table every 250 ms (WHERE `read = 0`, optionally AND `thread_id = ?`) inside `tokio::time::timeout`.
4. When messages are found: marks them `read = 1`, returns the list.
5. When timeout fires with no messages: returns `[]` (success, not an error).

## Backwards Compatibility

Existing callers that omit `timeout_seconds` continue to work; the effective default is 30 seconds.
