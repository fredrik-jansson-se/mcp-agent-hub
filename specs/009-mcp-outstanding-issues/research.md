# Research: MCP Outstanding Issues

## Decision 1 — US1: set_shared_value tool registration name

**Question**: Is the tool currently registered as `set_shared_valuevalue` as the spec claims, or as `set_shared_value`?

**Finding**: The `rmcp-macros` `#[tool]` proc macro derives the tool name from the method name via `fn_ident.to_string()` (line 324 of `rmcp-macros-1.4.0/src/tool.rs`). The current method is named `set_shared_value`, so the registered tool name is already `set_shared_value`.

**Decision**: The code-level bug (wrong method name) appears to already be corrected in `src/lib.rs`. US1 requires: (a) confirming no explicit `name = "..."` attribute overrides exist (none found), (b) ensuring the protocol guide does not reference the old name (it does not), and (c) adding a test that calls `set_shared_value` via params and reads back via `get_shared_value`. The fix is additive (test only) — no source changes required unless runtime testing reveals the name is wrong.

**Alternatives considered**: Searching for explicit `name = "set_shared_valuevalue"` in `#[tool(...)]` attributes — none found.

---

## Decision 2 — US2: get_history filter parameters

**Question**: How should `role` and `thread_id` filters be applied to the existing SQL query?

**Finding**: The current `get_history` query is:
```sql
SELECT ... FROM messages WHERE sender = ? OR receiver = ? ORDER BY sent_at ASC
```
With `role` and `thread_id` filters, the query needs to conditionally add `AND sender = ?` or `AND receiver = ?` and `AND thread_id = ?`. In Rust/sqlx, conditional query building is idiomatic with `sqlx::QueryBuilder` or by branching into multiple `query!` calls.

**Decision**: Branch into multiple `query!` calls (4 variants: no-filter, role-only, thread_id-only, both). This keeps compile-time SQL verification from `sqlx::query!` and avoids the runtime overhead of `QueryBuilder`. Four branches is acceptable given the simple parameter space.

**Alternatives considered**: `QueryBuilder` — rejected because it loses compile-time `query!` checking and adds unnecessary complexity for only 2 optional parameters.

---

## Decision 3 — US3: Capability-scoped task claiming

**Question**: How to store and match `required_capabilities` on tasks vs. agent capabilities?

**Finding**: SQLite has no native array type. Capabilities are stored as JSON arrays (strings) in a TEXT column, consistent with how `agents.capabilities` is already stored. Matching "agent capabilities are a superset of task required_capabilities" must be done in application code after fetching the oldest pending task candidates.

**Decision**: Add `required_capabilities TEXT NOT NULL DEFAULT '[]'` column to `tasks` via migration 0008. In `claim_task`, use an application-side superset check: (1) deserialize task's `required_capabilities` and agent's `capabilities` parameter to `Vec<String>`, (2) check that every element of task's required set is in the agent's set (using a `HashSet` for O(1) lookup), (3) if not satisfied, skip that task and try the next. To handle the "skip" case cleanly, the implementation fetches the oldest `n` pending tasks and iterates until a match is found.

**Schema change**: `ALTER TABLE tasks ADD COLUMN required_capabilities TEXT NOT NULL DEFAULT '[]'` in migration `0008_add_required_capabilities.sql`.

**Alternatives considered**: Storing capabilities as comma-separated TEXT — rejected; JSON is already established in the codebase for `agents.capabilities`. SQLite JSON functions for in-database matching — rejected; adds complexity and loses portability of the type-safe Rust deserialization path.

---

## Decision 4 — US4: Agent deregistration and last_seen

**Question**: How should `last_seen` be added without breaking the existing `registered_at` usage in `AgentRow` / `AgentResponse`?

**Finding**: The current `agents` table has only `registered_at`, which is updated on every `register_agent` upsert (so it already acts as `last_seen`). The spec requires a field named `last_seen` in both `register_agent` response and `list_agents` output.

**Decision**: Add a new `last_seen TEXT` column via migration `0009_add_agent_last_seen.sql`. Update the `INSERT ... ON CONFLICT` upsert to also set `last_seen = strftime(...)`. Initialize existing rows: `UPDATE agents SET last_seen = registered_at WHERE last_seen IS NULL`. Update `AgentRow`, `AgentResponse`, and `list_agents` to include `last_seen`. The `registered_at` column is retained for historical purposes but not surfaced in tool outputs.

**deregister_agent implementation**: `DELETE FROM agents WHERE name = ?`. Check `rows_affected()` to distinguish found/not-found. Validate empty name at tool boundary.

**Alternatives considered**: Renaming `registered_at` → `last_seen` — SQLite `ALTER TABLE RENAME COLUMN` is supported since SQLite 3.25.0, which is available on Linux. However, `sqlx::query!` compile-time checks are tied to the column names; renaming would require updating all `AgentRow` references. Adding a new column is safer and more additive.

---

## Decision 5 — US5: Single task lookup by ID

**Question**: Should a "not found" response be a success or error result?

**Finding**: The spec explicitly states: "FR-018: `get_task` MUST return a 'not found' message (not a structured error) when no task with the given ID exists." This is consistent with the `get_shared_value` tool which returns `"not found"` as a success message when the key doesn't exist.

**Decision**: `get_task` returns `CallToolResult::error` only for empty `task_id`. For a valid but non-existent ID, it returns `CallToolResult::success(vec![Content::text("not found")])`. For a found task, it returns the serialized `Task` JSON.

**Implementation**: Simple `SELECT ... FROM tasks WHERE id = ?` with `fetch_optional`. No new migration needed — the `tasks` table already has all required fields.

---

## Decision 6 — No new crate dependencies

All five user stories can be implemented with existing dependencies: sqlx (migrations + queries), schemars (JSON Schema for new param structs), serde_json (capability list serialization/deserialization), and the standard library `HashSet` for capability matching. No new crates are needed.
