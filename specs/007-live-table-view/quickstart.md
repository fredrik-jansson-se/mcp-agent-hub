# Quickstart: 007-live-table-view

## What this adds

A live data table section at the bottom of the `/` web page. Five tables — Agents, Messages,
KV Store, Tasks, and Questions — display the 50 most-recent rows from each database table and
auto-refresh every 5 seconds without a page reload.

## Running locally

No new setup required. Use the same steps as before:

```bash
cp .env.example .env          # if not already done
cargo run
# open http://localhost:8080  — scroll to the bottom to see the data tables
```

## New endpoints

| Endpoint | Description |
|----------|-------------|
| `GET /api/data/agents` | Last 50 agents by registration time |
| `GET /api/data/messages` | Last 50 messages by send time |
| `GET /api/data/kv` | Last 50 KV entries by update time |
| `GET /api/data/tasks` | Last 50 tasks by update time |
| `GET /api/data/questions` | Last 50 questions by submission time |

All endpoints return `{ "rows": [...], "total": N }`. See `contracts/http-api.md` for full
response shapes.

## Verifying the feature

1. Start the server and open `http://localhost:8080`.
2. Scroll below the "Pending Questions" panel — the data tables section appears.
3. Use the MCP tools (or `sqlite3`) to insert data into any table.
4. Within 5 seconds the corresponding table on the page updates automatically.
5. If the server is stopped, the status indicator switches to "Offline" on the next poll cycle.
