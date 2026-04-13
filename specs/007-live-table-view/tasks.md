# Tasks: Live Data Table View

**Input**: Design documents from `/specs/007-live-table-view/`
**Prerequisites**: plan.md ✅, spec.md ✅, research.md ✅, data-model.md ✅, contracts/http-api.md ✅

**Tests**: Not requested in spec — no test tasks generated.

**Organization**: Tasks grouped by user story. All changes are additive to three existing files;
no new source files, migrations, or crates are required.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no blocking dependency)
- **[Story]**: Which user story this task belongs to (US1, US2, US3)
- Exact file paths included in every description

---

## Phase 1: Setup

**Purpose**: Confirm the baseline build is clean before making any changes.

- [X] T001 Run `cargo clippy && cargo test` from repository root and confirm all checks pass

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Define the shared response envelope and all five Row structs that every handler
and the route registration depend on. Must be complete before any US1 handler work.

**⚠️ CRITICAL**: No user story handler work can begin until this phase is complete.

- [X] T002 Add `DataResponse<T>` generic envelope struct (`pub rows: Vec<T>`, `pub total: i64`,
  `#[derive(Serialize)]`) and five `#[derive(Serialize, sqlx::FromRow)]` Row structs —
  `AgentDataRow`, `MessageDataRow` (with `read: bool` for the INTEGER 0/1 column),
  `KvDataRow`, `TaskDataRow` (with `owner_agent: Option<String>`), and
  `QuestionDataRow` — to `src/ask_human.rs`

**Checkpoint**: Structs compile and the project builds before proceeding to Phase 3.

---

## Phase 3: User Story 1 — View live system state at a glance (Priority: P1) 🎯 MVP

**Goal**: All five data tables are visible at the bottom of `/`, populated with live data, and
auto-refresh every 5 seconds without a page reload.

**Independent Test**: Open `/` in a browser with data in the database. Scroll below the questions
panel. Verify tables for Agents, Messages, KV Store, Tasks, and Questions appear with correct
column headings and populated rows. Wait 5 seconds and confirm the data refreshes automatically.
Verify that an empty table shows an empty-state message rather than an empty `<table>`.

### Implementation for User Story 1

- [X] T003 [US1] Implement `get_agents_data` handler in `src/ask_human.rs`: query
  `SELECT name, capabilities, registered_at FROM agents ORDER BY registered_at DESC LIMIT 50`
  and `SELECT COUNT(*) FROM agents`, return `Json(DataResponse<AgentDataRow>)`;
  on DB error return HTTP 500 `{"error": "..."}` consistent with existing handler style
- [X] T004 [US1] Implement `get_messages_data` handler in `src/ask_human.rs`: query
  `SELECT id, sender, receiver, content, sent_at, read, thread_id FROM messages ORDER BY sent_at DESC LIMIT 50`
  and `SELECT COUNT(*) FROM messages`, return `Json(DataResponse<MessageDataRow>)`
- [X] T005 [US1] Implement `get_kv_data` handler in `src/ask_human.rs`: query
  `SELECT key, value, updated_at FROM kv_store ORDER BY updated_at DESC LIMIT 50`
  and `SELECT COUNT(*) FROM kv_store`, return `Json(DataResponse<KvDataRow>)`
- [X] T006 [US1] Implement `get_tasks_data` handler in `src/ask_human.rs`: query
  `SELECT id, description, status, owner_agent, created_at, updated_at FROM tasks ORDER BY updated_at DESC LIMIT 50`
  and `SELECT COUNT(*) FROM tasks`, return `Json(DataResponse<TaskDataRow>)`
- [X] T007 [US1] Implement `get_questions_data` handler in `src/ask_human.rs`: query
  `SELECT id, question_text, status, submitted_at FROM questions ORDER BY submitted_at DESC LIMIT 50`
  and `SELECT COUNT(*) FROM questions`, return `Json(DataResponse<QuestionDataRow>)`;
  note: this endpoint is distinct from the existing `/api/questions` (ASC, no limit) — do not modify that endpoint
