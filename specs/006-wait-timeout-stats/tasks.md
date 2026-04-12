# Tasks: Wait Timeout and Mailbox Stats

**Input**: Design documents from `/specs/006-wait-timeout-stats/`
**Feature branch**: `006-wait-timeout-stats`
**Date**: 2026-04-12

**Organization**: Tasks are grouped by user story to enable independent implementation and testing.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1, US2)
- Exact file paths are included in every description

---

## Phase 1: Setup (No new migrations or crates needed)

**Purpose**: Confirm the working environment is correct before touching source code.

- [X] T001 Verify `cargo test && cargo clippy` pass clean on current branch (no new code yet)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Add shared struct and import foundations that both user stories depend on.

- [X] T002 Add `GetStatsResponse` struct (with `mailboxes: HashMap<String, i64>`, `tasks: HashMap<String, i64>`, `note: String`, deriving `Serialize` + `JsonSchema`) to `src/lib.rs` near the other params/response structs
- [X] T003 Add `timeout_seconds: Option<u32>` field to `ReceiveMessagesParams` in `src/lib.rs:44` with doc comment "How long to wait for messages in seconds (1–300). Defaults to 30 if omitted."

**Checkpoint**: Structs compile — `cargo check` passes before implementing handlers

---

## Phase 3: User Story 1 — Wait for Message with Timeout (Priority: P1) 🎯 MVP

**Goal**: `wait_for_message` polls until messages arrive or the caller-supplied timeout (default 30 s) elapses, then returns an empty list — never blocking indefinitely.

**Independent Test**: Call `wait_for_message` with a short `timeout_seconds` and no messages present; verify it returns `[]` after the timeout rather than hanging. Also verify a message arriving before the timeout is returned immediately.

### Implementation for User Story 1

- [X] T004 [US1] Add `timeout_seconds` validation to `wait_for_message` in `src/lib.rs:255`: if `Some(0)` or `Some(n > 300)` return `CallToolResult::error("timeout_seconds must be between 1 and 300")`; resolve `None` to `30_u32`
- [X] T005 [US1] Wrap the existing SELECT + mark-read logic in `wait_for_message` (`src/lib.rs:259–316`) in a `tokio::time::timeout(Duration::from_secs(u64::from(timeout)), async { loop { … tokio::time::sleep(Duration::from_millis(250)).await; } })` polling loop, mirroring the pattern used in `send_and_wait` (`src/lib.rs:358`)
- [X] T006 [US1] Handle the `Err(tokio::time::error::Elapsed)` arm from `tokio::time::timeout` in `wait_for_message` by returning `CallToolResult::success(vec![Content::text("[]")])` (empty list, not an error), satisfying FR-003
- [X] T007 [US1] Write integration tests for US1 in `tests/integration_test.rs`:
  - Test: no messages + `timeout_seconds = 1` → returns `[]` within ~2 s
  - Test: message inserted after 100 ms + `timeout_seconds = 5` → returns message before timeout fires
  - Test: `timeout_seconds = 0` → returns validation error
  - Test: `timeout_seconds` omitted (None) → defaults to 30 s behaviour (short-circuit with a quick message)

**Checkpoint**: `cargo test` passes for all US1 tests; `wait_for_message` with a timeout no longer hangs

---

## Phase 4: User Story 2 — View Mailbox and Task Stats (Priority: P1)

**Goal**: A new `get_stats` MCP tool returns a structured JSON snapshot of unread mailbox depths per recipient and task counts per status, with a diagnostic advisory note.

**Independent Test**: Insert 2 messages for "alice" (unread) and 1 for "bob" (unread); create 1 pending + 1 completed task; call `get_stats`; verify `mailboxes == { alice: 2, bob: 1 }`, `tasks` contains both statuses, and `note` is the advisory string.

### Implementation for User Story 2

