# Tasks: Thread ID, Send-and-Wait & Agent Registry

**Feature**: `002-thread-send-wait` | **Date**: 2026-04-12  
**Input**: Design documents from `/specs/002-thread-send-wait/`  
**Prerequisites**: plan.md ✅, spec.md ✅, research.md ✅, data-model.md ✅, contracts/mcp-tools.md ✅, quickstart.md ✅

**Note on tests**: Integration tests are part of the expected deliverable (referenced in plan.md project structure and quickstart.md). They are included in the Polish phase rather than per-story, since all server logic lives in `src/main.rs` and tests validate the full handler behaviour end-to-end.

**Note on parallelism**: All server logic lives in `src/main.rs`. Tasks that modify that file cannot run in parallel with other tasks that modify it. Tasks touching only migration files or `tests/integration_test.rs` are independent and marked `[P]`.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no shared dependencies)
- **[Story]**: User story this task belongs to
- All file paths are relative to repo root

---

## Phase 1: Setup (Migrations)

**Purpose**: Create the two new SQLite migration files that add `thread_id` to
messages and introduce the `agents` table. These files must exist before the
server starts so `sqlx::migrate!()` can apply them.

- [X] T001 [P] Create migration `migrations/0002_add_thread_id.sql`: `ALTER TABLE messages ADD COLUMN thread_id TEXT;` plus `CREATE INDEX IF NOT EXISTS idx_messages_receiver_thread ON messages (receiver, thread_id);`
- [X] T002 [P] Create migration `migrations/0003_create_agents.sql`: `CREATE TABLE IF NOT EXISTS agents (name TEXT NOT NULL PRIMARY KEY, capabilities TEXT NOT NULL DEFAULT '[]', registered_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')));`

**Checkpoint**: Both migration files exist; `cargo sqlx migrate run` (or `cargo run`) applies them without error.

---

## Phase 2: Foundational (Message Struct & DB Layer)

**Purpose**: Update the `Message` Rust struct and the `send_message` DB insert
to carry `thread_id`. This is the prerequisite for every user story — US1 reads
the field, US2 filters on it, US5 sets it to `None`.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [X] T003 Add `thread_id: Option<String>` field to the `Message` struct in `src/main.rs` (the struct used when reading rows back from the DB)
- [X] T004 Add `thread_id: Option<String>` field to `SendMessageParams` in `src/main.rs` (the `#[derive(JsonSchema, Deserialize)]` params struct for the `send_message` tool)
- [X] T005 Update the `INSERT INTO messages` SQL in the `send_message` handler in `src/main.rs` to bind `thread_id` (use `None` when the caller omits it); update the `sqlx::query!` / `sqlx::query_as!` call to include the new column

**Checkpoint**: `cargo build` succeeds; `cargo clippy` is clean; `send_message` still works without `thread_id`.

---

## Phase 3: User Story 1 — Thread-Grouped Messages (Priority: P1) 🎯 MVP

**Goal**: Agents can optionally tag outgoing messages with a `thread_id` string
and later retrieve only messages belonging to that thread. Every message returned
by `receive_messages` now carries a `thread_id` field (null when not set).

**Independent Test**: Send two messages — one with `thread_id="req-42"`, one
without — then call `receive_messages` with `thread_id="req-42"` and confirm
only the tagged message is returned; call again without a filter and confirm the
untagged message is returned separately.

- [X] T006 [US1] Add validation in the `send_message` handler in `src/main.rs`: if `thread_id` is `Some("")` return a `CallToolResult::error` immediately (FR-004)
- [X] T007 [US1] Add `thread_id: Option<String>` field to `ReceiveMessagesParams` in `src/main.rs` (the `#[derive(JsonSchema, Deserialize)]` params struct)
- [X] T008 [US1] Split the `receive_messages` DB query in `src/main.rs` into two branches: when `thread_id` is `Some(t)` use `WHERE receiver = ? AND thread_id = ?`; when `None` use existing `WHERE receiver = ?`; use `DELETE … RETURNING` (or SELECT + DELETE) to consume messages; ensure the returned JSON objects include the `thread_id` field (FR-002, FR-002a, FR-003)

