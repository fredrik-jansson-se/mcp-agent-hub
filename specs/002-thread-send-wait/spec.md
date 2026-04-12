# Feature Specification: Thread ID, Send-and-Wait & Agent Registry

**Feature Branch**: `002-thread-send-wait`
**Created**: 2026-04-12
**Status**: Draft
**Input**: Add an optional thread-id to the MCP send_message function. Add a
send_and_wait function (timeout and thread-id) that combines send_message and
wait_for_message. Add a broadcast function to broadcast a message to all agents.
Add register_agent function (agent name and agent capabilities). Add list_agents
function that returns agents and their capabilities.

## Clarifications

### Session 2026-04-12

- Q: After `send_and_wait` returns a matching reply, what happens to that message in the sender's mailbox? → A: Consumed (removed from mailbox)
- Q: Should there be a maximum permitted value for `timeout_seconds` in `send_and_wait`? → A: Yes, cap at 300 seconds
- Q: If two concurrent `send_and_wait` calls poll the same receiver+thread_id and one reply arrives, does each caller get it or only one? → A: Only one (first to poll wins; message is consumed)
- Q: Must the `sender` value in `send_and_wait` and `broadcast` be a registered agent? → A: No — any arbitrary string is accepted
- Q: Does `receive_messages` consume (delete) messages when returned, or leave them in place? → A: Consume on read

---

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Thread-Grouped Messages (Priority: P1)

An agent wants to associate related messages together under a shared
conversation thread. When sending a message, the agent may optionally supply a
`thread_id` string. Recipients can then retrieve all messages belonging to a
specific thread, and each returned message includes its `thread_id` so agents
can correlate replies to originating messages.

**Why this priority**: Thread grouping is the foundational change on which
`send_and_wait` depends — `send_and_wait` uses `thread_id` to match replies.
Must land first.

**Independent Test**: Can be verified by sending two messages — one with a
`thread_id` and one without — then retrieving messages and confirming the
`thread_id` field is present (or absent) on each returned message.

**Acceptance Scenarios**:

1. **Given** no prior messages, **When** `send_message` is called with a
   `thread_id` of `"req-42"`, **Then** the message is stored and the
   `thread_id` value is returned when the recipient calls `receive_messages`.
2. **Given** no prior messages, **When** `send_message` is called without a
   `thread_id`, **Then** the message is stored and the `thread_id` field in
   the returned message is absent or null.
3. **Given** three messages with mixed `thread_id` values, **When**
   `receive_messages` is called with a `thread_id` filter, **Then** only
   messages matching that `thread_id` are returned.
4. **Given** a `thread_id` of `""` (empty string), **When** `send_message` is
   called, **Then** a tool error is returned (empty thread IDs are rejected).

---

### User Story 2 - Blocking Send-and-Wait (Priority: P2)

An agent wants to send a message and synchronously wait for a reply before
continuing its work. `send_and_wait` sends a message to a receiver and then
blocks until a reply arrives in the sender's own mailbox that shares the same
`thread_id`, or until a timeout elapses.

**Why this priority**: Builds directly on P1's thread_id support. Enables
request-reply workflows without polling.

**Independent Test**: Two agents can verify the behavior end-to-end: agent A
calls `send_and_wait`, agent B sends a reply into A's mailbox with the same
`thread_id` before the timeout, and A receives the reply as the return value.
Timeout behavior can be tested by calling `send_and_wait` with no reply agent
active.

**Acceptance Scenarios**:

1. **Given** agent A calls `send_and_wait(sender="A", receiver="B",
   content="ping", thread_id="t1", timeout_seconds=30)`, **And** agent B
   calls `send_message(sender="B", receiver="A", content="pong",
   thread_id="t1")` within 30 seconds, **Then** `send_and_wait` returns the
   reply message to agent A.
2. **Given** agent A calls `send_and_wait` with `timeout_seconds=5` and no
   reply is sent, **Then** after 5 seconds `send_and_wait` returns a tool
   error indicating a timeout.
