# Feature Specification: Agent History, Key-Value Store, and Task Management

**Feature Branch**: `003-agent-history-kv-tasks`  
**Created**: 2026-04-12  
**Status**: Draft  
**Input**: User description: "Add a function, get_history, that the agents can call to get their entire history. Add a function to get/set values in a key/value store. Create function to create task, take a task, complete a task or report failure to complete task."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Agent Retrieves Full Conversation History (Priority: P1)

An agent wants to recall everything that has happened in its session so far — messages sent, received, and any prior context — so it can make informed decisions without losing track of previous interactions.

**Why this priority**: History access is foundational. Without it, agents operate with no memory of prior exchanges, making coordination impossible. All other features depend on agents being able to understand context.

**Independent Test**: Can be fully tested by having an agent exchange several messages through the mailbox, then calling `get_history` and verifying that all prior messages appear in the returned result.

**Acceptance Scenarios**:

1. **Given** an agent has sent and received several messages in the system, **When** the agent calls `get_history`, **Then** it receives a complete ordered list of all its past interactions (messages sent, received, timestamps, and metadata).
2. **Given** an agent has no prior interactions, **When** it calls `get_history`, **Then** it receives an empty result rather than an error.
3. **Given** multiple agents exist, **When** agent A calls `get_history`, **Then** it only receives its own history, not other agents' interactions.

---

### User Story 2 - Agent Stores and Retrieves Persistent Values (Priority: P2)

An agent wants to persist information in a shared global store — such as intermediate results, configuration, or coordination state — and later retrieve that data by key. All agents read from and write to the same namespace.

**Why this priority**: The key-value store enables agents to persist and share state without relying on external systems. This supports multi-step workflows and agent coordination.

**Independent Test**: Can be fully tested by having an agent set a key with a value, then retrieve it and confirm the value matches, including after the key is updated.

**Acceptance Scenarios**:

1. **Given** no value exists for a key, **When** an agent sets a key-value pair, **Then** the value is stored and a success confirmation is returned.
2. **Given** a key-value pair has been stored, **When** an agent gets the value by key, **Then** it receives the exact value that was stored.
3. **Given** a key already has a value, **When** an agent sets the same key with a new value, **Then** the old value is replaced and the new value is returned on subsequent get calls.
4. **Given** an agent requests a key that does not exist, **When** it calls get, **Then** it receives a clear "not found" response rather than an error.

---

### User Story 3 - Agent Creates and Assigns Tasks (Priority: P2)

An agent wants to create a task representing work to be done and assign it to itself or make it available for another agent to pick up, enabling coordination and delegation of work.

**Why this priority**: Task creation and assignment enable multi-agent collaboration. An orchestrator agent can define work items and worker agents can claim and execute them.

**Independent Test**: Can be fully tested by one agent creating a task with a description, then another agent calling "take a task" and confirming the task is assigned to it.

**Acceptance Scenarios**:

1. **Given** an agent wants to delegate work, **When** it calls create task with a description and optional metadata, **Then** the task is created with a unique identifier, a "pending" status, and a timestamp.
2. **Given** a task exists in pending state, **When** an agent calls take task, **Then** the task is assigned to that agent and its status changes to "in progress," and the task is returned to the agent.
3. **Given** no pending tasks exist, **When** an agent calls take task, **Then** it receives a clear "no tasks available" response.
4. **Given** a task is already assigned to another agent, **When** a different agent tries to take it, **Then** the request is rejected or the task is skipped.

---

### User Story 4 - Agent Completes, Reports Failure, or Re-queues a Task (Priority: P3)

An agent working on a task wants to mark it as completed with optional output, report that it failed with a reason, or re-queue a failed task back to pending so it can be retried, so the system reflects the true state of work.

**Why this priority**: Closing the loop on tasks enables orchestrators to track completion and act on results or failures, making the task system useful for real workflows.

**Independent Test**: Can be fully tested by an agent taking a task, then calling complete task (or fail task) and confirming the task status has changed accordingly. Re-queue can be tested by failing a task then calling requeue and confirming it returns to "pending."

**Acceptance Scenarios**:

1. **Given** an agent has a task in "in progress" state, **When** it calls complete task with optional result data, **Then** the task status changes to "completed" and the result is stored.
2. **Given** an agent has a task in "in progress" state, **When** it calls fail task with a reason, **Then** the task status changes to "failed" and the failure reason is recorded.
3. **Given** an agent tries to complete or fail a task it does not own, **Then** the operation is rejected.
4. **Given** an agent tries to complete a task that is already completed or failed, **Then** the operation is rejected with a clear message.
5. **Given** a task is in "failed" state, **When** any agent calls requeue task, **Then** the task status returns to "pending," the failure reason is cleared, and the task becomes available for any agent to take.

