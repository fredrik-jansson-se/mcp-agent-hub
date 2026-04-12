# Research: Ask Human

**Branch**: `005-ask-human` | **Date**: 2026-04-12

## Blocking Agent Wait (tokio oneshot)

**Decision**: Use `tokio::sync::oneshot` channels to block the `ask_human` tool call until an answer arrives.

**Rationale**: The agent call is an async task; a oneshot channel lets the HTTP answer handler send one value across task boundaries without a mutex-guarded polling loop. Combined with `tokio::time::timeout`, it naturally enforces the deadline.

**Alternatives considered**:
- Polling SQLite every 250 ms (same as `send_and_wait`): works but wastes resources and has up to 250 ms answer latency. Not acceptable when the answer can come within seconds.
- `tokio::sync::Notify`: simpler but carries no payload; would still require a DB read after notification.

**Pattern**:
```rust
let (tx, rx) = tokio::sync::oneshot::channel::<String>();
state.pending.lock().unwrap().insert(question_id.clone(), tx);
match tokio::time::timeout(timeout_duration, rx).await {
    Ok(Ok(answer)) => /* return answer */,
    Ok(Err(_))     => /* sender dropped — should not happen */,
    Err(_timeout)  => {
        state.pending.lock().unwrap().remove(&question_id);
        /* mark timed-out in state, return error */
    }
}
```

---

## SSE in axum 0.8

**Decision**: Use `axum::response::sse::Sse` with a `tokio_stream::wrappers::BroadcastStream` wrapping a `tokio::sync::broadcast::Sender<SsePayload>`.

**Rationale**: axum 0.8 ships built-in SSE support. `tokio::sync::broadcast` allows multiple browser tabs to each receive their own receiver. `BroadcastStream` adapts the broadcast receiver into an async `Stream` required by `Sse::new`.

**Dependency to add**: `tokio-stream = { version = "0.1", features = ["sync"] }` — needed for `BroadcastStream`. `tokio-util` is already present but does not provide `BroadcastStream`.

**Alternatives considered**:
- `futures_util::stream::unfold`: works but more boilerplate.
- Long-polling: simpler server side but worse UX (delayed updates, more requests).
- WebSockets: overkill for one-way server push.

**Pattern**:
```rust
// In router setup:
let (sse_tx, _) = tokio::sync::broadcast::channel::<SsePayload>(64);

// SSE endpoint:
async fn sse_handler(State(state): State<Arc<AskHumanState>>) -> Sse<impl Stream<Item = ...>> {
    let rx = state.sse_tx.subscribe();
    let stream = BroadcastStream::new(rx).map(|msg| {
        Ok::<Event, Infallible>(Event::default().data(serde_json::to_string(&msg?).unwrap()))
    });
    Sse::new(stream).keep_alive(KeepAlive::default())
}
```

---

## Serving the HTML Page

**Decision**: Embed the HTML page as a Rust string literal (`include_str!`) from `src/ask_human.html`.

**Rationale**: No build tool or static file server needed. The page is small (a single file with inline CSS and minimal vanilla JS). Embedding avoids runtime file-path dependencies.

**Alternatives considered**:
- `tower-http ServeDir`: adds a dependency and requires the file to be present at runtime.
- Inline string in source: makes the HTML hard to edit; `include_str!` gives the same zero-dep result with a separate, readable file.

---

## Persistence Strategy (Pending Questions Survive Restarts)

**Decision**: Store all questions in SQLite. On startup, `DELETE FROM questions WHERE status != 'pending'` to clear answered/timed-out records from the previous session.

**Rationale**: This satisfies FR-008 with minimal complexity — pending questions survive restarts, answered/timed-out records are cleared. No session IDs or additional metadata needed.

**Alternatives considered**:
- Pure in-memory state: fails FR-008; pending questions lost on restart.
- Separate in-memory answered list + only pending in SQLite: requires dual-write logic on answer submission.

---

## Timeout Configuration

**Decision**: Default 600 seconds (10 minutes), overridable via `ASK_HUMAN_TIMEOUT_SECS` environment variable read at startup.

**Rationale**: Matches spec assumption. Env var avoids hardcoding without adding a config file.

---

## Concurrent Answer Race (Two Humans Answer Same Question)

**Decision**: The HTTP answer handler acquires the oneshot sender from the in-memory map under a `Mutex` lock, removes it atomically, then sends. A second concurrent attempt finds no entry and returns HTTP 409 Conflict.

**Rationale**: The `oneshot::Sender::send` consumes the sender, so only one answer is ever delivered. The map lookup+remove under a single `Mutex` lock prevents TOCTOU races.
