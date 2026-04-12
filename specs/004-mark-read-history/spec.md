# Feature Specification: Mark Messages as Read with Full History Access

**Feature Branch**: `004-mark-read-history`  
**Created**: 2026-04-12  
**Status**: Draft  
**Input**: User description: "Don't delete read messages but mark them as read. The get_history function should be able to return all messages for a given agent."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Read Messages Preserved with Read Status (Priority: P1)

An agent reads a message from the mailbox. Currently the message is deleted upon reading. Instead, the message should be retained and marked as read so the read status is visible and the message data is not lost.

**Why this priority**: Preserving messages is foundational — all other history features depend on messages not being destroyed after reading. Loss of data cannot be recovered after the fact.

**Independent Test**: Can be fully tested by sending a message, reading it, and confirming it still exists in the store with a "read" status, without requiring the history API to work.

**Acceptance Scenarios**:

1. **Given** a mailbox with an unread message, **When** an agent reads that message, **Then** the message remains in the store and is marked as read (not deleted)
2. **Given** a message that has been read, **When** the mailbox is queried for that message, **Then** the message is returned with its read status visible
3. **Given** an unread message, **When** it has not been read, **Then** its status is "unread"

---

### User Story 2 - Retrieve Full Message History for an Agent (Priority: P2)

An agent can retrieve its complete message history — both read and unread messages — by calling `get_history` with an agent identifier. This allows agents to review past communications and reconstruct context.

**Why this priority**: History retrieval is the primary consumer of the preserved messages feature. It delivers the user-visible value of the P1 change.

**Independent Test**: Can be tested by populating messages for a specific agent (some read, some not), calling `get_history` for that agent, and verifying all messages are returned with correct read statuses.

**Acceptance Scenarios**:

1. **Given** an agent has sent and received multiple messages (some read, some unread), **When** `get_history` is called for that agent, **Then** all messages are returned in chronological order
2. **Given** two agents with separate message histories, **When** `get_history` is called for agent A, **Then** only agent A's messages are returned (not agent B's)
3. **Given** an agent with no messages, **When** `get_history` is called, **Then** an empty list is returned without error

---

### Edge Cases

- What happens when an agent reads the same message twice? The message should remain marked as read without duplicating or erroring.
- What happens when `get_history` is called with an unknown or non-existent agent ID? An empty list is returned.
- What if a message was sent but never delivered/read — does it still appear in history? Yes, with "unread" status.
- What is the upper bound on history returned? No artificial limit assumed; all messages are returned unless pagination is introduced later.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST retain messages after they have been read, rather than deleting them
- **FR-002**: System MUST track a read/unread status for every message
- **FR-003**: System MUST mark a message as "read" when it is consumed by the recipient agent
- **FR-004**: System MUST provide a `get_history` function that accepts an agent identifier and returns all messages associated with that agent
- **FR-005**: `get_history` MUST return messages in chronological order (oldest first)
- **FR-006**: `get_history` MUST include the read status of each returned message
- **FR-007**: `get_history` MUST scope results to the specified agent only — no messages from other agents may be included
- **FR-008**: `get_history` MUST return an empty list when no messages exist for the given agent, without returning an error

### Key Entities

- **Message**: A mailbox message with at minimum: unique ID, sender, recipient agent, content, timestamp, and read status (read/unread)
- **Agent**: An identified participant in the mailbox system; identified by a unique agent ID

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: After reading a message, 100% of messages remain accessible in the store with accurate read status
- **SC-002**: `get_history` for a given agent returns all messages sent to or from that agent, with zero messages omitted
- **SC-003**: `get_history` results are scoped correctly — no cross-agent message leakage occurs across all tested scenarios
- **SC-004**: Calling `get_history` for an agent with no messages returns an empty response in under 1 second
- **SC-005**: All existing mailbox operations (send, receive) continue to work correctly after this change

## Assumptions

- Messages are associated with a specific agent ID; the history query uses the same agent ID already used in the mailbox system
- "Read" status is binary: a message is either read or unread; partial-read states are out of scope
- No pagination is required for v1; all messages for an agent are returned in a single response
- Soft-deletion (marking as read) replaces hard-deletion; no separate archival or expiry mechanism is introduced in this feature
- The `get_history` function is exposed as an MCP tool available to agents in the same way existing mailbox tools are
