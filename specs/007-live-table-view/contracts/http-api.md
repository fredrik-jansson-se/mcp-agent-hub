# HTTP API Contract: Live Data Table Endpoints

Feature: `007-live-table-view`

These endpoints are new. Existing endpoints (`/api/questions`, `/api/questions/events`,
`/api/questions/{id}/answer`) are unchanged.

---

## Common Response Envelope

All five endpoints return the same JSON envelope:

```json
{
  "rows": [ <entity objects> ],
  "total": <integer — total row count in the table>
}
```

`rows` contains at most 50 items, sorted by the most recently updated/created timestamp
descending. `total` is the unfiltered count from the underlying table.

**On error** (database failure):

```json
HTTP 500
{ "error": "<message>" }
```

---

## GET /api/data/agents

Returns all registered agents.

**Response rows** (each object):
```json
{
  "name": "agent-alpha",
  "capabilities": "[\"task-runner\",\"reporter\"]",
  "registered_at": "2026-04-13T10:00:00Z"
}
```

`capabilities` is a JSON array serialised as a string (matches the database storage format).
The client parses it for display.

---

## GET /api/data/messages

Returns the most recent messages across all mailboxes.

**Response rows** (each object):
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "sender": "agent-alpha",
  "receiver": "agent-beta",
  "content": "Please process task X",
  "sent_at": "2026-04-13T10:01:00Z",
  "read": false,
  "thread_id": "thread-42"
}
```

`thread_id` may be `null`.

---

## GET /api/data/kv

Returns the most recently updated KV store entries.

**Response rows** (each object):
```json
{
  "key": "coordinator.last-run",
  "value": "\"2026-04-13T10:00:00Z\"",
  "updated_at": "2026-04-13T10:00:00Z"
}
```

`value` is a JSON-serialised string (the raw stored value).

---

## GET /api/data/tasks

Returns the most recently updated tasks.

**Response rows** (each object):
```json
{
  "id": "660e8400-e29b-41d4-a716-446655440001",
  "description": "Summarise quarterly report",
  "status": "in-progress",
  "owner_agent": "agent-alpha",
  "created_at": "2026-04-13T09:50:00Z",
  "updated_at": "2026-04-13T10:01:30Z"
}
```

`owner_agent` may be `null` (for pending tasks).
`status` is one of: `pending`, `in-progress`, `completed`, `failed`.

---

## GET /api/data/questions

Returns the most recently submitted questions (summary view, distinct from interactive panel).

**Response rows** (each object):
```json
{
  "id": "770e8400-e29b-41d4-a716-446655440002",
  "question_text": "Should I proceed with the deployment?",
  "status": "pending",
  "submitted_at": "2026-04-13T10:02:00Z"
}
```

`status` is one of: `pending`, `answered`, `timed-out`.
