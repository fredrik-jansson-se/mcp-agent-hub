# Tasks: MCP Outstanding Issues — Bug Fixes and Feature Gaps

**Input**: Design documents from `/specs/009-mcp-outstanding-issues/`
**Prerequisites**: plan.md ✅, spec.md ✅, research.md ✅, data-model.md ✅, contracts/tools.md ✅, quickstart.md ✅

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story. All implementation changes are in `src/lib.rs` (single-file pattern) and `src/protocol_guide.rs`, plus two new migration files.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no conflicting changes)
- **[Story]**: Which user story this task belongs to (US1–US5)

---

## Phase 1: Setup (Baseline Verification)

**Purpose**: Confirm the existing project compiles cleanly before touching any code.

- [ ] T001 Run `cargo clippy && cargo test` against the current codebase and confirm zero errors before starting any changes

**Checkpoint**: Green baseline confirmed — changes can proceed.

---

## Phase 2: Foundational (Schema Migrations)

**Purpose**: Write the two new SQLite migrations that US3 and US4 depend on. These must exist before their corresponding Rust code is compiled (sqlx compile-time query verification).

- [ ] T002 [P] Create `migrations/0008_add_required_capabilities.sql` with `ALTER TABLE tasks ADD COLUMN required_capabilities TEXT NOT NULL DEFAULT '[]'`
- [ ] T003 [P] Create `migrations/0009_add_agent_last_seen.sql` with `ALTER TABLE agents ADD COLUMN last_seen TEXT` followed by `UPDATE agents SET last_seen = registered_at WHERE last_seen IS NULL`

**Checkpoint**: Both migrations in place — US3 and US4 Rust code can now reference the new columns.

---

## Phase 3: User Story 1 — Fix set_shared_value Tool Name (Priority: P1) 🎯 MVP

**Goal**: Confirm `set_shared_value` is correctly registered and add a round-trip integration test to prevent regression.

**Independent Test**: Call `set_shared_value(key="x", value="y")`, then `get_shared_value(key="x")` — retrieved value must equal `"y"`. Verify the old name `set_shared_valuevalue` is not reachable.

**Note**: Research confirmed the code-level bug is already corrected (the `#[tool]` proc macro derives the name from the method name `set_shared_value`). US1 deliverable is the regression test only.

- [ ] T004 [US1] Add integration test `test_set_shared_value_round_trip` in `tests/` that stores a value via `set_shared_value`, reads it back via `get_shared_value`, and asserts equality; also assert the old misspelled name is absent from the tool listing

**Checkpoint**: US1 fully functional and protected by test — `set_shared_value` write path verified end-to-end.

---

## Phase 4: User Story 2 — Extend get_history with Thread and Role Filters (Priority: P2)

**Goal**: Add optional `role` and `thread_id` parameters to `get_history` so agents can filter messages by direction and/or conversation thread.

**Independent Test**: Call `get_history(agent="A", role="sender")` → only sent messages; `get_history(agent="A", thread_id="T1")` → only thread T1; invalid `role` value → structured error.

- [ ] T005 [US2] Extend `GetHistoryParams` struct in `src/lib.rs` with two new optional fields: `role: Option<String>` and `thread_id: Option<String>` (add `#[schemars]` annotations)
- [ ] T006 [US2] Update the `get_history` tool method in `src/lib.rs`: validate `role` (must be `"sender"`, `"receiver"`, or absent — return `CallToolResult::error` for any other non-empty value); branch into four `sqlx::query!` variants (no-filter, role-only, thread_id-only, both) as described in research Decision 2
- [ ] T007 [US2] Update `src/protocol_guide.rs` to document the new `role` and `thread_id` parameters for `get_history`, including valid values and behavior when combined

**Checkpoint**: US2 independently testable — `get_history` filters work correctly for all four parameter combinations.

---

## Phase 5: User Story 3 — Capability-Scoped Task Claiming (Priority: P3)

**Goal**: Allow tasks to declare required capabilities and ensure only agents with a matching (superset) capability set can claim them.

**Independent Test**: Create task with `required_capabilities=["python"]`; `claim_task(agent="shell-agent", capabilities=["shell"])` → "No tasks available"; `claim_task(agent="python-agent", capabilities=["python"])` → task claimed.

- [ ] T008 [US3] Extend `CreateTaskParams` struct in `src/lib.rs` with `required_capabilities: Option<Vec<String>>`; in the `create_task` handler, de-duplicate the list using a `HashSet` before serializing to JSON for storage
- [ ] T009 [US3] Extend `ClaimTaskParams` (previously `TakeTaskParams`) struct in `src/lib.rs` with `capabilities: Option<Vec<String>>`; update the `claim_task` handler to: (1) deserialize `task.required_capabilities` and agent `capabilities` to `Vec<String>`, (2) build a `HashSet` from agent capabilities, (3) iterate oldest pending tasks and skip any whose required capabilities are not fully covered by the agent's set, (4) claim the first matching task or return "No tasks available"
- [ ] T010 [US3] Update `src/protocol_guide.rs` to document the `required_capabilities` parameter on `create_task` and the `capabilities` parameter on `claim_task`, including the matching rule

**Checkpoint**: US3 independently testable — specialized agents claim only tasks whose required capabilities are a subset of their declared capabilities.

---

## Phase 6: User Story 4 — Deregister Agent + last_seen Timestamp (Priority: P4)

