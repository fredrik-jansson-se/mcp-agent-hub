# Tasks: List Tasks by Status

**Input**: Design documents from `/specs/008-list-tasks/`
**Feature**: Add `list_tasks` MCP tool to `MailboxServer` in `src/lib.rs`

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1, US2)

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Understand existing code before making changes — no new files or migrations required.

- [X] T001 Read `src/lib.rs` to locate the existing `Task` struct, `MailboxServer` impl, and the pattern used by `create_task`/`claim_task` tool methods (input param structs, `#[tool]` attribute, `CallToolResult` returns)
- [X] T002 Read `migrations/0005_create_tasks.sql` to confirm the `tasks` table columns and `idx_tasks_status` index match the data model in `data-model.md`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Add the `ListTasksParams` input struct and wire it into the MCP tool registry — required before any story-specific SQL logic can be attached.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [X] T003 Add `ListTasksParams` struct to `src/lib.rs`: `pub struct ListTasksParams { pub status: Option<String> }` — derive `Debug, Deserialize, JsonSchema`, document the `status` field with its valid values and optional semantics
- [X] T004 Add the `list_tasks` method skeleton to the `MailboxServer` impl in `src/lib.rs` with `#[tool(description = "...")]` attribute, accepting `ListTasksParams`, returning `Result<CallToolResult>` — body returns an unimplemented error for now so it compiles

**Checkpoint**: `cargo clippy` passes; server compiles with the new tool registered.

---

## Phase 3: User Story 1 — Filter Tasks by Status (Priority: P1) 🎯 MVP

**Goal**: When `status` is `Some(s)`, validate `s` against the four known values and return only matching tasks ordered by `created_at DESC`.

**Independent Test**: Call `list_tasks(status="pending")` — verify only pending tasks are returned; call with `status="unknown"` — verify a structured error is returned.

### Implementation for User Story 1

- [X] T005 [US1] In the `list_tasks` method in `src/lib.rs`, add boundary validation: if `status` is `Some(s)` and `s` is not one of `["pending", "in-progress", "completed", "failed"]` (including empty string), return `CallToolResult::error(format!("invalid status \"{s}\"; valid values are: pending, in-progress, completed, failed"))` before any DB call
- [X] T006 [US1] Add the filtered SQL branch in `src/lib.rs`: when `status` is `Some(valid_s)`, execute `sqlx::query_as!(Task, "SELECT id, description, status, owner_agent, result, failure_reason, created_at, updated_at FROM tasks WHERE status = ? ORDER BY created_at DESC", valid_s)` against `self.db` and serialize the result vec to JSON, returning `CallToolResult::success(json_string)`
- [X] T007 [US1] Ensure the empty-result case for the filtered query returns `[]` (not an error) — verify the `Vec<Task>` serializes correctly to `"[]"` when empty

**Checkpoint**: User Story 1 fully functional — filter by status works, invalid status returns error, empty result returns `[]`.

---

## Phase 4: User Story 2 — Audit All Tasks Across All Statuses (Priority: P2)

**Goal**: When `status` is `None` (omitted or null), return all tasks from the `tasks` table ordered by `created_at DESC`.

**Independent Test**: Call `list_tasks` with no arguments — verify all tasks across all statuses are returned.

### Implementation for User Story 2

- [X] T008 [US2] Add the unfiltered SQL branch in `src/lib.rs`: when `status` is `None`, execute `sqlx::query_as!(Task, "SELECT id, description, status, owner_agent, result, failure_reason, created_at, updated_at FROM tasks ORDER BY created_at DESC")` against `self.db` and serialize the result vec to JSON, returning `CallToolResult::success(json_string)`
- [X] T009 [US2] Verify the empty-result case for the unfiltered query returns `[]` — same serialization path as the filtered branch

**Checkpoint**: User Stories 1 and 2 both work independently.

---

## Phase 5: Polish & Cross-Cutting Concerns

**Purpose**: Validation, version bump, and documentation.

- [X] T010 Run `cargo clippy` in `src/lib.rs` and fix any warnings introduced by the new struct and method
- [X] T011 Run `cargo test` and confirm no existing tests are broken
- [X] T012 Manually verify all six scenarios from `specs/008-list-tasks/quickstart.md` against a running server
- [X] T013 Bump the patch version in `Cargo.toml` (e.g. `0.x.y` → `0.x.(y+1)`)
- [X] T014 Update `README.md` to list `list_tasks` alongside the existing MCP tools, with its `status` parameter and valid values

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: No dependencies — start immediately
- **Phase 2 (Foundational)**: Depends on Phase 1 — BLOCKS Phase 3 and Phase 4
- **Phase 3 (US1)**: Depends on Phase 2 — can start once T003 and T004 are complete
- **Phase 4 (US2)**: Depends on Phase 2 — can start independently of Phase 3 once T004 is done (adds the else branch to the same method)
- **Phase 5 (Polish)**: Depends on Phase 3 and Phase 4 being complete

### Within Each Story

- T005 (validation) must complete before T006 (SQL branch) — guard clause first
- T006 and T007 are sequential — T007 verifies the serialization from T006
- T008 and T009 are sequential — same pattern as T006/T007

### Parallel Opportunities

- T001 and T002 (Phase 1 reads) can run in parallel
- Phase 3 (US1) and Phase 4 (US2) can be worked in parallel once Phase 2 is done, since they add different branches to the same method — coordinate to avoid merge conflicts

---

## Parallel Example: Phase 1

```
# These two reads can happen simultaneously:
Task: "Read src/lib.rs — find Task struct and tool method pattern"
Task: "Read migrations/0005_create_tasks.sql — confirm schema"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Read existing code
2. Complete Phase 2: Add `ListTasksParams` + method skeleton
3. Complete Phase 3: Implement filtered query + validation
4. **STOP and VALIDATE**: Test `list_tasks(status="pending")` and `list_tasks(status="unknown")`
5. Ship if US1 meets acceptance criteria

### Incremental Delivery

1. Phase 1 + 2 → skeleton compiles
2. Phase 3 (US1) → filtered queries + error handling work
3. Phase 4 (US2) → unfiltered query works
4. Phase 5 → clippy clean, tests pass, version bumped, README updated

---

## Notes

- No new migrations — `tasks` table and `idx_tasks_status` index already exist
- Two separate `sqlx::query_as!` macros (not dynamic SQL) — compile-time query verification
- `metadata` column intentionally excluded from the SELECT to keep response size small
- Status validation happens at tool boundary before any DB interaction (constitution principle IV)
- All errors returned as `CallToolResult::error(...)` — no panics