- [X] T008 [US1] Register five new routes in `src/lib.rs` using the existing `AskHumanState`
  router: `.route("/api/data/agents", get(get_agents_data))`,
  `.route("/api/data/messages", get(get_messages_data))`,
  `.route("/api/data/kv", get(get_kv_data))`,
  `.route("/api/data/tasks", get(get_tasks_data))`,
  `.route("/api/data/questions", get(get_questions_data))`
- [X] T009 [P] [US1] Add `<section id="data-tables">` HTML below the questions panel in
  `src/ask_human.html` containing five sub-sections — `<div id="tbl-agents">`,
  `<div id="tbl-messages">`, `<div id="tbl-kv">`, `<div id="tbl-tasks">`,
  `<div id="tbl-questions">` — each with an `<h3>` heading, a `<p class="row-count"></p>`
  indicator, and a `<div class="table-container"></div>` placeholder; add CSS for
  `#data-tables`, `.table-container`, `table`, `th`, `td`, `.empty-state`, and `.row-count`
  (this task can be done in parallel with T003–T008 — different file)
- [X] T010 [US1] Add JavaScript to `src/ask_human.html`: `function trunc(s, n)` that returns
  the first `n` characters with `…` if longer (use `n=120`); `function renderTable(containerId, data, columns)` that builds a `<table>` with `<thead>` and `<tbody>` rows using the column
  definitions, applies `trunc()` to configured fields, sets `title` attribute to the full value
  for hover display, and renders `<p class="empty-state">No data</p>` when `data.rows` is empty;
  updates the `.row-count` text to `Showing ${data.rows.length} of ${data.total} total`
- [X] T011 [US1] Add JavaScript to `src/ask_human.html`: `async function pollAll()` that
  calls `fetch` on all five `/api/data/*` endpoints (agents, messages, kv, tasks, questions)
  with `Promise.allSettled`, calls `renderTable()` for each successful response, and on any
  failure leaves the previous table content unchanged; add a connection status badge element
  `<span id="data-poll-status">` in the page header showing "Live" (green) when the most
  recent `pollAll()` call had no errors and "Offline" (red) when one or more fetches failed;
  wire up `setInterval(pollAll, 5000)` and call `pollAll()` once immediately on `DOMContentLoaded`

**Checkpoint**: All five tables render with live data and auto-refresh. The page builds and
runs. US1 is fully functional and independently testable at this point.

---

## Phase 4: User Story 2 — Monitor task and message activity in real time (Priority: P2)

**Goal**: Task status changes and message read-state changes are visually distinct so an
operator can spot stuck or failed tasks and unread messages at a glance.

**Independent Test**: Use the MCP tools or a test client to create a task, advance it through
`pending → in-progress → completed`, and send/read a message. Verify the Tasks table shows
each status with a distinct color badge and the Messages table shows unread rows differently
from read rows — all without a page reload.

### Implementation for User Story 2

- [X] T012 [US2] Add CSS classes `.status-pending`, `.status-in-progress`, `.status-completed`,
  `.status-failed` with distinct background/text colors as status badges in `src/ask_human.html`;
  update the Tasks table column definition in `renderTable()` to wrap the `status` cell value in
  `<span class="status-${row.status}">` — keep the JS generic (the column definition passes
  a `render` function or class mapping)
- [X] T013 [US2] Add a `read` column indicator to the Messages table: unread rows (`read: false`)
  should be visually distinct (e.g., `font-weight: bold` or an `●` prefix) from read rows
  (`read: true`) by applying a CSS class `.msg-unread` / `.msg-read` to the `<tr>` element in
  the Messages table render path in `src/ask_human.html`

**Checkpoint**: Task status badges and message read indicators are visible and correct.
US1 and US2 both work independently at this point.

---

## Phase 5: User Story 3 — Inspect KV store and agent registry (Priority: P3)

**Goal**: The Agents table shows capabilities as a readable comma-separated list and the KV
Store table shows values clearly, enabling operators to debug agent coordination.