3. **Given** agent A calls `send_and_wait` and two messages arrive in A's
   mailbox — one with `thread_id="t1"` and one with `thread_id="t99"` —
   **Then** only the message with `thread_id="t1"` is returned.
4. **Given** `timeout_seconds` is zero or negative, **When** `send_and_wait`
   is called, **Then** a tool error is returned immediately.
5. **Given** `thread_id` is omitted from `send_and_wait`, **Then** a tool
   error is returned (thread_id is required for send_and_wait).

---

---

### User Story 3 - Agent Registration (Priority: P3)

An agent wants to announce itself to the system by registering its name and a
list of capabilities it can perform (e.g., "code-review", "summarize",
"search"). Once registered, the agent is discoverable by other agents via
`list_agents`. Re-registering with the same name updates the agent's
capabilities.

**Why this priority**: Registration is the prerequisite for agent discovery
(P4) and broadcast (P5). The agent registry MUST exist before those features
can be used.

**Independent Test**: Call `register_agent` with a name and capabilities list,
then call `list_agents` and confirm the agent appears with the correct
capabilities.

**Acceptance Scenarios**:

1. **Given** no agents are registered, **When** `register_agent(name="Alice",
   capabilities=["summarize","search"])` is called, **Then** the call succeeds
   and `list_agents` subsequently includes Alice with those capabilities.
2. **Given** Alice is already registered with `["summarize"]`, **When**
   `register_agent(name="Alice", capabilities=["search"])` is called, **Then**
   Alice's capabilities are updated to `["search"]` (upsert — no duplicate
   entry).
3. **Given** `name` is an empty string, **When** `register_agent` is called,
   **Then** a tool error is returned.
4. **Given** `capabilities` is an empty list, **When** `register_agent` is
   called, **Then** the registration succeeds with an empty capabilities list
   (zero capabilities is valid).

---

### User Story 4 - Agent Discovery (Priority: P4)

An agent wants to find out which other agents are available and what they can
do, so it can decide which agent to contact for a task. `list_agents` returns
the current registry: each entry contains the agent name and its capabilities.

**Why this priority**: Depends on P3 (registration must exist). Enables
intelligent routing before broadcast is added.

**Independent Test**: Register two agents with different capabilities, then
call `list_agents` and confirm both appear with correct capabilities. Call
`list_agents` with no registered agents and confirm an empty list is returned
(not an error).

**Acceptance Scenarios**:

1. **Given** agents Alice and Bob are registered, **When** `list_agents` is
   called, **Then** both agents appear in the returned list with their
   respective capabilities.
2. **Given** no agents are registered, **When** `list_agents` is called,
   **Then** an empty list is returned (success, not an error).
3. **Given** Alice re-registered with updated capabilities, **When**
   `list_agents` is called, **Then** only one entry for Alice appears, showing
   the latest capabilities.

---

### User Story 5 - Broadcast Messaging (Priority: P5)

An agent wants to send the same message to every registered agent in a single
call. `broadcast(sender, content)` delivers the message into each registered
agent's mailbox, skipping the sender if the sender is also a registered agent.
It returns a confirmation indicating how many agents received the message.

**Why this priority**: Requires both the messaging system (P1) and the agent
registry (P3/P4). Lower priority because point-to-point messaging already
covers most use cases.

**Independent Test**: Register three agents, call `broadcast` from one of
them, then call `receive_messages` for each of the other two agents and confirm
the message arrived. Confirm the broadcasting agent's own mailbox did NOT
receive the message.

**Acceptance Scenarios**:

1. **Given** agents Alice, Bob, and Carol are registered, **When** Alice calls
   `broadcast(sender="Alice", content="hello all")`, **Then** Bob and Carol
   each receive the message in their mailbox, and Alice does not.
2. **Given** no agents are registered, **When** `broadcast` is called, **Then**
   the call succeeds and returns a confirmation of 0 recipients (not an error).
