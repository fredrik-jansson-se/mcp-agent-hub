# MCP Tool Contract: list_tasks

**Tool name**: `list_tasks`  
**Defined in**: `src/lib.rs` (method on `MailboxServer`)  
**Feature branch**: `008-list-tasks`

---

## Input Schema

```json
{
  "type": "object",
  "properties": {
    "status": {
      "type": ["string", "null"],
      "description": "Filter by task status. One of: pending, in-progress, completed, failed. Omit or set to null to return all tasks.",
      "enum": ["pending", "in-progress", "completed", "failed", null]
    }
  },
  "required": []
}
```

---

## Success Response

Returns a JSON array of task objects, ordered by `created_at` descending (newest first).

```json
[
  {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "description": "Process invoice batch #42",
    "status": "pending",
    "owner_agent": null,
    "result": null,
    "failure_reason": null,
    "created_at": "2026-04-13T10:00:00Z",
    "updated_at": "2026-04-13T10:00:00Z"
  }
]
```

Returns `[]` (empty JSON array) when no tasks match — never an error for an empty result set.

**Note**: `metadata` is intentionally omitted from the response to keep payload size manageable (per spec assumption).

---

## Error Responses

### Invalid status value

Returned when `status` is a non-null string that is not one of the four valid values, including empty string `""`.

```
Error: invalid status "unknown"; valid values are: pending, in-progress, completed, failed
```

All errors are returned as `CallToolResult::error(...)` (structured MCP tool error), never as panics or server exits.

---

## Invariants

- **FR-002**: Only tasks whose `status` exactly matches the supplied value are returned.
- **FR-003**: When `status` is omitted or null, all tasks are returned.
- **FR-005**: An empty list is a success response, not an error.
- **FR-006**: Unrecognized status values (including `""`) return a structured error.
- **FR-009**: Results are ordered `created_at DESC`.
