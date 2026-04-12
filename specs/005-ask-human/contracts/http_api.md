# HTTP API Contract: Ask Human Endpoints

**Base URL**: `http://<host>:<HTTP_PORT>` (default port 8080)

---

## GET /

Serves the human-facing HTML page.

**Response**: `200 OK`, `Content-Type: text/html; charset=utf-8`

The page:
- Fetches `/api/questions` on load and renders all questions grouped by status.
- Opens an SSE connection to `/api/questions/events` and updates the DOM on each event without a page reload.
- Shows a text area + submit button for each pending question.
- Shows timed-out questions with a distinct visual style; the submit button remains enabled (FR-012).
- Shows answered questions as resolved with no input form.
- Prevents submission of an empty answer (FR-007, client-side validation).

---

## GET /api/questions

Return all questions currently visible on the web page (pending + answered + timed-out from the current process lifetime).

**Response**: `200 OK`, `Content-Type: application/json`

```json
[
  {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "question_text": "What is the project deadline?",
    "submitted_at": "2026-04-12T10:30:00Z",
    "status": "pending"
  },
  {
    "id": "6ba7b810-9dad-11d1-80b4-00c04fd430c8",
    "question_text": "Should I use tabs or spaces?",
    "submitted_at": "2026-04-12T10:25:00Z",
    "status": "answered"
  }
]
```

**Implementation note**: Reads from the `questions` SQLite table. Because answered/timed-out records are cleared on startup, only the current session's resolved questions appear.

---

## POST /api/questions/{id}/answer

Submit the human's answer for a pending (or timed-out) question.

**Request body**: `application/json`
```json
{ "answer": "Next Friday, the 17th." }
```

**Success** (`200 OK`):
```json
{ "ok": true }
```

**Error responses**:

| Status | Condition | Body |
|--------|-----------|------|
| `400 Bad Request` | `answer` is empty | `{ "error": "answer must be non-empty" }` |
| `404 Not Found` | `id` not in SQLite | `{ "error": "question not found" }` |
| `409 Conflict` | Question is not pending (already answered or timed out — no oneshot sender in map) | `{ "error": "question is not awaiting an answer" }` |

**Behaviour**:
1. Validates `answer` is non-empty (400 if not).
2. Looks up `id` in SQLite; returns 404 if absent.
3. Under `AskHumanState::pending` mutex lock, removes the oneshot sender for `id`. If absent (question timed out or already answered), returns 409.
4. Sends the answer string via the oneshot sender.
5. Returns `200 { "ok": true }`. (The MCP tool handler updates SQLite and fires the SSE event asynchronously.)

---

## GET /api/questions/events

Server-Sent Events stream. The browser holds this connection open to receive real-time updates.

**Response**: `200 OK`, `Content-Type: text/event-stream`

**Event format** (each event is a JSON-encoded `SsePayload`):

```
data: {"event":"question_added","id":"<uuid>","question_text":"...","submitted_at":"..."}

data: {"event":"question_answered","id":"<uuid>"}

data: {"event":"question_timed_out","id":"<uuid>"}
```

Keep-alive pings are sent every 15 seconds (axum `KeepAlive::default()`).
