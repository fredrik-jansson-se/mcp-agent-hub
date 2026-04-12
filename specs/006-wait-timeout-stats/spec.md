# Feature Specification: Wait Timeout and Mailbox Stats

**Feature Branch**: `006-wait-timeout-stats`  
**Created**: 2026-04-12  
**Status**: Draft  
**Input**: User description: "Change the wait_for_message function to accept a timeout (see send_and_wait). Add function `get_stats` shows mailbox depths and task counts. A message stuck in a mailbox usually means the recipient isn't listening, or you sent to the wrong name."

## Clarifications

### Session 2026-04-12

- Q: Should `get_stats` return structured data (parseable by callers) or formatted text? → A: Structured object with fields `mailboxes` (map of recipient→unread count), `tasks` (map of status→count), and `note` (advisory string).
- Q: What does "unread (unconsumed)" mean for `get_stats` mailbox depth counting? → A: `read = false` rows (consistent with feature 004's `read` column; messages are marked read but not deleted).
- Q: Should `get_stats` omit or include recipients with 0 unread messages? → A: Omit recipients with 0 unread from the `mailboxes` map entirely.

## User Scenarios & Testing *(mandatory)*

### User Story 1 — Wait for Message with Timeout (Priority: P1)

An agent calls `wait_for_message` expecting a reply, but wants control over how long it blocks. Without a timeout the call either returns immediately (no messages) or hangs indefinitely. With a timeout parameter the agent can specify how long to wait before giving up, matching the behaviour already available in `send_and_wait`.

**Why this priority**: Core usability fix — agents need bounded waits to avoid hanging forever when a sender is slow or silent.

**Independent Test**: Call `wait_for_message` with a short timeout and no messages present; verify it returns an empty result (or a clear "no messages" response) after the timeout elapses rather than blocking indefinitely. Also verify that when messages arrive before the timeout, they are returned immediately.

**Acceptance Scenarios**:

1. **Given** no messages in the mailbox, **When** `wait_for_message` is called with `timeout_seconds = 5`, **Then** the call returns after ≤ 5 seconds with an empty result (no error).
2. **Given** a message arrives after 2 seconds, **When** `wait_for_message` is called with `timeout_seconds = 10`, **Then** the call returns immediately when the message arrives, before the timeout elapses.
3. **Given** a call is made with `timeout_seconds = 0` or a negative value, **When** submitted, **Then** the system returns a validation error.
4. **Given** a call is made with no `timeout_seconds` provided, **When** submitted, **Then** the system uses a sensible default (e.g., 30 seconds) so existing callers that omit it are not broken.

---

### User Story 2 — View Mailbox and Task Stats (Priority: P1)

An agent (or operator) calls `get_stats` to get a snapshot of the current system state: how many unread messages are queued per recipient, and the count of tasks in each status (pending, in-progress, completed, failed). This lets an agent quickly diagnose whether a message it sent was ever picked up or is stuck waiting for a non-existent or incorrectly named recipient.

**Why this priority**: Observability is essential for multi-agent coordination — without it agents have no way to tell if work is stuck, and operators cannot debug miscommunications.

**Independent Test**: Send two messages to recipient "alice" and one to "bob"; create one pending task and one completed task; call `get_stats`; verify the result shows `mailboxes: { alice: 2, bob: 1 }` and `tasks: { pending: 1, completed: 1 }`. Verify that recipients with zero unread messages are absent from the `mailboxes` map.

**Acceptance Scenarios**:

1. **Given** no messages and no tasks, **When** `get_stats` is called, **Then** the result indicates all mailboxes are empty and all task counts are zero.
2. **Given** 3 unread messages for "alice" and 1 unread message for "bob", **When** `get_stats` is called, **Then** the result shows each recipient with their unread count.
3. **Given** tasks in various states (2 pending, 1 in-progress, 5 completed, 1 failed), **When** `get_stats` is called, **Then** the result shows the count for each task status.
4. **Given** a message has been read (consumed), **When** `get_stats` is called, **Then** the consumed message does not appear in the unread count.
5. **Given** an agent wants to diagnose a stuck message, **When** `get_stats` is called, **Then** the result includes a human-readable note explaining that a non-zero mailbox depth may indicate the recipient is not listening or the name is wrong.

---

### Edge Cases

- What happens if `timeout_seconds` is very large (e.g., 300)? System should accept it; a reasonable maximum should match `send_and_wait` behaviour (1–300 seconds).
- What if `wait_for_message` is called with both a `thread_id` filter and a timeout? Both constraints should apply independently.
- What if `get_stats` is called while tasks or messages are being concurrently modified? The snapshot should be consistent enough for diagnostic purposes; perfect transactional consistency is not required.
- What if there are no registered agents and no tasks? `get_stats` should return a valid empty result rather than an error.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: `wait_for_message` MUST accept an optional `timeout_seconds` parameter (integer, 1–300).
- **FR-002**: When `timeout_seconds` is omitted, `wait_for_message` MUST use a default value of 30 seconds.
- **FR-003**: When no messages arrive within the timeout, `wait_for_message` MUST return an empty list (not an error), consistent with how it behaves when called with messages absent today.
- **FR-004**: When `timeout_seconds` is provided as 0 or outside the valid range, `wait_for_message` MUST return a validation error.
- **FR-005**: The system MUST provide a `get_stats` tool that returns a structured object containing: `mailboxes` (map of recipient name → unread count), `tasks` (map of task status → count), and `note` (advisory string).
- **FR-006**: `get_stats` MUST return task counts grouped by status (pending, in-progress, completed, failed) in the `tasks` field.
- **FR-007**: `get_stats` MUST include a `note` string field with a human-readable advisory that a non-zero mailbox depth may indicate the recipient is not listening or the sender used the wrong name.
- **FR-008**: Only messages with `read = false` MUST be counted in `get_stats` mailbox depths (consistent with feature 004's read-marking behaviour; messages are marked read, not deleted).

### Key Entities

- **Mailbox depth**: The number of messages with `read = false` currently queued for a given recipient name.
- **Task count**: The number of tasks in each lifecycle status (pending, in-progress, completed, failed).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An agent calling `wait_for_message` with a timeout never blocks for longer than `timeout_seconds + 1` second.
- **SC-002**: `get_stats` returns a complete snapshot (all recipients with unread messages + all task-status counts) in a single call with no additional round-trips required.
- **SC-003**: Existing callers of `wait_for_message` that omit the new `timeout_seconds` parameter continue to work without modification.
- **SC-004**: An agent can identify a stuck message and its likely cause (wrong recipient name or inactive listener) using only the output of `get_stats`.

## Assumptions

- `timeout_seconds` valid range (1–300) matches the convention already established by `send_and_wait`.
- A default timeout of 30 seconds is appropriate; agents that need longer waits must pass the parameter explicitly.
- `get_stats` is a read-only diagnostic tool — it does not modify any state.
- Recipients with zero unread messages MUST be omitted from the `mailboxes` map in `get_stats` output.
- `get_stats` does not require authentication or per-agent scoping; it returns system-wide stats visible to any caller.
