# Tool Contracts: MCP Outstanding Issues

## New Tools

### deregister_agent (US4)

**Input**:
```json
{
  "name": "string (required, non-empty)"
}
```

**Success response** (agent found and removed):
```
"Agent '{name}' deregistered"
```

**Error responses**:
- Empty name: `CallToolResult::error` — `"name must be non-empty"`
- Agent not found: `CallToolResult::error` — `"Agent '{name}' not found"`

---

### get_task (US5)

**Input**:
```json
{
  "task_id": "string (required, non-empty)"
}
```

**Success response** (task found):
```json
{
  "id": "string",
  "description": "string",
  "metadata": "string | null",
  "status": "pending | in-progress | completed | failed",
  "owner_agent": "string | null",
  "required_capabilities": "string (JSON array)",
  "result": "string | null",
  "failure_reason": "string | null",
  "created_at": "string (ISO 8601)",
  "updated_at": "string (ISO 8601)"
}
```

**Success response** (task not found — NOT an error):
```
"not found"
```

**Error responses**:
- Empty task_id: `CallToolResult::error` — `"task_id must be non-empty"`

---

## Modified Tools

### get_history (US2)

**Input** (extended):
```json
{
  "agent": "string (required, non-empty)",
  "role": "\"sender\" | \"receiver\" (optional)",
  "thread_id": "string (optional, non-empty if provided)"
}
```

**Behavior**:
- `role` absent: return messages where agent is sender OR receiver (existing behavior)
- `role = "sender"`: return only messages where agent is the sender
- `role = "receiver"`: return only messages where agent is the receiver
- `thread_id` present: add `AND thread_id = ?` to the WHERE clause
- Filters are combinable

**Error responses**:
- Empty agent: `CallToolResult::error` — `"agent must be non-empty"`
- Invalid role: `CallToolResult::error` — `"role must be \"sender\" or \"receiver\""`

---

### create_task (US3)

**Input** (extended):
```json
{
  "description": "string (required, non-empty)",
  "metadata": "any JSON (optional)",
  "required_capabilities": ["string", ...] (optional, defaults to [])"
}
```

**Behavior**:
- Duplicate entries in `required_capabilities` are de-duplicated before storage
- Stored as a JSON array string in the `required_capabilities` column

---

### claim_task (US3)

**Input** (extended):
```json
{
  "agent": "string (required, non-empty)",
  "capabilities": ["string", ...] (optional, defaults to [])"
}
```

**Behavior**:
- Only claims tasks where `task.required_capabilities ⊆ agent.capabilities`
- Empty/absent `capabilities` → only tasks with empty `required_capabilities` are eligible
- Claims oldest eligible pending task (by `created_at ASC`)
- Returns `"No tasks available"` (success) when no eligible task exists

---

### register_agent (US4)

**Response** (updated):
- Now includes `last_seen` timestamp in confirmation message (or in a JSON response if format is changed)
- Note: current response is text — the `last_seen` timestamp is exposed via `list_agents` (per FR-015)

---

### list_agents (US4)

**Output** (extended per agent entry):
```json
{
  "name": "string",
  "capabilities": ["string", ...],
  "registered_at": "string (ISO 8601)",
  "last_seen": "string | null (ISO 8601)"
}
```
