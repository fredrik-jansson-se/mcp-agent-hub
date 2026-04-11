# MCP Tool Contracts

This server exposes two MCP tools over **Streamable HTTP** transport (MCP 2025).

The server listens on `0.0.0.0:8080` by default. The MCP endpoint is at `/mcp`.

---

## Tool: `send_message`

Stores a message from a sender to a named receiver's mailbox.

### Input Schema

```json
{
  "type": "object",
  "properties": {
    "sender": {
      "type": "string",
      "description": "The name or identifier of the message sender"
    },
    "receiver": {
      "type": "string",
      "description": "The name or identifier of the intended recipient"
    },
    "content": {
      "type": "string",
      "description": "The message body"
    }
  },
  "required": ["sender", "receiver", "content"]
}
```

### Output

Returns a single `TextContent` item on success:

```json
[
  {
    "type": "text",
    "text": "Message sent"
  }
]
```

### Error Cases

| Condition                              | Response                                                        |
|----------------------------------------|-----------------------------------------------------------------|
| `sender`, `receiver`, or `content` is empty | Tool error: `"sender, receiver, and content must be non-empty"` |
| Database error                         | Tool error with DB error message                               |

---

## Tool: `receive_messages`

Retrieves all messages addressed to a named receiver, ordered by `sent_at` ascending (oldest first).

### Input Schema

```json
{
  "type": "object",
  "properties": {
    "receiver": {
      "type": "string",
      "description": "The name or identifier of the recipient to fetch messages for"
    }
  },
  "required": ["receiver"]
}
```

### Output

Returns a single `TextContent` item containing a JSON array of messages:

```json
[
  {
    "type": "text",
    "text": "[{\"id\":\"550e8400-e29b-41d4-a716-446655440000\",\"sender\":\"alice\",\"content\":\"hello\",\"sent_at\":\"2026-04-11T10:00:00Z\"}]"
  }
]
```

Each message object:

| Field      | Type   | Description                      |
|------------|--------|----------------------------------|
| `id`       | string | UUID v4 of the message           |
| `sender`   | string | Name/identifier of the sender    |
| `content`  | string | Message body                     |
| `sent_at`  | string | ISO 8601 UTC timestamp           |

Returns an empty JSON array `[]` when no messages exist for the receiver (success, not an error).

### Error Cases

| Condition                  | Response                                |
|----------------------------|-----------------------------------------|
| `receiver` is empty        | Tool error: `"receiver must be non-empty"` |
| Database error             | Tool error with DB error message        |

---

## Server Info

| Field         | Value                       |
|---------------|-----------------------------|
| Name          | `mcp-mailbox`               |
| Version       | `0.1.0`                     |
| Transport     | Streamable HTTP at `/mcp`   |
| Protocol      | MCP 2024-11-05              |
| Default Port  | `8080`                      |
