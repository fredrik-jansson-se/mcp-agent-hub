# Quickstart: MCP Mailbox Server

## Prerequisites

- Rust 1.87+ (edition 2024)
- No external database server required — SQLite is embedded

## Setup

### 1. Configure environment

Create a `.env` file in the project root:

```env
DATABASE_URL=sqlite://dev.db
```

The database file is created automatically on first run. No migration tooling
is required. The server automatically creates the `messages` table on startup.

### 2. Build and run

```bash
cargo build --release
DATABASE_URL=sqlite://dev.db ./target/release/mcp-mailbox
```

The server starts and listens on `http://0.0.0.0:8080`. The MCP endpoint is at `/mcp`.

If the database connection fails, the server logs an error and exits with a non-zero code.

## Using with an MCP Client

The server uses Streamable HTTP transport (MCP 2025). Connect your MCP client to:

```
http://localhost:8080/mcp
```

**Claude Desktop** (`claude_desktop_config.json`):

```json
{
  "mcpServers": {
    "mailbox": {
      "url": "http://localhost:8080/mcp"
    }
  }
}
```

## Example Interactions

**Send a message**:
```
Tool: send_message
  sender: "alice"
  receiver: "bob"
  content: "Hey Bob, meeting at 3pm?"
→ "Message sent"
```

**Receive messages**:
```
Tool: receive_messages
  receiver: "bob"
→ [{"id":"...","sender":"alice","content":"Hey Bob, meeting at 3pm?","sent_at":"2026-04-11T..."}]
```

**Empty mailbox**:
```
Tool: receive_messages
  receiver: "carol"
→ []
```

## Development

```bash
# Lint (required before build per project guidelines)
cargo clippy

# Test
cargo test

# Both
cargo test && cargo clippy
```
