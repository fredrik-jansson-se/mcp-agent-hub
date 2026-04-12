# Quickstart: Ask Human Feature

**Branch**: `005-ask-human`

## Prerequisites

- Rust 1.87+ (`rustup show`)
- A `.env` file (or exported env vars) with `DATABASE_URL=sqlite:mailbox.db`
- Optional: `ASK_HUMAN_TIMEOUT_SECS=600` (default 600 s / 10 min)

## Run the Server

```bash
cargo build
cargo run
# MCP at 0.0.0.0:8080
```

## Use the Web Page

Open `http://localhost:8080/` in a browser.

- Pending questions appear automatically when agents call `ask_human`.
- Type an answer and click **Submit** to respond.
- The page updates in real time via SSE — no manual refresh needed.

## Call the Tool from an Agent

```json
{
  "tool": "ask_human",
  "arguments": {
    "question": "Which environment should I deploy to?"
  }
}
```

The call blocks until the human answers or the timeout elapses (default 10 min).

## Run Tests

```bash
cargo test && cargo clippy
```

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `DATABASE_URL` | (required) | Path to SQLite DB, e.g. `sqlite:mailbox.db` |
| `HTTP_PORT` | `8080` | TCP port for the HTTP server |
| `ASK_HUMAN_TIMEOUT_SECS` | `600` | Seconds before an unanswered question times out |
