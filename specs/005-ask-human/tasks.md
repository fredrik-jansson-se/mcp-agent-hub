# Tasks: Ask Human

**Input**: Design documents from `/specs/005-ask-human/`
**Prerequisites**: plan.md ✅, spec.md ✅, research.md ✅, data-model.md ✅, contracts/ ✅, quickstart.md ✅

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1, US2, US3)
- Exact file paths included in all descriptions

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Add the new dependency and create the SQLite migration — prerequisites for everything else.

- [X] T001 Add `tokio-stream = { version = "0.1", features = ["sync"] }` to `Cargo.toml`
- [X] T002 Create `migrations/0007_create_questions.sql` with `questions` table and `idx_questions_status` index per data-model.md

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core shared structures and server wiring that all user stories depend on.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [X] T003 Create `src/ask_human.rs` module: define `AskHumanState` struct (`pending: Mutex<HashMap<String, oneshot::Sender<String>>>`, `sse_tx: broadcast::Sender<SsePayload>`, `pool: SqlitePool`, `timeout: Duration`) and `SsePayload` enum (`QuestionAdded`, `QuestionAnswered`, `QuestionTimedOut`) per data-model.md
- [X] T004 Add `mod ask_human;` to `src/lib.rs`; extend the existing axum router with routes: `GET /`, `GET /api/questions`, `POST /api/questions/:id/answer`, `GET /api/questions/events`; pass `Arc<AskHumanState>` as axum `State`
- [X] T005 In `src/lib.rs` `run()` (before serving): read `ASK_HUMAN_TIMEOUT_SECS` env var (default 600), create `AskHumanState`, run startup cleanup `DELETE FROM questions WHERE status != 'pending'` via sqlx

**Checkpoint**: Foundation ready — all three user story phases can now proceed sequentially.

---

## Phase 3: User Story 1 — Agent Submits a Question (Priority: P1) 🎯 MVP

**Goal**: An agent can call `ask_human` with a question; the question is validated, persisted in SQLite, broadcast via SSE, and the call blocks awaiting an answer.

**Independent Test**: Call the `ask_human` MCP tool with a non-empty question; verify the row appears in SQLite with `status = 'pending'`; verify the GET `/api/questions` JSON response contains the new question; verify calling with an empty question returns an MCP error `"question must be non-empty"`.

- [X] T006 [US1] Implement the `ask_human` MCP tool registration in `src/lib.rs`: declare the tool using `schemars`-derived JSON schema; validate `question` is non-empty (return MCP tool error if empty)
- [X] T007 [US1] In `src/lib.rs` `ask_human` handler: insert a new row into `questions` (`id = UUIDv4`, `question_text`, `submitted_at = strftime(...)`, `status = 'pending'`) via sqlx; broadcast `SsePayload::QuestionAdded` on `sse_tx`; store a `oneshot::Sender<String>` in `AskHumanState::pending` under the new question id
- [X] T008 [P] [US1] Implement `GET /api/questions` handler in `src/ask_human.rs`: query all rows from `questions` table; return JSON array of `{ id, question_text, submitted_at, status }` per http_api.md contract

**Checkpoint**: User Story 1 is independently testable — questions can be submitted, persisted, and listed.

---

## Phase 4: User Story 2 — Human Views and Answers Questions (Priority: P1)

**Goal**: A human can open the web page, see all questions grouped by status with live SSE updates, and submit a non-empty answer for a pending question.

**Independent Test**: Seed a `pending` question directly in SQLite; open `http://localhost:8080/` in a browser; verify the question appears; submit an answer and verify the row status changes to `answered` in SQLite and a `200 { "ok": true }` response is returned; verify submitting an empty answer returns `400`; verify answering a non-existent id returns `404`; verify answering an already-answered question returns `409`.

- [X] T009 [P] [US2] Create `src/ask_human.html`: single-file HTML page with inline CSS and vanilla JS; fetches `/api/questions` on load and renders questions grouped into pending, answered, and timed-out sections; shows a textarea + submit button for pending and timed-out questions (FR-012); timed-out questions use a distinct visual style; answered questions show no input; client-side validation prevents empty answer submission (FR-007)
- [X] T010 [P] [US2] Implement `GET /` handler in `src/ask_human.rs`: serve `src/ask_human.html` using `include_str!` as `text/html; charset=utf-8`
- [X] T011 [US2] Implement `POST /api/questions/:id/answer` handler in `src/ask_human.rs`: validate `answer` non-empty (400); look up `id` in SQLite (404 if absent); under `AskHumanState::pending` mutex lock, remove the oneshot sender — return 409 if absent; send answer via oneshot sender; return `200 { "ok": true }` per http_api.md contract
- [X] T012 [US2] Implement `GET /api/questions/events` SSE handler in `src/ask_human.rs`: subscribe to `sse_tx` broadcast channel; wrap receiver in `BroadcastStream`; map each `SsePayload` to an `axum::response::sse::Event` with JSON-serialized data; return `Sse::new(stream).keep_alive(KeepAlive::default())` per research.md SSE pattern
- [X] T013 [US2] Wire SSE page-update JS in `src/ask_human.html`: open `EventSource` to `/api/questions/events`; on `question_added` insert a new pending question card into the DOM; on `question_answered` move the card to the answered section; on `question_timed_out` move the card to the timed-out section with distinct styling

