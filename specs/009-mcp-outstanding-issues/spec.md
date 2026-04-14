# Feature Specification: MCP Outstanding Issues — Bug Fixes and Feature Gaps

**Feature Branch**: `009-mcp-outstanding-issues`
**Created**: 2026-04-14
**Status**: Draft
**Input**: User description: "Message-Bus MCP — Outstanding Issues Spec Kit"

## User Scenarios & Testing *(mandatory)*

### User Story 1 — Fix Tool Name Typo: set_shared_value (Priority: P1)

An agent attempts to store a value in the shared key-value store by calling the tool named `set_shared_value`. Currently the tool is registered under the name `set_shared_valuevalue` (double suffix), so every call to the correct name silently fails — the tool is never found.

**Why this priority**: This is a high-severity bug that silently breaks all KV write operations. No data is persisted when agents call the tool with the correct name, making the entire KV store write path non-functional. Must be fixed before any other work.

**Independent Test**: Can be fully tested by calling `set_shared_value(key="x", value="y")` and then calling `get_shared_value(key="x")` — the retrieved value must equal `"y"`.

**Acceptance Scenarios**:

1. **Given** the message bus server is running, **When** an agent calls `set_shared_value` with a valid key and value, **Then** the call succeeds and the value is persisted.
2. **Given** a value has been stored via `set_shared_value`, **When** another agent calls `get_shared_value` with the same key, **Then** the stored value is returned.
3. **Given** the message bus server is running, **When** an agent calls the old (misspelled) tool name `set_shared_valuevalue`, **Then** the server returns a "tool not found" error (the old name is no longer registered).

---

### User Story 2 — Extend get_history with Thread and Role Filters (Priority: P2)

An agent wants to audit its communication history with fine-grained control: it may want to see only messages it sent, only messages it received, or only messages within a specific conversation thread — without scanning the full history list client-side.

**Why this priority**: The protocol guide currently describes `get_history` with `sender`, `recipient`, and `thread_id` parameters, but the actual tool only accepts `agent`. Agents following the guide pass parameters that are silently ignored. Extending the tool to match the documented contract resolves both the implementation gap and the documentation drift.

**Independent Test**: Can be fully tested in isolation by calling `get_history(agent="A", role="sender")` and verifying only messages where agent A is the sender are returned; and `get_history(agent="A", thread_id="T1")` returning only messages in thread T1.

**Acceptance Scenarios**:

1. **Given** agent A has sent and received messages across multiple threads, **When** `get_history(agent="A")` is called with no filters, **Then** all messages sent or received by A are returned (existing behavior preserved).
2. **Given** agent A has sent and received messages, **When** `get_history(agent="A", role="sender")` is called, **Then** only messages where A is the sender are returned.
3. **Given** agent A has sent and received messages, **When** `get_history(agent="A", role="receiver")` is called, **Then** only messages where A is the receiver are returned.
4. **Given** agent A has messages in thread "T1" and thread "T2", **When** `get_history(agent="A", thread_id="T1")` is called, **Then** only messages in thread "T1" are returned.
5. **Given** agent A has messages in multiple threads, **When** `get_history(agent="A", role="sender", thread_id="T1")` is called, **Then** only messages sent by A within thread "T1" are returned.
6. **Given** no messages exist for the given filter combination, **When** `get_history` is called with those filters, **Then** an empty list is returned (not an error).
7. **Given** an invalid value for `role` (not `"sender"`, `"receiver"`, or absent), **When** `get_history` is called, **Then** a structured error is returned describing the valid values.

---

### User Story 3 — Capability-Scoped Task Claiming (Priority: P3)

A team of specialized agents (e.g., one with Python skills, one with shell skills) shares a common task queue. When a task requires specific capabilities, only agents that possess all of those capabilities should be able to claim it. Currently any agent claims any task regardless of fit, causing wasted work when agents receive tasks they cannot perform.

**Why this priority**: This is a medium-severity feature gap that blocks meaningful agent specialization. Without it, task routing is random and agents must reject work after claiming it, creating race conditions and wasted cycles.

**Independent Test**: Can be fully tested by creating a task with `required_capabilities=["python"]`, then calling `claim_task(agent="shell-agent", capabilities=["shell"])` — no task should be claimed — then calling `claim_task(agent="python-agent", capabilities=["python"])` — the task should be claimed.

**Acceptance Scenarios**:

