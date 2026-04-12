# Tasks: Agent History, Key-Value Store, and Task Management

**Input**: Design documents from `/specs/003-agent-history-kv-tasks/`
**Branch**: `003-agent-history-kv-tasks` | **Date**: 2026-04-12

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1, US2, US3, US4)
- Exact file paths included in all task descriptions

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: New migration files that all user stories depend on.

**⚠️ CRITICAL**: Must be complete before any user story work begins.

- [X] T001 Create migration `migrations/0004_create_kv_store.sql` with `kv_store` table (`key TEXT PK`, `value TEXT NOT NULL`, `updated_at TEXT NOT NULL`)
- [X] T002 Create migration `migrations/0005_create_tasks.sql` with `tasks` table (`id`, `description`, `metadata`, `status CHECK`, `owner_agent`, `result`, `failure_reason`, `created_at`, `updated_at`) and `idx_tasks_status` index

**Checkpoint**: Migrations exist on disk — `sqlx migrate run` (or server startup) will apply them automatically.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Rust response types shared across multiple user stories. Must exist before any tool implementation.

**⚠️ CRITICAL**: No user story implementation can begin until these types are defined in `src/lib.rs`.

- [X] T003 Add `HistoryEntry` struct (`id`, `direction`, `sender`, `receiver`, `content`, `sent_at`, `thread_id: Option<String>`) with `Serialize`/`Deserialize`/`JsonSchema` derives in `src/lib.rs`
- [X] T004 [P] Add `Task` struct (`id`, `description`, `metadata: Option<String>`, `status`, `owner_agent: Option<String>`, `result: Option<String>`, `failure_reason: Option<String>`, `created_at`, `updated_at`) with `Serialize`/`Deserialize`/`JsonSchema` derives in `src/lib.rs`

**Checkpoint**: Foundation ready — all four user stories can now be implemented independently.

---

## Phase 3: User Story 1 — Agent Retrieves Full Conversation History (Priority: P1) 🎯 MVP

**Goal**: Expose `get_history` as an MCP tool that returns all messages (sent or received) for the calling agent, in chronological order.

**Independent Test**: Send and receive several messages for `agent-a`, call `get_history { "agent": "agent-a" }`, verify all messages appear with correct `direction` fields and chronological ordering. Verify empty result for an agent with no history. Verify agent isolation (agent-a's history does not include agent-b's messages).

### Implementation for User Story 1

- [X] T005 [US1] Add `GetHistoryParams` input struct (`agent: String`) with `JsonSchema` derive in `src/lib.rs`
- [X] T006 [US1] Implement `get_history` tool handler in `src/lib.rs`: validate `agent` non-empty; run `SELECT id, sender, receiver, content, sent_at, thread_id FROM messages WHERE sender = ? OR receiver = ? ORDER BY sent_at ASC`; map rows to `HistoryEntry` setting `direction` to `"sent"` or `"received"`; return JSON array via `CallToolResult`
- [X] T007 [US1] Register `get_history` in the MCP tool list in `src/lib.rs` (following existing tool registration pattern)

**Checkpoint**: `get_history` is fully functional. Empty-history, populated-history, and agent-isolation scenarios all work correctly.

---

## Phase 4: User Story 2 — Agent Stores and Retrieves Persistent Values (Priority: P2)

**Goal**: Expose `get_value` and `set_value` as MCP tools backed by the `kv_store` table.

**Independent Test**: Call `set_value { "key": "x", "value": 42 }`, then `get_value { "key": "x" }` and verify `"42"` is returned. Update the key with a new value and verify the old value is replaced. Call `get_value` for a missing key and verify `"not found"` is returned (not an error).

### Implementation for User Story 2

- [X] T008 [P] [US2] Add `GetValueParams` input struct (`key: String`) with `JsonSchema` derive in `src/lib.rs`
- [X] T009 [P] [US2] Add `SetValueParams` input struct (`key: String`, `value: serde_json::Value`) with `JsonSchema` derive in `src/lib.rs`
- [X] T010 [US2] Implement `get_value` tool handler in `src/lib.rs`: validate `key` non-empty; run `SELECT value FROM kv_store WHERE key = ?`; return stored JSON string or `"not found"` via `CallToolResult`
- [X] T011 [US2] Implement `set_value` tool handler in `src/lib.rs`: validate `key` non-empty; serialize `value` via `serde_json::to_string`; run `INSERT INTO kv_store (key, value, updated_at) VALUES (?, ?, ?) ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at`; return `"Value stored"` via `CallToolResult`
- [X] T012 [US2] Register `get_value` and `set_value` in the MCP tool list in `src/lib.rs`

