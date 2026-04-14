# Quickstart: MCP Outstanding Issues

## Prerequisites

- Rust 1.87+ with `cargo`
- `DATABASE_URL` pointing to a SQLite file (e.g. `sqlite://./dev.db`)

```bash
cp .env.example .env   # set DATABASE_URL=sqlite://./dev.db
cargo test             # runs all integration tests (in-memory SQLite)
cargo clippy           # zero-warnings gate
```

---

## User Story 1 — set_shared_value (Typo Fix Verification)

**Test scenario**: Store and retrieve a value end-to-end.

```rust
// Confirm tool name is correctly registered (not "set_shared_valuevalue")
let result = server.set_shared_value(Parameters(SetValueParams {
    key: "x".into(),
    value: serde_json::json!("y"),
})).await;
assert!(!result.is_error.unwrap_or(false));

let result = server.get_shared_value(Parameters(GetValueParams {
    key: "x".into(),
})).await;
assert_eq!(ok_text(result), "\"y\"");
```

---

## User Story 2 — get_history Filters

**Test scenario**: Role and thread_id filtering.

```rust
// After sending messages from alice→bob (thread T1) and bob→alice (thread T2):

// role=sender — only alice's outgoing messages
let json = ok_text(server.get_history(Parameters(GetHistoryParams {
    agent: "alice".into(),
    role: Some("sender".into()),
    thread_id: None,
})).await);
// → all entries have direction = "sent"

// thread_id filter — only thread T1
let json = ok_text(server.get_history(Parameters(GetHistoryParams {
    agent: "alice".into(),
    role: None,
    thread_id: Some("T1".into()),
})).await);
// → all entries have thread_id = "T1"

// Combined: role=sender AND thread_id=T1
let json = ok_text(server.get_history(Parameters(GetHistoryParams {
    agent: "alice".into(),
    role: Some("sender".into()),
    thread_id: Some("T1".into()),
})).await);
// → entries where alice is sender AND thread_id = "T1"

// Invalid role → error
let result = server.get_history(Parameters(GetHistoryParams {
    agent: "alice".into(),
    role: Some("invalid".into()),
    thread_id: None,
})).await;
assert!(result.is_error.unwrap_or(false));
```

---

## User Story 3 — Capability-Scoped Task Claiming

**Test scenario**: Only matching agents can claim capability-gated tasks.

```rust
// Create task requiring "python"
let id_json = ok_text(server.create_task(Parameters(CreateTaskParams {
    description: "Run Python script".into(),
    metadata: None,
    required_capabilities: Some(vec!["python".into()]),
})).await);
// → {"task_id": "..."}

// Shell agent cannot claim it
let result = server.claim_task(Parameters(ClaimTaskParams {
    agent: "shell-agent".into(),
    capabilities: Some(vec!["shell".into()]),
})).await;
assert_eq!(ok_text(result), "No tasks available");

// Python agent can claim it
let result = server.claim_task(Parameters(ClaimTaskParams {
    agent: "python-agent".into(),
    capabilities: Some(vec!["python".into()]),
})).await;
let task: serde_json::Value = serde_json::from_str(&ok_text(result)).unwrap();
assert_eq!(task["status"], "in-progress");
assert_eq!(task["owner_agent"], "python-agent");
```

---

## User Story 4 — Deregister Agent + last_seen

**Test scenario**: Register, deregister, confirm removal, verify last_seen.

```rust
// Register
ok_text(server.register_agent(Parameters(RegisterAgentParams {
    name: "agent-a".into(),
    capabilities: vec![],
})).await);

// list_agents shows last_seen
let json = ok_text(server.list_agents().await);
let agents: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
assert!(agents[0]["last_seen"].is_string());

// Deregister
ok_text(server.deregister_agent(Parameters(DeregisterAgentParams {
    name: "agent-a".into(),
})).await);

// Gone from list
let json = ok_text(server.list_agents().await);
let agents: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
assert!(agents.is_empty());

// Deregister non-existent → error
let result = server.deregister_agent(Parameters(DeregisterAgentParams {
    name: "ghost".into(),
})).await;
assert!(result.is_error.unwrap_or(false));
```

---

## User Story 5 — get_task by ID

**Test scenario**: Lookup by ID, not-found case, empty ID validation.

```rust
// Create task, capture ID
let id_json = ok_text(server.create_task(Parameters(CreateTaskParams {
    description: "My task".into(),
    metadata: None,
    required_capabilities: None,
})).await);
let task_id: String = serde_json::from_str::<serde_json::Value>(&id_json).unwrap()
    ["task_id"].as_str().unwrap().to_string();

// Fetch by ID
let json = ok_text(server.get_task(Parameters(GetTaskParams {
    task_id: task_id.clone(),
})).await);
let task: serde_json::Value = serde_json::from_str(&json).unwrap();
assert_eq!(task["description"], "My task");
assert_eq!(task["status"], "pending");

// Not found → "not found" success message
let result = server.get_task(Parameters(GetTaskParams {
    task_id: "nonexistent-id".into(),
})).await;
assert_eq!(ok_text(result), "not found");

// Empty ID → error
let result = server.get_task(Parameters(GetTaskParams {
    task_id: "".into(),
})).await;
assert!(result.is_error.unwrap_or(false));
```