**Independent Test**: Register an agent with capabilities and set a KV key via the MCP tools.
Wait for the next poll cycle (≤5 s). Verify the Agents table shows capabilities as a
comma-separated string (not a raw JSON array) and the KV Store table shows the key and value
with truncation applied to long values.

### Implementation for User Story 3

- [X] T014 [US3] In the Agents table column definition in `src/ask_human.html`, add a `render`
  function for the `capabilities` column that parses the JSON array string with
  `JSON.parse(row.capabilities)` and joins with `", "` for display; wrap in a try/catch and
  fall back to displaying the raw string if parsing fails

**Checkpoint**: All three user stories are functional and independently testable.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Final validation and release bookkeeping.

- [X] T015 Run `cargo clippy && cargo test` from repository root; confirm no clippy warnings
  introduced by the new handlers and all existing integration tests still pass
- [X] T016 Bump patch version in `Cargo.toml` and update `README.md` to document the five new
  read-only endpoints (`/api/data/agents`, `/api/data/messages`, `/api/data/kv`,
  `/api/data/tasks`, `/api/data/questions`) and the live data table section at the bottom of `/`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: No dependencies — run immediately
- **Phase 2 (Foundational)**: Depends on Phase 1 — **BLOCKS** all user story handler work
- **Phase 3 (US1)**: Depends on Phase 2; T003–T008 must complete before T010–T011 (handlers must exist before JS can poll real endpoints); T009 can start in parallel with T003–T008
- **Phase 4 (US2)**: Depends on Phase 3 (tables must render before adding status styling)
- **Phase 5 (US3)**: Depends on Phase 3 (Agents table must exist before adding capabilities parsing)
- **Phase 6 (Polish)**: Depends on all desired user stories being complete

### User Story Dependencies

- **US1 (P1)**: Can begin after Phase 2 — no dependency on US2 or US3
- **US2 (P2)**: Can begin after US1 Phase 3 checkpoint — depends on Tasks and Messages tables rendering
- **US3 (P3)**: Can begin after US1 Phase 3 checkpoint — depends on Agents table rendering
- **US2 and US3** are independent of each other and can be done in parallel (different HTML sections)

### Parallel Opportunities Within Phase 3

```
After T002 completes:

  Parallel track A (src/ask_human.rs):
    T003 → T004 → T005 → T006 → T007 → T008

  Parallel track B (src/ask_human.html):
    T009 → T010 → T011

  Tracks A and B can proceed simultaneously — different files, no conflicts.
  T008 (route registration) requires T003–T007 function names to compile.
  T010–T011 (JS poll) can be written against the endpoint contract without waiting for T003–T008.
```

### Parallel Opportunities Within Phases 4 & 5

```
After Phase 3 checkpoint:
  T012 and T013 (US2, same file src/ask_human.html) — sequential
  T014       (US3, same file src/ask_human.html) — can start after T009 (table exists)
  US2 tasks and US3 tasks touch different HTML sections but the same file — sequential in practice
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup (T001)
2. Complete Phase 2: Foundational (T002)
3. Complete Phase 3: User Story 1 (T003–T011)
4. **STOP and VALIDATE**: Open `/`, scroll to data tables, verify live refresh
5. Ship US1 — operators can immediately see all system state

### Incremental Delivery

1. Phase 1 + Phase 2 → structs compile, build green
2. Phase 3 (US1) → all five tables live, auto-refreshing → **MVP**
3. Phase 4 (US2) → task status badges and unread indicators → enhanced monitoring
4. Phase 5 (US3) → capabilities parsing → complete debugging view
5. Phase 6 → clean clippy, version bump, README updated → ready to merge

---

## Notes

- [P] tasks = different files with no blocking dependency — safe to implement concurrently
- No new crates, no new migrations, no new source files — all changes are additive
- The existing `/api/questions` endpoint (ASC, no limit) must not be modified (FR-008)
- Truncation (120 chars, `title` hover) is implemented in JavaScript, not in the Rust handlers — API responses return full values
- The `DataResponse<T>` generic envelope is reused by all five handlers — define it once in T002
- Verify quickstart.md steps manually after Phase 3 to confirm the golden path works end-to-end