**Checkpoint**: `get_value` and `set_value` are fully functional. Set, get, overwrite, and missing-key scenarios all work correctly.

---

## Phase 5: User Story 3 — Agent Creates and Claims Tasks (Priority: P2)

**Goal**: Expose `create_task` and `take_task` as MCP tools backed by the `tasks` table.

**Independent Test**: Call `create_task { "description": "do X" }` and verify a task ID is returned with `status = "pending"`. Call `take_task { "agent": "worker-1" }` and verify the task is returned with `status = "in-progress"` and `owner_agent = "worker-1"`. Call `take_task` again when no pending tasks remain and verify `"No tasks available"` is returned.

### Implementation for User Story 3

- [X] T013 [P] [US3] Add `CreateTaskParams` input struct (`description: String`, `metadata: Option<serde_json::Value>`) with `JsonSchema` derive in `src/lib.rs`
- [X] T014 [P] [US3] Add `TakeTaskParams` input struct (`agent: String`) with `JsonSchema` derive in `src/lib.rs`
- [X] T015 [US3] Implement `create_task` tool handler in `src/lib.rs`: validate `description` non-empty; generate UUID v4 task ID; serialize optional `metadata`; `INSERT INTO tasks (id, description, metadata, status, created_at, updated_at) VALUES (...)`; return `{ "task_id": "..." }` via `CallToolResult`
- [X] T016 [US3] Implement `take_task` tool handler in `src/lib.rs`: validate `agent` non-empty; open a `BEGIN IMMEDIATE` transaction via `pool.begin()`; run `UPDATE tasks SET status = 'in-progress', owner_agent = ?, updated_at = ? WHERE id = (SELECT id FROM tasks WHERE status = 'pending' ORDER BY created_at ASC LIMIT 1) RETURNING *`; commit; return claimed `Task` JSON or `"No tasks available"` via `CallToolResult`
- [X] T017 [US3] Register `create_task` and `take_task` in the MCP tool list in `src/lib.rs`

**Checkpoint**: `create_task` and `take_task` are fully functional. Task creation, atomic claiming, and no-tasks-available scenario all work correctly.

---

## Phase 6: User Story 4 — Agent Completes, Fails, or Re-queues a Task (Priority: P3)

**Goal**: Expose `complete_task`, `fail_task`, and `requeue_task` as MCP tools that close the task lifecycle loop.

**Independent Test**: Take a task, call `complete_task { "agent": "worker-1", "task_id": "..." }` and verify `"Task completed"` is returned and status is `completed`. Take a second task, call `fail_task { "agent": "worker-1", "task_id": "...", "reason": "..." }` and verify `"Task failed"` and status is `failed`. Call `requeue_task { "task_id": "..." }` on the failed task and verify `"Task requeued"`, status returns to `pending`, and `failure_reason` is cleared. Verify ownership enforcement: a different agent cannot complete or fail a task it does not own.

### Implementation for User Story 4

- [X] T018 [P] [US4] Add `CompleteTaskParams` input struct (`agent: String`, `task_id: String`, `result: Option<serde_json::Value>`) with `JsonSchema` derive in `src/lib.rs`
- [X] T019 [P] [US4] Add `FailTaskParams` input struct (`agent: String`, `task_id: String`, `reason: String`) with `JsonSchema` derive in `src/lib.rs`
- [X] T020 [P] [US4] Add `RequeueTaskParams` input struct (`task_id: String`) with `JsonSchema` derive in `src/lib.rs`
- [X] T021 [US4] Implement `complete_task` tool handler in `src/lib.rs`: validate `agent` and `task_id` non-empty; serialize optional `result`; run `UPDATE tasks SET status = 'completed', result = ?, updated_at = ? WHERE id = ? AND owner_agent = ? AND status = 'in-progress'`; check rows-affected = 1 (return error `"Task not found or not owned by this agent in in-progress state"` otherwise); return `"Task completed"` via `CallToolResult`
- [X] T022 [US4] Implement `fail_task` tool handler in `src/lib.rs`: validate `agent`, `task_id`, and `reason` non-empty; run `UPDATE tasks SET status = 'failed', failure_reason = ?, updated_at = ? WHERE id = ? AND owner_agent = ? AND status = 'in-progress'`; check rows-affected = 1 (return error otherwise); return `"Task failed"` via `CallToolResult`
- [X] T023 [US4] Implement `requeue_task` tool handler in `src/lib.rs`: validate `task_id` non-empty; run `UPDATE tasks SET status = 'pending', owner_agent = NULL, failure_reason = NULL, updated_at = ? WHERE id = ? AND status = 'failed'`; check rows-affected = 1 (return error `"Task not found or not in failed state"` otherwise); return `"Task requeued"` via `CallToolResult`
- [X] T024 [US4] Register `complete_task`, `fail_task`, and `requeue_task` in the MCP tool list in `src/lib.rs`