- [X] T008 [US2] Implement `get_stats` handler on `MailboxServer` in `src/lib.rs` (add after `send_and_wait`):
  - Execute `SELECT receiver, COUNT(*) AS cnt FROM messages WHERE read = 0 GROUP BY receiver ORDER BY receiver` via `sqlx::query!` and collect into `HashMap<String, i64>`
  - Execute `SELECT status, COUNT(*) AS cnt FROM tasks GROUP BY status` via `sqlx::query!` and collect into `HashMap<String, i64>`
  - Construct `GetStatsResponse { mailboxes, tasks, note: "A non-zero mailbox depth usually means the recipient is not currently listening, or the message was sent to the wrong recipient name.".to_string() }`
  - Serialize with `serde_json::to_string` and return `CallToolResult::success`; propagate DB errors as `CallToolResult::error`
- [X] T009 [US2] Annotate `get_stats` with `#[tool(description = "Return a diagnostic snapshot: unread message counts per recipient and task counts per status.")]` in `src/lib.rs`
- [X] T010 [US2] Write integration tests for US2 in `tests/integration_test.rs`:
  - Test: empty DB → `mailboxes` is empty map, `tasks` is empty map, `note` is the advisory string
  - Test: 2 unread messages for "alice", 1 for "bob" → `mailboxes == { alice: 2, bob: 1 }`
  - Test: 1 pending + 1 completed task → `tasks` contains both statuses with correct counts
  - Test: a read message (after `wait_for_message`) is NOT counted in `mailboxes`
  - Test: recipient with 0 unread is omitted from `mailboxes`

**Checkpoint**: `cargo test` passes for all US2 tests; `get_stats` returns accurate counts

---

## Phase 5: Polish & Cross-Cutting Concerns

- [X] T011 [P] Run `cargo clippy -- -D warnings` and fix any lint warnings introduced by the new code in `src/lib.rs`
- [X] T012 [P] Verify `cargo test && cargo clippy` both pass clean end-to-end
- [X] T013 Confirm backwards compatibility: run any existing integration tests for `wait_for_message` (callers that omit `timeout_seconds`) still pass without modification

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: No dependencies — start immediately
- **Phase 2 (Foundational)**: Depends on Phase 1; BLOCKS US1 and US2 (struct definitions must exist before handlers)
- **Phase 3 (US1)** and **Phase 4 (US2)**: Both depend on Phase 2; can proceed **in parallel** once structs compile
- **Phase 5 (Polish)**: Depends on Phase 3 and Phase 4 completion

### User Story Dependencies

- **US1** (T004–T007): Independent — only touches `wait_for_message` handler and its polling loop
- **US2** (T008–T010): Independent — new `get_stats` handler touches no US1 code

### Within Each User Story

- Validation (T004) before polling loop refactor (T005) before timeout arm (T006) before tests (T007)
- Handler (T008) before tool annotation (T009) before tests (T010)

---

## Parallel Example: After Phase 2

```bash
# Once T002 and T003 compile (cargo check passes), launch in parallel:
Task A: US1 — T004 → T005 → T006 → T007  (wait_for_message timeout)
Task B: US2 — T008 → T009 → T010          (get_stats tool)
```

---

## Implementation Strategy

### MVP (User Story 1 Only)

1. Phase 1: confirm green baseline
2. Phase 2: add both structs (T002–T003) — needed even for US1 because `GetStatsResponse` compiles cleanly alongside
3. Phase 3: implement US1 timeout logic (T004–T007)
4. **STOP and VALIDATE**: `cargo test` green for US1; existing callers unbroken
5. Ship if needed — US2 can follow independently

### Incremental Delivery

1. Phase 1 + Phase 2 → clean compile
2. Phase 3 → US1 functional and tested → deploy if ready
3. Phase 4 → US2 functional and tested → deploy
4. Phase 5 → polish and final validation

---

## Summary

| Metric | Value |
|--------|-------|
| Total tasks | 13 |
| US1 tasks (timeout) | 4 (T004–T007) |
| US2 tasks (get_stats) | 3 (T008–T010) |
| Foundational tasks | 2 (T002–T003) |
| Setup/polish tasks | 4 (T001, T011–T013) |
| Parallel opportunities | US1 and US2 can run concurrently after Phase 2 |
| New files | 0 (all changes in `src/lib.rs` + `tests/integration_test.rs`) |
| New migrations | 0 |
| New crates | 0 |
| MVP scope | Phase 1 + Phase 2 + Phase 3 (US1 alone) |
