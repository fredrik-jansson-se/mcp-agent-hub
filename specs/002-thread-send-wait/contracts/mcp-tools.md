# MCP Tool Contracts: Thread ID, Send-and-Wait & Agent Registry

**Feature**: `002-thread-send-wait` | **Date**: 2026-04-12

All tools are exposed over the MCP protocol via `rmcp`. Each tool declares a
JSON Schema for its input arguments. Responses use the MCP CallToolResult
envelope (success or error).

---

## Modified Tools

### `send_message`

**Change**: `thread_id` parameter added (optional).

**Input schema**:
```json
{
  "type": "object",
  "required": ["sender", "receiver", "content"],
  "properties": {
    "sender":    { "type": "string", "description": "Message sender identifier" },
    "receiver":  { "type": "string", "description": "Message recipient identifier" },
    "content":   { "type": "string", "description": "Message body" },
    "thread_id": { "type": "string", "description": "Optional thread grouping identifier (non-empty)" }
  }
}
```

**Success response**: `"Message sent"`

**Error cases**:
- `sender`, `receiver`, or `content` is empty → tool error
- `thread_id` is present but empty string → tool error

---

### `receive_messages`

**Changes**: `thread_id` filter parameter added (optional); returned message
objects now include `thread_id` field; messages are consumed (deleted) on return.

**Input schema**:
```json
{
  "type": "object",
  "required": ["receiver"],
  "properties": {
    "receiver":  { "type": "string", "description": "Recipient to fetch messages for" },
    "thread_id": { "type": "string", "description": "Optional filter: return only messages with this thread_id" }
  }
}
```

**Success response**: JSON array of message objects:
```json
[
  {
    "id": "uuid-v4",
    "sender": "string",
    "content": "string",
    "sent_at": "ISO-8601",
    "thread_id": "string | null"
  }
]
```

**Behaviour**: All returned messages are deleted from the mailbox (consume-on-read).

**Error cases**:
- `receiver` is empty → tool error

---

## New Tools

### `send_and_wait`

**Description**: Send a message to a receiver, then block until a matching reply
arrives in the sender's mailbox (same `thread_id`) or the timeout elapses.

**Input schema**:
```json
{
  "type": "object",
  "required": ["sender", "receiver", "content", "thread_id", "timeout_seconds"],
  "properties": {
    "sender":          { "type": "string" },
    "receiver":        { "type": "string" },
    "content":         { "type": "string" },
    "thread_id":       { "type": "string", "description": "Required; must be non-empty" },
    "timeout_seconds": { "type": "integer", "minimum": 1, "maximum": 300 }
  }
}
```

**Success response**: JSON object of the consumed reply message (same shape as
a single element from `receive_messages`).

**Error cases**:
- `thread_id` is empty → tool error immediately
- `timeout_seconds` ≤ 0 or > 300 → tool error immediately
- No reply arrives within `timeout_seconds` → tool error: `"Timeout waiting for reply on thread <id>"`

**Polling behaviour**: Polls DB every 250 ms; atomic `DELETE … RETURNING` on
first match; only the oldest matching message is consumed.

---

### `register_agent`

**Description**: Register an agent by name with its capabilities. Upserts
(replaces) if the name already exists.

**Input schema**:
```json
{
  "type": "object",
  "required": ["name", "capabilities"],
  "properties": {
    "name":         { "type": "string", "description": "Agent identifier (case-sensitive)" },
    "capabilities": {
      "type": "array",
      "items": { "type": "string" },
      "description": "List of capability strings (may be empty)"
    }
  }
}
```

**Success response**: `"Agent '<name>' registered with <n> capabilities"`

**Error cases**:
- `name` is empty → tool error

---

### `list_agents`

**Description**: Return all registered agents and their capabilities.

**Input schema**:
```json
{ "type": "object", "properties": {} }
```
*(No arguments.)*

**Success response**: JSON array:
```json
[
  {
    "name": "string",
    "capabilities": ["string", "..."],
    "registered_at": "ISO-8601"
  }
]
```
Returns `[]` when no agents are registered (success, not error).

---

### `broadcast`

**Description**: Deliver a message to every registered agent's mailbox, excluding
the sender.

**Input schema**:
```json
{
  "type": "object",
  "required": ["sender", "content"],
  "properties": {
    "sender":  { "type": "string", "description": "Sender identifier (arbitrary string)" },
    "content": { "type": "string", "description": "Message body" }
  }
}
```

**Success response**: `"Message broadcast to <n> agents"`  
(Returns `"Message broadcast to 0 agents"` when no eligible recipients.)

**Behaviour**:
- Recipients = all registered agents where `name != sender`.
- Each recipient gets an individual message row (same storage model as
  `send_message`).
- `thread_id` is always `null` on broadcast messages (not supported in v1).

**Error cases**:
- `sender` is empty → tool error
- `content` is empty → tool error
