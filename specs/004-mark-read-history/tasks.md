# Tasks: Mark Messages as Read with Full History Access

**Input**: Design documents from `/specs/004-mark-read-history/`
**Prerequisites**: plan.md, spec.md, data-model.md, contracts/mcp-tools.md, research.md, quickstart.md

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files or functions, no dependencies on incomplete tasks)
- **[Story]**: Which user story this task belongs to (US1, US2)

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Create the database migration that all implementation depends on.

- [X] T001 Create migration file `migrations/0006_add_read_column.sql` with `ALTER TABLE messages ADD COLUMN read INTEGER NOT NULL DEFAULT 0` and `CREATE INDEX IF NOT EXISTS idx_messages_receiver_unread ON messages (receiver, read)`

**Checkpoint**: Migration file exists — server startup will apply it automatically.

---

## Phase 2: Foundational (Blocking Prerequisite)

**Purpose**: Extend `HistoryEntry` with the `read` field — required by both user stories before any implementation can compile.

**⚠️ CRITICAL**: Both user story phases depend on this change compiling cleanly.

- [X] T002 Add `pub read: bool` field to the `HistoryEntry` struct in `src/lib.rs` (place after `thread_id`, keep `#[derive(Debug, Serialize, Deserialize, JsonSchema)]`)

**Checkpoint**: `cargo check` passes with the new field — US1 and US2 work can begin.

---

## Phase 3: User Story 1 — Read Messages Preserved with Read Status (Priority: P1) 🎯 MVP

**Goal**: Replace DELETE-on-read with UPDATE-to-mark-read in `receive_messages` and `send_and_wait`, so messages persist after consumption.

**Independent Test**: Send a message, call `receive_messages`, verify the message still exists in the store with `read = 1`, without needing `get_history` to work.

### Tests for User Story 1

> **Write these tests first and confirm they FAIL (compile error or assertion failure) before implementing.**

- [X] T003 [P] [US1] Add integration test `us1_read_message_marked_not_deleted` to `tests/integration_test.rs`: send a message, call `receive_messages`, query the DB directly and assert the row still exists with `read = 1`
- [X] T004 [P] [US1] Add integration test `us1_unread_message_status` to `tests/integration_test.rs`: insert a message, do NOT call `receive_messages`, query the DB and assert `read = 0`
- [X] T005 [P] [US1] Add integration test `us1_read_status_visible_in_history` to `tests/integration_test.rs`: send a message, call `receive_messages`, call `get_history`, assert the returned `HistoryEntry` has `read: true`

### Implementation for User Story 1

- [X] T006 [US1] Update the thread-filtered path in `receive_messages` in `src/lib.rs`: add `AND read = 0` to the SELECT WHERE clause, replace `DELETE FROM messages WHERE …` with `UPDATE messages SET read = 1 WHERE …`
- [X] T007 [US1] Update the unfiltered path in `receive_messages` in `src/lib.rs`: same changes — add `AND read = 0` to SELECT, replace DELETE with UPDATE SET read = 1
- [X] T008 [US1] Update the `send_and_wait` poll loop in `src/lib.rs`: replace `DELETE FROM messages WHERE id = ?` with `UPDATE messages SET read = 1 WHERE id = ?`

**Checkpoint**: `cargo test us1_` passes. Receiving a message no longer deletes it. A second `receive_messages` call returns `[]`.

---

## Phase 4: User Story 2 — Retrieve Full Message History for an Agent (Priority: P2)

**Goal**: Update `get_history` to SELECT the `read` column and populate `HistoryEntry.read`, exposing the complete message history (read and unread) for an agent.

**Independent Test**: Populate messages for an agent (some read via `receive_messages`, some not), call `get_history`, verify all messages are returned with correct `read` values and in chronological order.

### Tests for User Story 2

> **Write these tests first and confirm they FAIL before implementing.**

