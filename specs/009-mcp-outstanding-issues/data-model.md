# Data Model: MCP Outstanding Issues

## Entities

### Task (modified — US3, US5)

Stored in `tasks` table. **New field**: `required_capabilities`.

| Field | Type | Notes |
|-------|------|-------|
| id | TEXT PK | UUID v4 |
| description | TEXT NOT NULL | Human-readable work description |
| metadata | TEXT (JSON) | Optional arbitrary JSON payload |
| status | TEXT NOT NULL | `pending` \| `in-progress` \| `completed` \| `failed` |
| owner_agent | TEXT | Set on claim; NULL when pending |
| required_capabilities | TEXT NOT NULL DEFAULT `'[]'` | **NEW** — JSON array of required capability strings; empty means any agent may claim |
| result | TEXT (JSON) | Optional result payload set on completion |
| failure_reason | TEXT | Set on failure |
| created_at | TEXT | ISO 8601 timestamp |
| updated_at | TEXT | ISO 8601 timestamp; updated on every status change |

**Migration**: `0008_add_required_capabilities.sql`
```sql
ALTER TABLE tasks ADD COLUMN required_capabilities TEXT NOT NULL DEFAULT '[]';
```

**Rust struct changes** (`src/lib.rs`):
- Add `required_capabilities: String` to `Task` struct (stored as JSON string, serialized as `Vec<String>` via custom serializer — or kept as String and let agents parse it)
- Add `required_capabilities: Option<Vec<String>>` to `CreateTaskParams` (defaults to `[]` when absent)
- Add `capabilities: Option<Vec<String>>` to `TakeTaskParams` (renamed to `ClaimTaskParams`)

**Capability matching rule**: `required_capabilities ⊆ agent_capabilities`. A task with empty `required_capabilities` is claimable by any agent.

---

### Agent (modified — US4)

Stored in `agents` table. **New field**: `last_seen`.

| Field | Type | Notes |
|-------|------|-------|
| name | TEXT PK | Case-sensitive agent identifier |
| capabilities | TEXT NOT NULL DEFAULT `'[]'` | JSON array of capability strings |
| registered_at | TEXT NOT NULL | ISO 8601 timestamp of first registration (unchanged) |
| last_seen | TEXT | **NEW** — ISO 8601 timestamp updated on every `register_agent` call |

**Migration**: `0009_add_agent_last_seen.sql`
```sql
ALTER TABLE agents ADD COLUMN last_seen TEXT;
UPDATE agents SET last_seen = registered_at WHERE last_seen IS NULL;
```

**Rust struct changes** (`src/lib.rs`):
- Add `last_seen: Option<String>` to `AgentRow`
- Add `last_seen: Option<String>` to `AgentResponse` (surfaced in `list_agents` output)
- Update `register_agent` upsert to set `last_seen = strftime(...)` on every insert/update
- New `DeregisterAgentParams { name: String }` struct
- New `deregister_agent` tool method

---

### Message (modified — US2)

Stored in `messages` table. **No schema changes** — `thread_id` and `sender`/`receiver` columns already exist.

**Change**: `GetHistoryParams` gains two new optional fields:

| Field | Type | Notes |
|-------|------|-------|
| agent | String | Required — the agent whose messages to retrieve |
| role | Option\<String\> | **NEW** — `"sender"` or `"receiver"`; absent = both |
| thread_id | Option\<String\> | **NEW** — filter to a specific thread; absent = all threads |

**Validation**: `role` must be `"sender"`, `"receiver"`, or absent. Any other non-empty value returns a structured error.

---

### KV Entry (unchanged — US1)

Stored in `kv_store` table. No schema changes. The only fix is confirming the tool registration name `set_shared_value` is correct (and adding a test to verify end-to-end).

---

## New Tool Summary

| Tool | Story | Type | Description |
|------|-------|------|-------------|
| `deregister_agent` | US4 | New | Remove an agent from the registry by name |
| `get_task` | US5 | New | Fetch a single task by its ID |

## Modified Tool Summary

| Tool | Story | Change |
|------|-------|--------|
| `get_history` | US2 | Add `role` and `thread_id` optional filter parameters |
| `create_task` | US3 | Add `required_capabilities` optional parameter |
| `claim_task` | US3 | Add `capabilities` optional parameter; filter by capability superset |
| `register_agent` | US4 | Update `last_seen` on every upsert; include `last_seen` in response |
| `list_agents` | US4 | Include `last_seen` field in output |