3. **Given** only the sender is registered, **When** `broadcast` is called,
   **Then** no messages are delivered and the confirmation reports 0 recipients.
4. **Given** `sender` is an empty string, **When** `broadcast` is called,
   **Then** a tool error is returned.
5. **Given** `content` is an empty string, **When** `broadcast` is called,
   **Then** a tool error is returned.

---

### Edge Cases

- What happens if `send_and_wait` receives multiple reply messages with the
  matching `thread_id` before it returns? → Return only the first (oldest)
  match and consume (delete) it from the mailbox; remaining messages with that
  `thread_id` stay in the mailbox.
- If two concurrent `send_and_wait` calls poll the same receiver mailbox for
  the same `thread_id`, only the first to claim the message receives it (atomic
  consume); the other caller continues waiting or times out.
- What if the network/server restarts mid-wait? → The wait is per-session;
  restart causes a timeout error.
- `thread_id` on `send_message` is optional; `thread_id` on `send_and_wait`
  is required (no sensible default exists).
- If an agent deregisters (future feature) between `broadcast` being called
  and the message being stored, that agent may or may not receive the message
  depending on timing — this is acceptable behaviour.
- `broadcast` does not support `thread_id` in this version; all broadcast
  messages have a null `thread_id`.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: `send_message` MUST accept an optional `thread_id` string
  argument. When provided, the message is stored with that `thread_id`; when
  omitted, the message is stored with a null/absent `thread_id`.
- **FR-002**: `receive_messages` MUST include a `thread_id` field in every
  returned message object (null when no thread was set).
- **FR-002a**: `receive_messages` MUST delete (consume) all returned messages
  from the mailbox. Messages returned in one call MUST NOT appear in subsequent
  calls.
- **FR-003**: `receive_messages` MUST accept an optional `thread_id` filter
  argument. When provided, only messages matching that `thread_id` are
  returned. When omitted, all messages for the receiver are returned
  (existing behavior preserved).
- **FR-004**: A non-empty `thread_id` supplied to `send_message` MUST NOT be
  an empty string; an empty string MUST return a tool error.
- **FR-005**: A new `send_and_wait` tool MUST be exposed. Its arguments are:
  `sender` (string), `receiver` (string), `content` (string),
  `thread_id` (string, required), `timeout_seconds` (positive integer,
  required).
- **FR-006**: `send_and_wait` MUST send the message (equivalent to
  `send_message` with the given `thread_id`), then wait for a reply message
  to arrive in the sender's mailbox whose `thread_id` matches the supplied
  `thread_id`.
- **FR-007**: `send_and_wait` MUST return the first matching reply message
  when one arrives within `timeout_seconds`, and MUST remove (consume) that
  message from the sender's mailbox so it does not appear in subsequent
  `receive_messages` calls.
- **FR-008**: `send_and_wait` MUST return a tool error with a human-readable
  timeout message when no matching reply arrives within `timeout_seconds`.
- **FR-009**: `send_and_wait` MUST return a tool error immediately if
  `timeout_seconds` is zero, negative, or greater than 300.
- **FR-009a**: The maximum permitted `timeout_seconds` value is 300; values
  above this MUST return a tool error.
- **FR-010**: `send_and_wait` MUST return a tool error immediately if
  `thread_id` is an empty string.

- **FR-011**: A new `register_agent` tool MUST be exposed. Its arguments are:
  `name` (string, required), `capabilities` (list of strings, required).
- **FR-012**: `register_agent` MUST store the agent name and capabilities. If
  an agent with the same name already exists, its capabilities MUST be replaced
  (upsert behaviour — no duplicate entries).
- **FR-013**: `register_agent` MUST return a tool error if `name` is an empty
  string.
- **FR-014**: `register_agent` MUST accept an empty `capabilities` list as
  valid input.