---

### Edge Cases

- What happens when an agent requests history and the system has very large amounts of data — is the result paginated or truncated?
- What happens if a key contains special characters or exceeds a maximum length?
- What happens if a value stored in the key-value store is very large?
- How does the system behave if two agents simultaneously try to take the same task?
- What happens if an agent reports failure on a task it was never assigned?
- Only "failed" tasks can be re-queued; attempting to requeue a "completed" or "in-progress" task MUST be rejected.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST expose a `get_history` function that returns all historical interactions for the calling agent in chronological order.
- **FR-002**: The `get_history` response MUST include each interaction's type (sent/received), content, and timestamp.
- **FR-003**: The system MUST expose a `set_value` function that stores a JSON value under a given key in a global namespace shared by all agents.
- **FR-004**: The system MUST expose a `get_value` function that retrieves a JSON value by key from the global namespace, returning a clear "not found" signal when no value exists.
- **FR-005**: Setting a key that already has a value MUST overwrite the previous value.
- **FR-006**: The system MUST expose a `create_task` function that accepts a description and optional metadata and returns a unique task identifier.
- **FR-007**: Newly created tasks MUST have a "pending" status and a creation timestamp.
- **FR-008**: The system MUST expose a `take_task` function that atomically assigns an available pending task to the calling agent and changes its status to "in progress."
- **FR-009**: The system MUST expose a `complete_task` function that marks an assigned task as "completed" and optionally stores a result payload.
- **FR-010**: The system MUST expose a `fail_task` function that marks an assigned task as "failed" and records a failure reason.
- **FR-011**: Only the agent that owns a task MUST be permitted to complete or fail it.
- **FR-012**: The system MUST reject attempts to complete or fail tasks that are not in "in progress" state.
- **FR-013**: The `take_task` function MUST be atomic — concurrent calls from multiple agents MUST result in only one agent successfully taking any given task.
- **FR-014**: The system MUST expose a `requeue_task` function that transitions a task from "failed" back to "pending," clearing the failure reason, so it becomes available for any agent to take again.

### Key Entities

- **History Entry**: Represents a single interaction event for an agent — includes type (sent/received), content, sender/recipient, and timestamp.
- **Key-Value Entry**: A named piece of persistent data in a global namespace shared by all agents — consists of a key (string identifier), a value (JSON), and a last-updated timestamp. Any agent may read or overwrite any key.
- **Task**: A unit of work with an identifier, description, status (pending/in-progress/completed/failed), owning agent, optional result or failure reason, and timestamps for creation and status changes. Failed tasks may be re-queued to pending via `requeue_task`; completed tasks are terminal.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Agents can retrieve their complete interaction history in a single call with no missing entries.
- **SC-002**: Values stored via `set_value` are retrievable via `get_value` immediately after storage, with no data loss.
- **SC-003**: Task state transitions (pending → in-progress → completed/failed) are consistent and never allow two agents to simultaneously own the same task.
- **SC-004**: All four task lifecycle operations (create, take, complete, fail) complete successfully in the common case.
- **SC-005**: Errors and edge cases (missing key, no available tasks, unauthorized operations) return clear, actionable responses rather than generic failures.

## Assumptions

- Agents are identified by the same agent identifier already used in the mailbox system; no new identity mechanism is introduced.
- The key-value store is global — all agents share a single namespace. Any agent can read or write any key.
- Tasks are globally visible and can be created by any agent and taken by any agent. Direct assignment to a specific agent is not supported; all pending tasks are equally available to all agents.
- History includes mailbox messages (sent/received threads); any additional event types are out of scope for this feature.
- Value sizes in the key-value store are expected to be reasonable (under a few kilobytes); very large payloads are not a primary use case.
- All new functions are exposed as MCP tool calls, consistent with the existing mailbox tool conventions.
- Pagination for `get_history` is out of scope for this initial version; all history is returned in a single response.

## Clarifications

### Session 2026-04-12

- Q: When a task transitions to "failed" state, is it terminal or can it be re-queued? → A: Failed tasks can be re-queued back to "pending" via an explicit `requeue_task` call; completed tasks are terminal.
- Q: When creating a task, can the creator target it at a specific agent (direct assignment)? → A: No direct assignment — all tasks are globally available; any agent can take any pending task.
- Q: Is the KV store scoped per agent or globally shared? → A: Globally shared — all agents read and write to the same namespace; no per-agent scoping.
- Q: Should `get_history` include task lifecycle events and KV writes in addition to mailbox messages? → A: Mailbox messages only — task and KV events are out of scope for history.
- Q: What type should KV values be stored as — plain strings or JSON? → A: JSON — values are stored and returned as JSON, allowing structured data natively.