**Checkpoint**: User Story 1 is fully functional. Acceptance scenarios 1–4 from spec.md §US1 pass manually or via `cargo test`.

---

## Phase 4: User Story 2 — Blocking Send-and-Wait (Priority: P2)

**Goal**: Agents can call `send_and_wait` to send a message and block until a
matching reply (same `thread_id`) arrives in their mailbox or the timeout
elapses. The reply is atomically consumed from the mailbox.

**Independent Test**: Start server; from one terminal call `send_and_wait`
(timeout=30); from another call `send_message` with a matching `thread_id` into
the sender's mailbox; confirm `send_and_wait` returns the reply. Call
`send_and_wait` with timeout=1 and no reply to confirm timeout error.

**Depends on**: US1 (thread_id storage and consume-on-read logic)

- [X] T009 [US2] Add `SendAndWaitParams` struct in `src/main.rs` with fields `sender: String`, `receiver: String`, `content: String`, `thread_id: String`, `timeout_seconds: u32`; derive `JsonSchema` and `Deserialize`
- [X] T010 [US2] Implement the `send_and_wait` tool handler in `src/main.rs`: (1) validate `thread_id` non-empty and `timeout_seconds` in 1–300, returning `CallToolResult::error` on violation (FR-009, FR-010); (2) call the existing `send_message` DB insert with the given `thread_id`; (3) wrap a polling loop in `tokio::time::timeout(Duration::from_secs(timeout_seconds))`; (4) inside the loop call the atomic `DELETE FROM messages WHERE id = (SELECT id FROM messages WHERE receiver = ? AND thread_id = ? ORDER BY sent_at ASC LIMIT 1) RETURNING …` SQL every 250 ms via `tokio::time::sleep`; (5) on match return the consumed message as JSON; (6) on timeout return `CallToolResult::error` with message `"Timeout waiting for reply on thread <thread_id>"` (FR-005 through FR-010)
- [X] T011 [US2] Register the `send_and_wait` tool with `rmcp` in `src/main.rs` (add to the tool list / handler dispatch alongside existing tools)

**Checkpoint**: User Story 2 is fully functional. Acceptance scenarios 1–5 from spec.md §US2 pass.

---

## Phase 5: User Story 3 — Agent Registration (Priority: P3)

**Goal**: Agents can register themselves by name with a list of capabilities.
Re-registering the same name updates capabilities (upsert). The `agents` table
(created in Phase 1) is now live.

**Independent Test**: Call `register_agent(name="Alice", capabilities=["summarize","search"])`
then `list_agents` and confirm Alice appears. Re-register Alice with
`["search"]` only, call `list_agents` again and confirm exactly one Alice entry
with updated capabilities.

- [X] T012 [US3] Add `RegisterAgentParams` struct in `src/main.rs` with fields `name: String`, `capabilities: Vec<String>`; derive `JsonSchema` and `Deserialize`
- [X] T013 [US3] Implement the `register_agent` tool handler in `src/main.rs`: (1) validate `name` is non-empty (FR-013); (2) serialize `capabilities` to JSON string via `serde_json::to_string`; (3) execute `INSERT INTO agents (name, capabilities, registered_at) VALUES (?, ?, strftime(…)) ON CONFLICT(name) DO UPDATE SET capabilities = excluded.capabilities, registered_at = excluded.registered_at`; (4) return success string `"Agent '<name>' registered with <n> capabilities"` (FR-011, FR-012, FR-014)
- [X] T014 [US3] Register the `register_agent` tool with `rmcp` in `src/main.rs`

**Checkpoint**: User Story 3 is fully functional. Acceptance scenarios 1–4 from spec.md §US3 pass.

---

## Phase 6: User Story 4 — Agent Discovery (Priority: P4)

