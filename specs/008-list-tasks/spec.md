# Feature Specification: List Tasks by Status

**Feature Branch**: `008-list-tasks`  
**Created**: 2026-04-13  
**Status**: Draft  
**Input**: User description: "Add a list_tasks function (takes argument status, e.g. status=='pending')."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Filter Tasks by Status (Priority: P1)

An agent wants to see all tasks currently in a specific lifecycle state — for example, all pending tasks available to claim, or all in-progress tasks to audit active work.

**Why this priority**: The primary use case is work discovery: agents scan for pending tasks before asking other agents what to do. Without this, agents cannot efficiently coordinate work distribution.

**Independent Test**: Can be fully tested by calling `list_tasks` with `status="pending"` and verifying only tasks in the pending state are returned, without requiring any other new functionality.

**Acceptance Scenarios**:

1. **Given** tasks exist with mixed statuses (pending, in-progress, completed, failed), **When** an agent calls `list_tasks(status="pending")`, **Then** only tasks with status `pending` are returned, each with their full details (id, description, status, owner, result, timestamps).
2. **Given** no tasks match the requested status, **When** an agent calls `list_tasks(status="completed")`, **Then** the tool returns an empty list (not an error).
3. **Given** tasks exist with a given status, **When** an agent calls `list_tasks(status="in-progress")`, **Then** all matching tasks are returned including the owning agent name for each.
4. **Given** an invalid status value is supplied, **When** an agent calls `list_tasks(status="unknown")`, **Then** an appropriate error message is returned explaining valid status values.

---

### User Story 2 - Audit All Tasks Across All Statuses (Priority: P2)

An agent or orchestrator wants a complete snapshot of all tasks in the system regardless of status, to understand overall work progress.

**Why this priority**: Useful for monitoring and reporting, but less critical than targeted filtering. The get_stats tool partially covers this need already.

**Independent Test**: Can be tested independently by calling `list_tasks` with no status filter and verifying all tasks across all statuses are returned.

**Acceptance Scenarios**:

1. **Given** tasks exist in multiple states, **When** an agent calls `list_tasks` without a status argument (or with status omitted/null), **Then** all tasks are returned regardless of status.
2. **Given** the task list is empty, **When** an agent calls `list_tasks` with no filter, **Then** an empty list is returned.

---

### Edge Cases

- What happens when the `status` argument is an empty string? → Return an error (same as any unrecognized status value, per FR-006).
- How does the system handle a very large number of tasks? → Return all matching tasks; no pagination required for v1 (assume manageable task counts in a hub context).
- What if the `status` argument casing differs (e.g., `"Pending"` vs `"pending"`)? → Require exact lowercase match to align with how statuses are stored.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST expose a `list_tasks` MCP tool that accepts an optional `status` parameter.
- **FR-002**: When `status` is provided, the tool MUST return only tasks whose status exactly matches the supplied value.
- **FR-003**: When `status` is omitted or null, the tool MUST return all tasks regardless of status.
- **FR-004**: Each returned task MUST include: id, description, status, owner agent (if any), result (if any), failure reason (if any), created timestamp, and updated timestamp.
- **FR-005**: The tool MUST return an empty list when no tasks match the filter — not an error.
- **FR-006**: The tool MUST return a clear error when an unrecognized status value is supplied.
- **FR-007**: Valid status values are: `pending`, `in-progress`, `completed`, `failed`.
- **FR-008**: The `list_tasks` tool MUST be accessible via the MCP protocol alongside existing task tools (`create_task`, `claim_task`, `complete_task`, `fail_task`, `requeue_task`).
- **FR-009**: Results MUST be ordered by `created_at` descending (newest first).

### Key Entities

- **Task**: Represents a unit of work; has id, description, status, owner_agent, result, failure_reason, metadata, created_at, updated_at. Already persisted in the `tasks` table.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Agents can retrieve a filtered list of tasks by status in a single tool call, without needing to retrieve all tasks and filter client-side.
- **SC-002**: An empty task list for a given status is returned in under 500ms under normal operating conditions.
- **SC-003**: The tool correctly filters tasks such that 100% of returned tasks match the requested status, with no tasks of other statuses included.
- **SC-004**: All four task statuses are addressable via the filter, including the common case of listing `pending` tasks for work discovery.

## Clarifications

### Session 2026-04-13

- Q: SC-004 references "all five task statuses" but FR-007 lists only four. Is there a fifth status? → A: No fifth status — SC-004 had a typo; corrected to "four".
- Q: When `status` is an empty string `""`, what should `list_tasks` do? → A: Return an error (invalid status value, same as any unrecognized string).
- Q: Should returned tasks have a guaranteed ordering? → A: `created_at` descending (newest first).

## Assumptions

- The `tasks` table already exists with the required columns (id, description, status, owner_agent, result, failure_reason, metadata, created_at, updated_at) — no new migrations are needed.
- Task volume in a hub deployment is small enough that returning all matching tasks without pagination is acceptable for v1.
- Status values are stored as lowercase strings (`pending`, `in-progress`, `completed`, `failed`) — the filter performs exact match, not case-insensitive comparison.
- Metadata field is stored as JSON but does not need to be returned by `list_tasks` to keep response size manageable; it may be omitted from the response.
- The feature requires no authentication changes — any connected agent may call `list_tasks`.