1. **Given** a task is created with no `required_capabilities`, **When** any agent calls `claim_task` regardless of its capabilities, **Then** the task is eligible to be claimed.
2. **Given** a task is created with `required_capabilities=["python", "shell"]`, **When** an agent with `capabilities=["python", "shell", "git"]` calls `claim_task`, **Then** the task is claimed (agent's caps are a superset).
3. **Given** a task is created with `required_capabilities=["python", "shell"]`, **When** an agent with `capabilities=["python"]` calls `claim_task`, **Then** the task is not claimed (missing "shell").
4. **Given** multiple pending tasks with different `required_capabilities`, **When** an agent with `capabilities=["python"]` calls `claim_task`, **Then** only the oldest task whose `required_capabilities` are fully covered by `["python"]` is claimed.
5. **Given** no eligible tasks match the agent's capabilities, **When** `claim_task` is called, **Then** the response indicates no tasks are available (same message as an empty queue).
6. **Given** `claim_task` is called without the `capabilities` parameter (omitted or empty list), **Then** only tasks with no `required_capabilities` are eligible to be claimed.

---

### User Story 4 — Deregister Agent (Priority: P4)

An operator or agent wants to remove a stale or terminated agent from the registry so that `list_agents` reflects only currently active participants. Today, agents accumulate in the registry indefinitely and can only be cleared by restarting the server.

**Why this priority**: Low severity — the server functions correctly without this. However, long-running deployments accumulate stale entries that mislead agents inspecting the registry. A `deregister_agent` tool and a `last_seen` timestamp give operators and agents the tools to manage registry hygiene without restarts.

**Independent Test**: Can be fully tested by registering agent "A", calling `deregister_agent(name="A")`, then calling `list_agents` — agent "A" must not appear.

**Acceptance Scenarios**:

1. **Given** agent "A" is registered, **When** `deregister_agent(name="A")` is called, **Then** agent "A" is removed from the registry and a success confirmation is returned.
2. **Given** agent "A" is not registered, **When** `deregister_agent(name="A")` is called, **Then** a structured error is returned indicating the agent was not found.
3. **Given** agent "A" has been deregistered, **When** `list_agents` is called, **Then** agent "A" does not appear in the list.
4. **Given** agent "A" is registered and calls `register_agent` again to update its capabilities, **When** `list_agents` is called, **Then** the `last_seen` field on agent "A" reflects the time of the most recent registration call.
5. **Given** multiple agents are registered, **When** `deregister_agent(name="A")` is called, **Then** only agent "A" is removed; all other agents remain.
6. **Given** `deregister_agent` is called with an empty name, **Then** a structured error is returned.

---

### User Story 5 — Look Up a Single Task by ID (Priority: P5)

An agent that holds a task ID (from a prior `create_task` or `claim_task` call) wants to check the current state of that specific task without fetching and scanning the entire task list.

**Why this priority**: Low severity — `list_tasks` already provides this information indirectly. This is a convenience tool that reduces unnecessary data transfer when an agent only needs one task's status.

**Independent Test**: Can be fully tested by creating a task, capturing its `task_id`, calling `get_task(task_id=<id>)`, and verifying the returned object matches the created task's fields.

**Acceptance Scenarios**:

1. **Given** a task with ID "T1" exists, **When** `get_task(task_id="T1")` is called, **Then** the full task object is returned (id, description, status, owner_agent, metadata, result, failure_reason, created_at, updated_at).
2. **Given** no task with ID "T2" exists, **When** `get_task(task_id="T2")` is called, **Then** a "not found" response is returned (not an error/exception).
3. **Given** a task has been claimed and its status updated to `in-progress`, **When** `get_task` is called for that task, **Then** the returned object reflects the current status and owner.
4. **Given** `get_task` is called with an empty `task_id`, **Then** a structured error is returned.

---

### Edge Cases

- What happens when `set_shared_value` is called with an empty key? The tool must return a structured error.
- What happens when `get_history` is called with `role=""` (empty string)? It must return the same error as an invalid role value.
- What happens when `claim_task` is called with `capabilities` containing duplicate entries? Duplicates are ignored; the effective set is de-duplicated.
- What happens when `create_task` is called with duplicate entries in `required_capabilities`? Duplicates are de-duplicated on write; the stored value is always a clean set.
- What happens when an agent is deregistered while it owns an in-progress task? The task remains in-progress; deregistration only affects the registry, not active task ownership.
- What happens when `get_task` is called with a syntactically valid but non-existent ID? A "not found" response is returned consistently.

## Requirements *(mandatory)*

### Functional Requirements

**Bug Fixes**

- **FR-001**: The KV write tool MUST be registered under the name `set_shared_value` (correcting the existing `set_shared_valuevalue` registration).
- **FR-002**: The `get_history` tool MUST accept two new optional parameters: `thread_id` (string) and `role` (one of `"sender"` or `"receiver"`).
- **FR-003**: When `role` is provided, `get_history` MUST return only messages where the given agent matches the specified direction; when omitted, both sent and received messages are returned (preserving current behavior).
- **FR-004**: When `thread_id` is provided to `get_history`, MUST return only messages with that thread identifier; when omitted, all threads are included.
- **FR-005**: `get_history` MUST return a structured error when `role` is provided with any value other than `"sender"` or `"receiver"`.

**Capability-Scoped Task Claiming**

- **FR-006**: The `create_task` tool MUST accept a new optional `required_capabilities` parameter (list of strings, defaults to empty). Duplicate entries MUST be de-duplicated on write so the stored value is always a clean set.
- **FR-007**: The `claim_task` tool MUST accept a new optional `capabilities` parameter (list of strings representing the calling agent's capabilities, defaults to empty).
- **FR-008**: `claim_task` MUST only consider tasks whose `required_capabilities` list is a subset of (or equal to) the calling agent's `capabilities` list.
- **FR-009**: A task with an empty `required_capabilities` list MUST be claimable by any agent regardless of the agent's declared capabilities.
- **FR-010**: When `claim_task` is called with an empty or absent `capabilities` parameter, only tasks with empty `required_capabilities` MUST be eligible.

**Agent Deregistration**

- **FR-011**: The system MUST expose a `deregister_agent` tool that accepts a `name` parameter and removes the matching agent from the registry. Any caller may deregister any agent by name; no per-caller authorization is required.
- **FR-012**: `deregister_agent` MUST return a success confirmation when the agent is found and removed.
- **FR-013**: `deregister_agent` MUST return a structured "not found" error when no agent with the given name exists.
- **FR-014**: `deregister_agent` MUST return a structured error when called with an empty name.
- **FR-015**: The `register_agent` response and `list_agents` output MUST include a `last_seen` field reflecting the timestamp of the most recent `register_agent` call for that agent.

**Single Task Lookup**

- **FR-016**: The system MUST expose a `get_task` tool that accepts a `task_id` parameter and returns the matching task object.
- **FR-017**: `get_task` MUST return the complete task object with all fields (id, description, status, owner_agent, metadata, result, failure_reason, created_at, updated_at).
- **FR-018**: `get_task` MUST return a "not found" message (not a structured error) when no task with the given ID exists.
- **FR-019**: `get_task` MUST return a structured error when called with an empty `task_id`.

### Key Entities

- **Task**: Work item with id, description, status, owning agent, required capabilities list, optional metadata, result, failure reason, and timestamps.
- **Agent**: Registered participant with name, capabilities list, and a last-seen timestamp.
- **KV Entry**: Shared key-value pair accessible to all agents; key is a non-empty string, value is any JSON-compatible type.
- **Message**: Communication record with sender, receiver, optional thread identifier, content, read status, and timestamp.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: After the fix, 100% of `set_shared_value` calls with valid inputs succeed and values are retrievable via `get_shared_value`; the misspelled tool name is no longer discoverable.
- **SC-002**: Agents following the documented `get_history` interface receive correctly filtered results; no valid parameter (`role`, `thread_id`) is silently ignored.
- **SC-003**: Specialized agents claim only tasks whose `required_capabilities` are a subset of the agent's declared capabilities; zero mismatched task assignments occur under normal operation.
- **SC-004**: `list_agents` reflects only currently registered agents within one `deregister_agent` call; stale entries do not persist across calls.
- **SC-005**: `get_task` returns the correct task object for any valid existing ID; agents can check a single task without processing the full task list.
- **SC-006**: All five changes are independently deliverable and testable without the others being present.

## Clarifications

### Session 2026-04-14

- Q: For `deregister_agent`, should any caller be permitted to deregister any agent by name, or only the agent itself? → A: Any caller can deregister any agent by name (open registry management; no per-caller authorization required).
- Q: When `create_task` receives duplicate entries in `required_capabilities`, should the server normalize/de-duplicate on write or store as-is and de-duplicate at match time? → A: De-duplicate on write; stored value is always a clean set.

## Assumptions

- The existing `set_shared_value` function body and all parameter logic are correct; only the tool registration name requires correction.
- Option A (extend `get_history` with filters) is the preferred approach, as specified in the input.
- The `capabilities` parameter on `claim_task` is optional for backwards compatibility — existing agents that omit it will continue to function but will only match tasks with empty `required_capabilities`.
- Capability values are case-sensitive strings; matching is exact (not prefix or substring).
- Deregistering an agent does not affect messages already in that agent's mailbox, nor tasks it currently owns.
- The `last_seen` timestamp is updated on every `register_agent` call for an existing agent (re-registration acts as a heartbeat).
- No pagination is needed for any new or modified tools given the expected scale of deployment.
- The `get_task` "not found" response is a success-shaped message (not an exception) to allow agents to check for task existence without error-handling logic.