**Goal**: Expose a `deregister_agent` tool to remove stale agents from the registry and add a `last_seen` timestamp to `register_agent` and `list_agents` output.

**Independent Test**: Register "agent-a", call `deregister_agent(name="agent-a")`, call `list_agents` → agent-a absent; `list_agents` output includes `last_seen` field for remaining agents.

- [ ] T011 [US4] Add `last_seen: Option<String>` to `AgentRow` and `AgentResponse` structs in `src/lib.rs`; update the `SELECT` query in `list_agents` to include the `last_seen` column
- [ ] T012 [US4] Update the `register_agent` `INSERT … ON CONFLICT` upsert in `src/lib.rs` to set `last_seen = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')` on every call (both insert and update paths)
- [ ] T013 [US4] Add `DeregisterAgentParams { name: String }` struct and `deregister_agent` tool method in `src/lib.rs`: validate non-empty name; execute `DELETE FROM agents WHERE name = ?`; check `rows_affected()` — return success confirmation if found, `CallToolResult::error` ("Agent '{name}' not found") if not
- [ ] T014 [US4] Update `src/protocol_guide.rs` to document `deregister_agent` (input, success/error responses) and the new `last_seen` field in `list_agents` output

**Checkpoint**: US4 independently testable — stale agents can be removed; `last_seen` is visible in `list_agents`.

---

## Phase 7: User Story 5 — Single Task Lookup by ID (Priority: P5)

**Goal**: Expose a `get_task` tool so agents can look up one task by ID without fetching the full task list.

**Independent Test**: Create a task, capture its `task_id`, call `get_task(task_id=<id>)` → full task object returned; `get_task(task_id="nonexistent")` → `"not found"` (success, not error); `get_task(task_id="")` → `CallToolResult::error`.

- [ ] T015 [US5] Add `GetTaskParams { task_id: String }` struct and `get_task` tool method in `src/lib.rs`: validate non-empty `task_id`; execute `SELECT … FROM tasks WHERE id = ?` with `fetch_optional`; return serialized task JSON if found, `CallToolResult::success("not found")` if not found (per FR-018)
- [ ] T016 [US5] Update `src/protocol_guide.rs` to document `get_task` (input, full task object response schema, "not found" success case, empty-ID error)

**Checkpoint**: US5 independently testable — agents can retrieve a single task by ID without scanning the full list.

---

## Phase 8: Polish & Cross-Cutting Concerns

**Purpose**: Final quality gate, version bump, and documentation update.

- [ ] T017 Run `cargo clippy` and fix all warnings across the codebase
- [ ] T018 Bump the patch version in `Cargo.toml` (e.g., `0.x.y` → `0.x.(y+1)`)
- [ ] T019 Update `README.md` to document `deregister_agent` and `get_task` as new tools, and note the extended parameters on `get_history`, `create_task`, and `claim_task`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: No dependencies — start immediately
- **Phase 2 (Foundational)**: Depends on Phase 1; T002 and T003 are [P]
- **Phase 3–7 (User Stories)**: All depend on Phase 2 completion; US3 Rust code needs migration 0008, US4 Rust code needs migration 0009
- **Phase 8 (Polish)**: Depends on all desired user stories being complete

### User Story Dependencies

- **US1 (P1)**: Independent — no dependency on US2–US5
- **US2 (P2)**: Independent — no dependency on US1, US3–US5
- **US3 (P3)**: Depends on migration T002 (Phase 2) — independent of US1, US2, US4, US5
- **US4 (P4)**: Depends on migration T003 (Phase 2) — independent of US1–US3, US5
- **US5 (P5)**: Independent — no new migration needed; independent of US1–US4

### Within Each User Story

- Struct changes before handler changes (e.g., T005 before T006)
- Handler changes before protocol guide update (documentation last)

### Parallel Opportunities

- T002 and T003 (migration files) can be written in parallel
- US1, US2, US4, and US5 can all proceed in parallel after Phase 2 completes (different concerns in `src/lib.rs`, though same file — coordinate to avoid conflicts)
- US3 can proceed after T002 is written

---

## Parallel Example: After Phase 2

```
# Once both migrations are written, these can proceed concurrently:
Task A: US1 — T004 (test only, no lib.rs changes)
Task B: US2 — T005 → T006 → T007
Task C: US4 — T011 → T012 → T013 → T014
Task D: US5 — T015 → T016

# US3 can also proceed after T002:
Task E: US3 — T008 → T009 → T010
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Baseline verification
2. Complete Phase 2: Migrations (both, 2 min)
3. Complete Phase 3: US1 (test only — fastest story)
4. **STOP and VALIDATE**: `cargo test` passes with new round-trip test

### Incremental Delivery

1. Setup + Foundational → migrations ready
2. US1 (test) → regression protection for KV writes
3. US2 → `get_history` filtering live
4. US3 → capability-scoped claiming live
5. US4 → agent deregistration + `last_seen` live
6. US5 → single task lookup live
7. Polish → release

---

## Notes

- All implementation changes are in `src/lib.rs` and `src/protocol_guide.rs` — single-file pattern per plan.md
- No new crate dependencies required (per research Decision 6)
- `capabilities` parameter on `claim_task` is optional for backwards compatibility — existing agents omitting it will only match tasks with empty `required_capabilities`
- US1 is purely additive (test only); no `src/lib.rs` changes required unless runtime testing reveals a discrepancy
- `get_task` "not found" is a success response (not an error) per FR-018 — consistent with `get_shared_value` behavior
