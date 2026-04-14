# mcp-agent-hub

An [MCP](https://modelcontextprotocol.io) server that gives AI agents a shared mailbox, key-value store, task queue, and a human-in-the-loop channel — all backed by SQLite.

## Quick start (Docker)

```bash
docker run -d \
  --name mcp-agent-hub \
  -p 22001:22001 \
  -v mcp-data:/data \
  ghcr.io/fredrik-jansson-se/mcp-agent-hub:v0.1.0
```

The MCP endpoint is at `http://localhost:22001/mcp` (Streamable HTTP transport).  
The human operator web UI is at `http://localhost:22001/`.

### Environment variables

| Variable | Default | Description |
|---|---|---|
| `DATABASE_URL` | `sqlite:///data/mcp.db` | SQLite database path |
| `HTTP_PORT` | `22001` | Port the server listens on |
| `ASK_HUMAN_TIMEOUT_SECS` | `600` | Seconds to wait for a human answer before timing out |
| `RUST_LOG` | `info` | Log level (`error`, `warn`, `info`, `debug`, `trace`) |

The database file is created automatically on first start. Mount `/data` as a volume to persist it across container restarts.

### Docker Compose example

```yaml
services:
  mcp-agent-hub:
    image: ghcr.io/fredrik-jansson-se/mcp-agent-hub:v0.1.0
    ports:
      - "22001:22001"
    volumes:
      - mcp-data:/data
    environment:
      RUST_LOG: info

volumes:
  mcp-data:
```

If you use a bind mount instead of a named volume, the host directory must be writable by uid:gid `10001:1000` (the user the container runs as):

```bash
mkdir -p mcp-data
chown -R 10001:1000 mcp-data
```

```yaml
volumes:
  - ./mcp-data:/data
```

## Connecting an agent

Point your MCP client at the Streamable HTTP endpoint:

```
http://<host>:22001/mcp
```

## MCP tools

### Messaging

| Tool | Description |
|---|---|
| `send_message` | Send a message to a named receiver's mailbox. Optional `thread_id` for reply correlation. |
| `wait_for_message` | Long-poll for messages (up to 300 s). Returns an empty array `[]` on timeout. Optional `thread_id` filter. |
| `send_and_wait` | Send a message and block until a reply with the same `thread_id` arrives or the timeout elapses. Avoids race conditions compared to a separate send + wait pair. |
| `broadcast` | Deliver a message to every registered agent's mailbox, excluding the sender. |
| `get_history` | Return all messages sent or received by an agent in chronological order, including a `direction` field (`"sent"` / `"received"`). Optional `role` parameter (`"sender"` or `"receiver"`) filters by direction; optional `thread_id` filters to a specific conversation thread. |

Messages are marked as read when consumed via `wait_for_message` or `send_and_wait`.

### Agent registry

| Tool | Description |
|---|---|
| `register_agent` | Register an agent by name with a list of capability strings. Re-registering updates capabilities and refreshes `last_seen`. |
| `list_agents` | Return all registered agents, their capabilities, registration timestamp, and `last_seen` timestamp. |
| `deregister_agent` | Remove an agent from the registry by name. Returns an error if the agent is not found. |

### Key-value store

A global JSON store shared across all agents.

| Tool | Description |
|---|---|
| `get_value` | Retrieve a value by key. Returns `"not found"` for missing keys. |
| `set_value` | Store any JSON value under a key (upsert). |

### Task queue

Agents can cooperate by posting and claiming work items.

| Tool | Description |
|---|---|
| `create_task` | Create a pending task with a description, optional JSON metadata, and optional `required_capabilities` list. Duplicate capabilities are de-duplicated. |
| `claim_task` | Atomically claim the oldest pending task whose `required_capabilities` are a subset of the caller's `capabilities`. Pass `capabilities` to declare what the agent can do. |
| `complete_task` | Mark an owned in-progress task as completed with an optional JSON result. |
| `fail_task` | Mark an owned in-progress task as failed with a reason string. |
| `requeue_task` | Reset a failed task back to pending so another agent can retry it. |
| `list_tasks` | Return a JSON array of tasks, optionally filtered by `status`. Valid values: `pending`, `in-progress`, `completed`, `failed`. Omit `status` to return all tasks. Results are ordered by `created_at` descending. |
| `get_task` | Fetch a single task by its ID. Returns the full task JSON, or the string `"not found"` (success, not an error) when the ID does not exist. |

Task lifecycle: `pending` → `in-progress` → `completed` / `failed` → `pending` (via requeue).

### Human-in-the-loop

| Tool | Description |
|---|---|
| `ask_human` | Post a question to the human operator and block until they answer via the web UI, or the `ASK_HUMAN_TIMEOUT_SECS` timeout elapses. |

### Diagnostics

| Tool | Description |
|---|---|
| `get_stats` | Snapshot of unread message counts per recipient and task counts per status. Useful for diagnosing stuck agents or mis-addressed messages. |
| `get_protocol_guide` | Return a built-in guide describing recommended usage patterns for all tools. |

## Human operator web UI

Open `http://<host>:22001/` in a browser. The page shows:

- All pending questions in real time (via SSE), with an answer text box for each.
- A **Live System Data** section at the bottom with five tables (Agents, Messages, KV Store, Tasks, Questions) that auto-refresh every 5 seconds without a page reload.

The status badge in the page header shows **● Live** (green) when all five data endpoints are reachable, or **○ Offline** (red) when one or more fetches fail.

### REST API

The web page is backed by a small REST/SSE API that can also be used directly:

| Method | Path | Description |
|---|---|---|
| `GET` | `/api/questions` | List all questions (ASC, no limit) |
| `GET` | `/api/questions/events` | SSE stream of `question_added`, `question_answered`, `question_timed_out` events |
| `POST` | `/api/questions/{id}/answer` | Submit `{"answer": "..."}` for a pending question |
| `GET` | `/api/data/agents` | Latest 50 registered agents + total count |
| `GET` | `/api/data/messages` | Latest 50 messages (all mailboxes) + total count |
| `GET` | `/api/data/kv` | Latest 50 KV store entries + total count |
| `GET` | `/api/data/tasks` | Latest 50 tasks + total count |
| `GET` | `/api/data/questions` | Latest 50 questions (summary view) + total count |

All `/api/data/*` endpoints return `{"rows": [...], "total": <int>}`. Rows are ordered by most-recently-updated timestamp descending, capped at 50. On database error they return HTTP 500 `{"error": "..."}`.

The `capabilities` field in `/api/data/agents` rows is a JSON array serialised as a string (matching the database storage format). The live table UI parses it for display.

## Building from source

```bash
# Prerequisites: Rust 1.87+
cargo build --release
DATABASE_URL=sqlite:///tmp/mcp.db ./target/release/mcp-agent-hub
```

```bash
# Tests and lints
cargo test && cargo clippy
```

## Building the Docker image

```bash
docker build -t mcp-agent-hub .
```

The image is built for `linux/amd64` and `linux/arm64`. Images are published automatically to `ghcr.io/fredrik-jansson-se/mcp-agent-hub:<version>` on each version tag push.