**Goal**: Any agent can call `list_agents` with no arguments and receive the
full registry — each entry with `name`, `capabilities`, and `registered_at`.
Returns an empty list (not an error) when no agents are registered.

**Independent Test**: Register Alice and Bob, call `list_agents`, confirm both
appear. Clear agents table, call `list_agents`, confirm empty list returned
without error.

**Depends on**: US3 (agents table and upsert logic must exist)

- [X] T015 [US4] Implement the `list_agents` tool handler in `src/main.rs`: `SELECT name, capabilities, registered_at FROM agents ORDER BY name`; for each row deserialize `capabilities` JSON string into `Vec<String>` via `serde_json::from_str`; serialize result array as JSON and return as `CallToolResult` content; return `[]` when table is empty (FR-015, FR-016)
- [X] T016 [US4] Register the `list_agents` tool with `rmcp` in `src/main.rs` (no-argument tool; use unit struct or empty params struct with `JsonSchema`)

**Checkpoint**: User Story 4 is fully functional. Acceptance scenarios 1–3 from spec.md §US4 pass.

---

## Phase 7: User Story 5 — Broadcast Messaging (Priority: P5)

**Goal**: An agent can broadcast a message to all registered agents (excluding
itself) in a single call. Returns a count of recipients. Succeeds with 0
recipients when no eligible agents exist.

**Independent Test**: Register Alice, Bob, Carol. Call
`broadcast(sender="Alice", content="hello")`. Call `receive_messages` for Bob
and Carol — confirm message arrived. Call `receive_messages` for Alice — confirm
no message. Call broadcast with no agents registered — confirm success with 0
recipients.

**Depends on**: US1 (message insert), US3/US4 (agents table must exist)

- [X] T017 [US5] Add `BroadcastParams` struct in `src/main.rs` with fields `sender: String`, `content: String`; derive `JsonSchema` and `Deserialize`
- [X] T018 [US5] Implement the `broadcast` tool handler in `src/main.rs`: (1) validate `sender` and `content` are non-empty (FR-020, FR-021); (2) `SELECT name FROM agents WHERE name != ?`; (3) for each recipient name execute an `INSERT INTO messages` row (same as `send_message` but `thread_id = NULL`, `sender` = broadcast sender, `receiver` = recipient name); (4) return `"Message broadcast to <n> agents"` (FR-017, FR-018, FR-019, FR-022)
- [X] T019 [US5] Register the `broadcast` tool with `rmcp` in `src/main.rs`

**Checkpoint**: User Story 5 is fully functional. Acceptance scenarios 1–5 from spec.md §US5 pass.

---

## Phase 8: Polish & Integration Tests

**Purpose**: Add integration tests covering all five user stories, verify
`cargo clippy` is clean, and confirm the quickstart scenario works end-to-end.

- [X] T020 Create `tests/integration_test.rs`: add test helpers (spin up server against a temp SQLite file, call MCP tools via the handler directly or via HTTP); add US1 tests covering all four acceptance scenarios (send with thread_id, send without, filter by thread_id, empty thread_id rejected)
- [X] T021 [P] Add US2 integration tests in `tests/integration_test.rs`: reply-arrives-before-timeout returns message; no reply → timeout error; mismatched thread_id not returned; invalid timeout values rejected; missing thread_id rejected
- [X] T022 [P] Add US3 + US4 integration tests in `tests/integration_test.rs`: register agent, list_agents shows it; re-register updates capabilities without duplicate; empty name rejected; empty capabilities list accepted; list_agents returns empty list when no agents
- [X] T023 [P] Add US5 integration tests in `tests/integration_test.rs`: broadcast reaches all non-sender agents; sender's own mailbox is empty; 0-recipient cases (no agents, sender-only); empty sender/content rejected
- [X] T024 Run `cargo test && cargo clippy` and resolve all warnings and test failures