**Checkpoint**: User Stories 1 and 2 are independently functional — questions can be submitted by agents and answered by humans via the web page.

---

## Phase 5: User Story 3 — Agent Receives the Answer (Priority: P2)

**Goal**: The blocked `ask_human` tool call receives the human's answer and returns it to the agent; if no answer arrives within the timeout, the agent receives a clear error.

**Independent Test**: Call `ask_human` in one async task; answer via `POST /api/questions/:id/answer` in a second task; verify the first task receives the answer text as the MCP success result. Then call `ask_human` with a very short timeout (set `ASK_HUMAN_TIMEOUT_SECS=1`); let it expire; verify the tool returns an error matching `"No answer received within 1 seconds"`.

- [X] T014 [US3] In `src/lib.rs` `ask_human` handler: after storing the oneshot sender (T007), await `tokio::time::timeout(state.timeout, rx)`; on `Ok(Ok(answer))`: update `questions` row `status = 'answered'` in SQLite, broadcast `SsePayload::QuestionAnswered { id }` on `sse_tx`, return `CallToolResult::success` with answer text per ask_human_tool.md contract
- [X] T015 [US3] In `src/lib.rs` `ask_human` handler timeout arm: remove the oneshot sender from `AskHumanState::pending` (if still present); update `questions` row `status = 'timed-out'` in SQLite; broadcast `SsePayload::QuestionTimedOut { id }` on `sse_tx`; return MCP tool error `"No answer received within <N> seconds"` per ask_human_tool.md contract

**Checkpoint**: Full round-trip is working — agent submits, human answers, agent receives response; timeout path unblocks agent within 5 s of expiry (SC-006).

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Verify correctness, clean up, and validate the end-to-end quickstart.

- [X] T016 [P] Run `cargo clippy` and fix all warnings in `src/ask_human.rs` and `src/lib.rs`
- [X] T017 Run `cargo test` and confirm all existing tests still pass
- [ ] T018 Validate end-to-end flow manually against `specs/005-ask-human/quickstart.md`: start server, open browser, call tool, answer question, verify agent receives answer

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies — start immediately
- **Foundational (Phase 2)**: Depends on Phase 1 completion — **BLOCKS all user stories**
- **User Story Phases (3–5)**: All depend on Phase 2 completion; must proceed in priority order (US1 → US2 → US3) since US3 completes the handler started in US1
- **Polish (Phase 6)**: Depends on all user stories being complete

### User Story Dependencies

- **US1 (P1)**: Can start after Foundational — no dependencies on other stories
- **US2 (P1)**: Can start after Foundational — independent (HTTP + HTML layer); T011/T012/T013 depend on US1 data structures but not US1 tasks completing first
- **US3 (P2)**: Depends on US1 (T006/T007 create the oneshot+db scaffolding US3 completes) and US2 (T011 sends the oneshot that US3 receives)

### Within Each User Story

- Models / state structures before handlers
- DB operations before SSE broadcast in the same handler
- HTML page (T009) and SSE handler (T012) are independent of each other [P]
- Answer handler (T011) before answer-delivery completion (T014/T015)

### Parallel Opportunities

- T008 (`GET /api/questions`) is independent of T009/T010/T011/T012 — can be written in parallel
- T009 (HTML page) and T010 (`GET /`) can be written in parallel with T011/T012
- T016 (`cargo clippy`) and T017 (`cargo test`) can be run in parallel

---

## Parallel Example: User Story 2

```
# These tasks touch different files/concerns and can be worked on in parallel:
T009  Create src/ask_human.html (HTML + JS, no Rust)
T010  Implement GET / handler in src/ask_human.rs
T011  Implement POST /api/questions/:id/answer in src/ask_human.rs
T012  Implement GET /api/questions/events SSE handler in src/ask_human.rs
```

---

## Implementation Strategy

### MVP First (User Stories 1 + 2 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL — blocks all stories)
3. Complete Phase 3: User Story 1 — agent can submit questions
4. Complete Phase 4: User Story 2 — human can view and answer questions
5. **STOP and VALIDATE**: questions flow from agent → web page → answer persisted
6. Deploy/demo — this is already useful without US3 (answer text visible in DB)

### Incremental Delivery

1. Setup + Foundational → infrastructure ready
2. US1 → questions stored and listed (**MVP milestone**)
3. US2 → web page live with SSE updates
4. US3 → full round-trip; agent unblocked on answer or timeout
5. Polish → clean, validated, documented

---

## Notes

- [P] tasks = different files, no unresolved dependencies — safe to parallelize
- [Story] label maps each task to its user story for traceability
- No test tasks generated — tests were not requested in spec.md or quickstart.md
- The `ask_human` handler in US1 (T006/T007) intentionally leaves the await/return path for US3 (T014/T015); add a `todo!()` placeholder so it compiles between phases
- Commit after each checkpoint to preserve independently testable increments
