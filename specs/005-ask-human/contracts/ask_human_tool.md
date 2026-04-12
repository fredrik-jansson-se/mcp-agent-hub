# MCP Tool Contract: ask_human

**Tool name**: `ask_human`
**Version introduced**: 0.3.0 (branch 005-ask-human)

## Description

Submit a text question and block synchronously until the human answers via the web page or the timeout elapses.

## Input Schema

```json
{
  "type": "object",
  "required": ["question"],
  "properties": {
    "question": {
      "type": "string",
      "description": "The question text to present to the human operator. Must be non-empty."
    }
  }
}
```

## Success Response

`CallToolResult::success` with a single text content item containing the human's answer string.

```
"The project deadline is next Friday."
```

## Error Responses

| Condition | Error text |
|-----------|-----------|
| `question` is empty | `"question must be non-empty"` |
| DB insert fails | `"<sqlx error message>"` |
| Timeout reached | `"No answer received within <N> seconds"` |

## Behaviour

1. Validates that `question` is non-empty (MCP tool error if not).
2. Inserts a new row into the `questions` table with `status = 'pending'`.
3. Sends an SSE `question_added` event to all connected browser clients.
4. Creates a `tokio::sync::oneshot` channel; stores the sender in `AskHumanState::pending`.
5. Awaits the receiver under `tokio::time::timeout(timeout_duration)`:
   - **Answer received**: updates the question's `status` to `'answered'` in SQLite, sends SSE `question_answered` event, returns the answer text.
   - **Timeout**: removes the oneshot sender from the map (if still present), updates `status` to `'timed-out'` in SQLite, sends SSE `question_timed_out` event, returns an MCP tool error.