**Checkpoint**: All tests pass; clippy is clean; quickstart.md scenario executes without error.

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: No dependencies — start immediately; T001 and T002 are independent files
- **Phase 2 (Foundational)**: Depends on Phase 1 (migrations must exist for `sqlx::query!` compile-time checks) — **BLOCKS all user story phases**
- **Phase 3 (US1)**: Depends on Phase 2 — no dependency on other stories
- **Phase 4 (US2)**: Depends on Phase 3 (requires `thread_id` column and consume logic)
- **Phase 5 (US3)**: Depends on Phase 2 (agents table from Phase 1); independent of US1/US2
- **Phase 6 (US4)**: Depends on Phase 5 (agents table must be populated by register_agent)
- **Phase 7 (US5)**: Depends on Phase 3 (message insert with thread_id=None) and Phase 5/6 (agents table)
- **Phase 8 (Polish)**: Depends on all user story phases complete

### User Story Dependencies

```
Phase 1 (Migrations)
    └── Phase 2 (Message struct + DB layer)
            ├── Phase 3 [US1] Thread-Grouped Messages
            │       └── Phase 4 [US2] Send-and-Wait
            ├── Phase 5 [US3] Agent Registration
            │       └── Phase 6 [US4] Agent Discovery
            └── Phase 7 [US5] Broadcast  ← requires US1 + US3/US4
                    └── Phase 8 (Polish / Tests)
```

US3 and US4 can run in parallel with US1 and US2 (different concern, same file
— coordinate if pairing, sequential if solo).

### Within Each Phase

- `src/main.rs` tasks within a phase are sequential (same file)
- Migration files (T001, T002) are fully parallel
- Integration test tasks in Phase 8 (T020–T023) are parallel once server handlers exist

### Parallel Opportunities

```bash
# Phase 1 — run together:
T001  migrations/0002_add_thread_id.sql
T002  migrations/0003_create_agents.sql

# Phase 8 — run together after all handlers implemented:
T021  US2 integration tests
T022  US3+US4 integration tests
T023  US5 integration tests
```

---

## Implementation Strategy

### MVP (User Story 1 only — P1)

1. Phase 1: Create both migration files (T001–T002)
2. Phase 2: Update Message struct and send_message insert (T003–T005)
3. Phase 3: Add thread_id validation, filter, and consume-on-read (T006–T008)
4. **STOP AND VALIDATE**: send a message with thread_id, receive it filtered — confirm it works
5. Optional: add Phase 8 US1 tests (T020) before proceeding

### Incremental Delivery

1. Phase 1+2 → Foundation ready (migrations + struct updated)
2. Phase 3 (US1) → Thread-grouped messaging works → ship/demo
3. Phase 4 (US2) → Blocking send-and-wait works → ship/demo
4. Phase 5+6 (US3+US4) → Agent registry works → ship/demo
5. Phase 7 (US5) → Broadcast works → ship/demo
6. Phase 8 → All tests pass → ready for merge

### Solo Developer Sequence

```
T001 → T002 → T003 → T004 → T005
  → T006 → T007 → T008          [US1 done]
  → T009 → T010 → T011          [US2 done]
  → T012 → T013 → T014          [US3 done]
  → T015 → T016                 [US4 done]
  → T017 → T018 → T019          [US5 done]
  → T020 → T021 → T022 → T023 → T024
```

---

## Notes

- `[P]` = independent files, safe to run in parallel
- `[Story]` label maps each task to a specific acceptance scenario set
- All validation happens at the tool handler boundary before any DB call (Constitution §IV)
- Use `tokio::time::sleep` + `tokio::time::timeout` for send_and_wait — never `std::thread::sleep` (Constitution §II)
- `DELETE … RETURNING` requires SQLite ≥ 3.35.0 (released 2021; safe on all modern Linux distros)
- `sqlx::query!` requires compile-time DB presence; set `DATABASE_URL=sqlite:./dev.db` (or use `sqlx::query_unchecked!` for dynamic branches in receive_messages if needed)
- Run `cargo clippy` before every `cargo build` (project convention)