- [X] T009 [P] [US2] Add integration test `us2_get_history_all_messages_for_agent` to `tests/integration_test.rs`: send multiple messages to an agent (read some, leave some unread), call `get_history`, assert all messages returned in `sent_at` ASC order with correct `read` values
- [X] T010 [P] [US2] Add integration test `us2_get_history_scoped_to_agent` to `tests/integration_test.rs`: send messages to two different agents, call `get_history` for agent A, assert only agent A's messages are returned
- [X] T011 [P] [US2] Add integration test `us2_get_history_empty_for_unknown_agent` to `tests/integration_test.rs`: call `get_history` for an agent with no messages, assert an empty list is returned without error

### Implementation for User Story 2

- [X] T012 [US2] Update `get_history` in `src/lib.rs`: add `read` (as `CAST(read AS BOOLEAN)` or integer-to-bool mapping) to the SELECT columns, populate `HistoryEntry.read` from the row result

**Checkpoint**: `cargo test us2_` passes. `get_history` returns all messages for the agent including previously-consumed ones, each with the correct `read` field.

---

## Phase 5: Polish & Cross-Cutting Concerns

**Purpose**: Validate correctness across all stories and confirm zero regressions.

- [X] T013 Run `cargo clippy` and fix all warnings in `src/lib.rs` and `tests/integration_test.rs`
- [X] T014 Run `cargo test` and confirm all tests pass (existing tests + US1 + US2 new tests)
- [X] T015 [P] Validate quickstart.md scenarios manually or via curl: send → receive → receive-again (returns `[]`) → `get_history` (shows message with `read: true`)

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies — start immediately
- **Foundational (Phase 2)**: Depends on Phase 1 (migration must exist before `HistoryEntry` change makes sense) — **BLOCKS both user stories**
- **User Story 1 (Phase 3)**: Depends on Phase 2 completion — independent of US2
- **User Story 2 (Phase 4)**: Depends on Phase 2 completion — independent of US1 (but shares `src/lib.rs`; sequence after US1 to avoid merge conflicts)
- **Polish (Phase 5)**: Depends on both US1 and US2 completion

### User Story Dependencies

- **US1 (P1)**: Can start after Phase 2. No dependency on US2.
- **US2 (P2)**: Can start after Phase 2. Logically independent, but edits the same file (`src/lib.rs`) — sequence after US1 in practice.

### Within Each User Story

- Tests (T003–T005, T009–T011) MUST be written and confirmed FAILING before implementation tasks
- US1 implementation: T006 and T007 can be done in either order (different SELECT/UPDATE blocks); T008 is independent of both
- US2 implementation: single task T012

### Parallel Opportunities

- T003, T004, T005 can be written in parallel (different test functions)
- T006, T007, T008 touch different functions — can be worked sequentially in one pass
- T009, T010, T011 can be written in parallel (different test functions)

---

## Parallel Example: User Story 1 Tests

```bash
# All three US1 test stubs can be scaffolded in one pass:
Task: "us1_read_message_marked_not_deleted in tests/integration_test.rs"
Task: "us1_unread_message_status in tests/integration_test.rs"
Task: "us1_read_status_visible_in_history in tests/integration_test.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: create migration file
2. Complete Phase 2: add `read: bool` to `HistoryEntry`
3. Complete Phase 3: US1 tests + implementation
4. **STOP and VALIDATE**: `cargo test us1_` — messages preserved after reading
5. US1 alone is a shippable improvement; US2 adds history visibility on top

### Incremental Delivery

1. Phase 1 + Phase 2 → compiles, migration ready
2. Phase 3 (US1) → messages no longer deleted, `read` status persisted
3. Phase 4 (US2) → `get_history` exposes full history with `read` field
4. Phase 5 → clippy clean, all tests green, quickstart validated

---

## Notes

- All changes are in two files only: `migrations/0006_add_read_column.sql` (new) and `src/lib.rs` (modified)
- Integration tests go in the existing `tests/integration_test.rs`
- `cargo clippy` zero warnings is a hard requirement before merge (per plan.md)
- No new source files, no new MCP tools, no input contract changes — strictly additive and behaviour-preserving for callers
