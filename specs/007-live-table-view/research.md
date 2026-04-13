# Research: 007-live-table-view

All technology for this feature is already established in the project. No NEEDS CLARIFICATION
items were found. Decisions below record the choices made during planning.

---

## Decision 1: Endpoint routing — `/api/data/{entity}` prefix

**Decision**: New endpoints live under `/api/data/`: `/api/data/agents`, `/api/data/messages`,
`/api/data/kv`, `/api/data/tasks`, `/api/data/questions`.

**Rationale**: The existing `/api/questions` endpoint exists for the interactive panel (ordered
ASC, no row limit). Adding a `/api/data/questions` endpoint with DESC ordering and a 50-row
cap avoids any ambiguity and fully satisfies FR-008 (existing behaviour unaffected).

**Alternatives considered**:
- Modify `/api/questions` with query-param flags (`?order=desc&limit=50`) — rejected; adds
  complexity and risk to an endpoint the interactive panel depends on.
- Use `/api/tables/` prefix — cosmetically equivalent; `/api/data/` is more self-documenting.

---

## Decision 2: State sharing — reuse `AskHumanState`

**Decision**: New handler functions live in `ask_human.rs` and accept
`State<Arc<AskHumanState>>`. They access `state.pool` for database queries — the same pattern
used by `list_questions` and `submit_answer`.

**Rationale**: `AskHumanState` already carries a `SqlitePool`. Creating a separate state struct
would require either a second `.with_state()` call (requires Router type wrangling) or
extracting the pool into shared state — unnecessary complexity for 5 read-only handlers.

**Alternatives considered**:
- New `DataState { pool }` struct — rejected; pure overhead, same pool.
- Pass pool as an axum Extension — rejected; axum Extension is for cases where the value comes
  from middleware; `with_state` is the idiomatic approach here.

---

## Decision 3: Row limit applied at SQL level

**Decision**: Each query uses `ORDER BY <timestamp_col> DESC LIMIT 50` at the database level.

**Rationale**: Cheaper than fetching all rows and truncating in the handler. SQLite returns the
50 most-recent rows efficiently via the index on timestamp columns.

**Alternatives considered**:
- Fetch all rows, take last 50 in Rust — rejected; unnecessary memory and serialization.
- Accept a `?limit=N` query parameter — out of scope per spec assumptions; default 50 is fixed.

---

## Decision 4: Polling approach — client-side `setInterval`

**Decision**: The HTML page uses `setInterval(pollAll, 5000)` to fetch all five endpoints on a
fixed cadence. On failure, fetch errors are caught and a connection-status banner is shown.

**Rationale**: The spec assumptions explicitly state "Poll-based refresh (every 5 seconds) is
acceptable for all tables; SSE push is not extended to the new tables in this iteration."

**Alternatives considered**:
- Extend SSE channel to broadcast table-change events — explicitly deferred by spec.
- Use a single aggregated endpoint `/api/data/all` — simpler HTTP traffic but harder to extend
  and harder to display partial failures; five independent fetches is the safer choice.

---

## Decision 5: Truncation in the HTML layer

**Decision**: Content/value/description fields are truncated in JavaScript at 120 characters,
with the full text placed in the `title` attribute for hover display.

**Rationale**: Keeping the API responses untruncated preserves their utility if consumed
programmatically. Truncation is a display concern and belongs in the presentation layer.
Spec assumption: "Truncation limit for long text fields is 120 characters displayed, full text
shown on title/hover."

**Alternatives considered**:
- Truncate server-side in the handler — rejected; API responses should be complete data.

---

## Decision 6: Connection status indicator

**Decision**: A single status badge in the page header (shared with the questions panel) tracks
polling state. It switches between "Live" and "Offline" based on whether the most recent batch
of data-table fetches succeeded or failed.

**Rationale**: FR-009 requires reflecting the live/offline state. The existing SSE connection
status indicator for the questions panel is separate; the new indicator covers the polling
mechanism for the data tables.

**Alternatives considered**:
- Reuse the SSE connection indicator — rejected; SSE and polling are independent transports.

---

## Decision 7: No new migrations

**Decision**: All five tables (agents, messages, kv_store, tasks, questions) already exist.
No `migrations/0008_*.sql` file is needed.

**Rationale**: The feature is entirely read-only. The existing schema satisfies all display
requirements (FR-002, FR-003).

**Alternatives considered**: N/A.