**Checkpoint**: Full task lifecycle is functional. Complete, fail, requeue, ownership enforcement, and state-machine rejection all work correctly.

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: Validation, quality gate, and final verification across all stories.

- [X] T025 [P] Run `cargo clippy` and fix all warnings in `src/lib.rs`
- [X] T026 Run `cargo test` and verify all existing and new integration tests pass in `tests/integration_test.rs`
- [X] T027 Verify all 7 new tools appear in the MCP tool list returned by the server at startup
- [X] T028 Run through all quickstart.md example flows manually (or in an integration test) to confirm end-to-end behavior matches `specs/003-agent-history-kv-tasks/quickstart.md`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Migrations)**: No dependencies — create files immediately
- **Phase 2 (Rust Types)**: Depends on Phase 1 (migrations must exist for sqlx compile-time checks)
- **Phase 3–6 (User Stories)**: All depend on Phase 2 completion
  - US1 (Phase 3), US2 (Phase 4), US3 (Phase 5) can proceed in any order after Phase 2
  - US4 (Phase 6) depends on US3 (Phase 5) being complete — task complete/fail/requeue require tasks to exist
- **Phase 7 (Polish)**: Depends on all user story phases being complete

### User Story Dependencies

- **US1 (P1)**: Independent — only uses `messages` table (already exists)
- **US2 (P2)**: Independent — only uses `kv_store` table (new)
- **US3 (P2)**: Independent — only uses `tasks` table (new)
- **US4 (P3)**: Depends on US3 — requires tasks to claim before completing/failing/requeuing

### Within Each User Story

- Input param structs (marked [P]) can be written in parallel
- Tool handler must follow param struct definition
- Registration must follow handler implementation

### Parallel Opportunities

- T001 and T002 (migration files) are independent — write simultaneously
- T003 and T004 (Rust types) are independent — write simultaneously after Phase 1
- T008 + T009 (US2 param structs) can be written in parallel
- T013 + T014 (US3 param structs) can be written in parallel
- T018 + T019 + T020 (US4 param structs) can be written in parallel
- US1, US2, US3 phases can proceed in parallel after Phase 2

---

## Parallel Example: User Story 4

```bash
# Launch all US4 param struct tasks together (all touch different small structs):
Task T018: "Add CompleteTaskParams struct in src/lib.rs"
Task T019: "Add FailTaskParams struct in src/lib.rs"
Task T020: "Add RequeueTaskParams struct in src/lib.rs"

# Then sequentially:
Task T021: "Implement complete_task handler"
Task T022: "Implement fail_task handler"
Task T023: "Implement requeue_task handler"
Task T024: "Register all three tools"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Migrations
2. Complete Phase 2: Rust Types
3. Complete Phase 3: US1 (`get_history`)
4. **STOP and VALIDATE**: `get_history` works for populated and empty history, agent isolation confirmed
5. Continue with US2/US3/US4

### Incremental Delivery

1. Phase 1 + 2 → Foundation ready (migrations + types)
2. Phase 3 → `get_history` live (MVP)
3. Phase 4 → `get_value` / `set_value` live
4. Phase 5 → `create_task` / `take_task` live
5. Phase 6 → `complete_task` / `fail_task` / `requeue_task` live — full task lifecycle complete
6. Phase 7 → Polish and validate

---

## Notes

- All 7 tools go in `src/lib.rs` — no new files needed (single-project layout per plan.md)
- All new SQL goes in two migration files (`migrations/0004_*.sql`, `migrations/0005_*.sql`) — no other files
- `take_task` atomicity is critical: use `BEGIN IMMEDIATE` transaction + single `UPDATE ... RETURNING` (see research.md §1)
- `get_history` includes only messages still in the mailbox — consumed messages are not visible (research.md §2)
- KV values must be valid JSON — validate at Rust boundary via `serde_json::Value` (research.md §3)
- No new crate dependencies are needed (research.md §4)