- **FR-015**: A new `list_agents` tool MUST be exposed. It takes no arguments
  and returns all registered agents, each with their `name` and `capabilities`
  list.
- **FR-016**: `list_agents` MUST return an empty list when no agents are
  registered (success, not an error).
- **FR-017**: A new `broadcast` tool MUST be exposed. Its arguments are:
  `sender` (string, required), `content` (string, required).
- **FR-018**: `broadcast` MUST deliver the message to every registered agent's
  mailbox EXCEPT the sender (sender is excluded even if registered).
- **FR-019**: `broadcast` MUST return a human-readable confirmation stating the
  number of agents the message was sent to (e.g. `"Message broadcast to 3
  agents"`).
- **FR-020**: `broadcast` MUST return a tool error if `sender` is an empty
  string.
- **FR-021**: `broadcast` MUST return a tool error if `content` is an empty
  string.
- **FR-022**: `broadcast` called when no agents are registered (or only the
  sender is registered) MUST succeed and report 0 recipients.

### Key Entities *(include if feature involves data)*

- **Message**: Existing entity; gains a nullable `thread_id` string field.
  Key attributes: `id` (UUID v4), `sender`, `receiver`, `content`, `sent_at`,
  `thread_id` (nullable).
- **Agent**: New entity representing a registered agent. Key attributes:
  `name` (string, unique identifier), `capabilities` (list of strings),
  `registered_at` (timestamp of last registration/update).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An agent can send a message with a `thread_id` and retrieve it
  filtered by that `thread_id` in a single round-trip.
- **SC-002**: `send_and_wait` completes within 500 ms of the matching reply
  being sent (excluding the wait period itself).
- **SC-003**: When the timeout elapses with no reply, `send_and_wait` returns
  an error within 1 second of the configured timeout value.
- **SC-004**: All existing `send_message` and `receive_messages` behavior
  (without `thread_id`) continues to work unchanged — zero regressions.
- **SC-005**: `thread_id` values up to 255 characters are accepted without
  truncation or error.
- **SC-006**: An agent can register and immediately appear in `list_agents`
  within a single interaction — no delay or eventual-consistency lag.
- **SC-007**: A broadcast to 10 registered agents completes and all messages
  are stored within 1 second.
- **SC-008**: Re-registering an agent does not create duplicate entries —
  `list_agents` always returns exactly one entry per agent name.
- **SC-009**: All existing thread-ID and send_and_wait behaviour continues to
  work unchanged after agent-registry and broadcast are added — zero
  regressions.

## Assumptions

- `thread_id` is an opaque string; the server does not interpret its content
  or enforce uniqueness across senders.
- `send_and_wait` polls the database at a short interval (e.g., every 250 ms)
  rather than using a push mechanism — exact polling interval is an
  implementation detail.
- `timeout_seconds` is a positive integer in the range 1–300 (whole seconds);
  sub-second precision is not required.
- Existing messages already stored without a `thread_id` are unaffected;
  their `thread_id` field is null.
- The `receive_messages` thread_id filter is an exact string match (no
  wildcards or prefix matching).
- Only the first matching reply is returned by `send_and_wait`; the caller
  must call `receive_messages` separately to retrieve additional replies.
- Agent `name` is case-sensitive; `"Alice"` and `"alice"` are distinct agents.
- The `sender` field in `send_and_wait` and `broadcast` is an arbitrary string;
  no validation against the agent registry is performed. Agents do not need to
  be registered to send messages.
- `receive_messages` consumes (deletes) all returned messages from the mailbox;
  each message is delivered at most once.
- Agent `capabilities` are opaque strings; the server does not validate or
  interpret their content.
- Agent registrations persist across server restarts (stored in the database).
- There is no `deregister_agent` function in this version; agents remain
  registered until the database is cleared.
- `broadcast` messages are stored individually per recipient (same storage
  model as `send_message`); there is no shared broadcast record.
- `broadcast` does not support `thread_id` in this version.
