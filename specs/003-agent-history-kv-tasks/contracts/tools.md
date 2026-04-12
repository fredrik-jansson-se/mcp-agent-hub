# MCP Tool Contracts: Agent History, Key-Value Store, and Task Management

**Format**: Each tool is an MCP tool call exposed via `rmcp`. All inputs are validated at the tool boundary before any database interaction. All responses use the `CallToolResult` envelope (success or error).

---

## `get_history`

**Description**: Return all messages sent or received by the calling agent, in chronological order.

**Input Schema**:
```json
{
  "type": "object",
  "required": ["agent"],
  "properties": {
    "agent": {
      "type": "string",
      "description": "The agent whose history to retrieve (non-empty)."
    }
  }
}
```

**Success Response** (JSON array of history entries):
```json
[
  {
    "id": "uuid",
    "direction": "sent | received",
    "sender": "string",
    "receiver": "string",
    "content": "string",
    "sent_at": "ISO-8601 UTC",
    "thread_id": "string | null"
  }
]
```

**Error Responses**:
- `agent must be non-empty` — validation failure
- DB error string on unexpected failure

**Notes**: Returns an empty array (not an error) when the agent has no history. Includes only messages still present in the mailbox (consumed messages are not tracked). All entries ordered oldest-first by `sent_at`.

---

## `get_value`

**Description**: Retrieve a JSON value from the global key-value store by key.

**Input Schema**:
```json
{
  "type": "object",
  "required": ["key"],
  "properties": {
    "key": {
      "type": "string",
      "description": "The lookup key (non-empty)."
    }
  }
}
```

**Success Response** (one of):
- The stored JSON value as a text string (any valid JSON: object, array, string, number, boolean, null)
- `"not found"` — when no value is stored for the key (not an error)

**Error Responses**:
- `key must be non-empty` — validation failure
- DB error string on unexpected failure

---

## `set_value`

**Description**: Store a JSON value under a key in the global key-value store (overwrites existing).

**Input Schema**:
```json
{
  "type": "object",
  "required": ["key", "value"],
  "properties": {
    "key": {
      "type": "string",
      "description": "The storage key (non-empty)."
    },
    "value": {
      "description": "Any valid JSON value to store."
    }
  }
}
```

**Success Response**: `"Value stored"` (text)

**Error Responses**:
- `key must be non-empty` — validation failure
- DB error string on unexpected failure

---

## `create_task`

**Description**: Create a new task in pending state, optionally with metadata.

**Input Schema**:
```json
{
  "type": "object",
  "required": ["description"],
  "properties": {
    "description": {
      "type": "string",
      "description": "Human-readable description of the work to be done (non-empty)."
    },
    "metadata": {
      "description": "Optional JSON value with additional task context."
    }
  }
}
```

**Success Response**: JSON object:
```json
{ "task_id": "uuid" }
```

**Error Responses**:
- `description must be non-empty` — validation failure
- DB error string on unexpected failure

---

## `take_task`

**Description**: Atomically claim the oldest pending task and assign it to the calling agent.

**Input Schema**:
```json
{
  "type": "object",
  "required": ["agent"],
  "properties": {
    "agent": {
      "type": "string",
      "description": "The agent claiming the task (non-empty)."
    }
  }
}
```

**Success Response** (one of):
- JSON object representing the claimed task (same shape as `Task` in data-model.md)
- `"No tasks available"` — when no pending tasks exist (not an error)

**Error Responses**:
- `agent must be non-empty` — validation failure
- DB error string on unexpected failure

**Atomicity guarantee**: At most one agent successfully claims any given task even under concurrent calls.

---

## `complete_task`

**Description**: Mark an in-progress task as completed. Only the owning agent may complete its own task.

**Input Schema**:
```json
{
  "type": "object",
  "required": ["agent", "task_id"],
  "properties": {
    "agent": {
      "type": "string",
      "description": "The agent completing the task (non-empty); must be the task owner."
    },
    "task_id": {
      "type": "string",
      "description": "UUID of the task to complete (non-empty)."
    },
    "result": {
      "description": "Optional JSON value representing the task output."
    }
  }
}
```

**Success Response**: `"Task completed"` (text)

**Error Responses**:
- `agent must be non-empty` / `task_id must be non-empty` — validation failures
- `"Task not found or not owned by this agent in in-progress state"` — ownership or state check failed
- DB error string on unexpected failure

---

## `fail_task`

**Description**: Mark an in-progress task as failed with a reason. Only the owning agent may fail its own task.

**Input Schema**:
```json
{
  "type": "object",
  "required": ["agent", "task_id", "reason"],
  "properties": {
    "agent": {
      "type": "string",
      "description": "The agent failing the task (non-empty); must be the task owner."
    },
    "task_id": {
      "type": "string",
      "description": "UUID of the task to fail (non-empty)."
    },
    "reason": {
      "type": "string",
      "description": "Human-readable failure reason (non-empty)."
    }
  }
}
```

**Success Response**: `"Task failed"` (text)

**Error Responses**:
- `agent must be non-empty` / `task_id must be non-empty` / `reason must be non-empty` — validation failures
- `"Task not found or not owned by this agent in in-progress state"` — ownership or state check failed
- DB error string on unexpected failure

---

## `requeue_task`

**Description**: Transition a failed task back to pending so any agent can retry it.

**Input Schema**:
```json
{
  "type": "object",
  "required": ["task_id"],
  "properties": {
    "task_id": {
      "type": "string",
      "description": "UUID of the failed task to requeue (non-empty)."
    }
  }
}
```

**Success Response**: `"Task requeued"` (text)

**Error Responses**:
- `task_id must be non-empty` — validation failure
- `"Task not found or not in failed state"` — task does not exist or is not in failed state
- DB error string on unexpected failure

**Notes**: Only `failed` tasks can be requeued. Attempting to requeue a `completed` or `in-progress` task returns an error. The requeue operation clears `owner_agent` and `failure_reason`.
