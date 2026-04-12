# Feature Specification: Ask Human

**Feature Branch**: `005-ask-human`
**Created**: 2026-04-12
**Status**: Draft
**Input**: User description: "Add a function: ask_human - where the agents can ask the human questions. Add a web page where the human can answer any questions coming up."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Agent Submits a Question (Priority: P1)

An AI agent, while performing a task, encounters a situation where it needs human input or clarification. The agent calls the `ask_human` tool with a question text. The system records the question and returns a response once the human has answered.

**Why this priority**: This is the core capability — without it, the feature does not exist. All other stories depend on agents being able to submit questions.

**Independent Test**: Can be fully tested by calling the ask_human tool with a question and verifying it is recorded in the system and delivers the agent's question to the human-facing interface.

**Acceptance Scenarios**:

1. **Given** an agent is connected to the system, **When** the agent calls ask_human with a non-empty question, **Then** the question is stored and visible on the human-facing web page
2. **Given** an agent submits a question, **When** the human has not yet answered, **Then** the agent blocks and waits synchronously until the human provides an answer or the question times out
3. **Given** an agent submits an empty question, **When** ask_human is called, **Then** the system rejects the request with a clear error message

---

### User Story 2 - Human Views and Answers Questions (Priority: P1)

A human opens the web page and sees a list of pending questions from agents. The human can read each question, type an answer, and submit it. The answer is delivered back to the waiting agent.

**Why this priority**: Equally critical to P1 — the feature is only useful if the human can actually provide answers. Without this, no questions can ever be resolved.

**Independent Test**: Can be fully tested by loading the web page, seeing a pre-seeded question, entering an answer, and verifying the answer is recorded in the system.

**Acceptance Scenarios**:

1. **Given** one or more questions have been submitted by agents, **When** the human opens the web page, **Then** all unanswered questions are displayed with their question text and submission time
2. **Given** the human is viewing a question, **When** the human enters an answer and submits it, **Then** the answer is recorded and the question is marked as answered
3. **Given** the human submits an empty answer, **When** the form is submitted, **Then** the system prevents submission and shows a validation message
4. **Given** a question has been answered, **When** the human views the web page, **Then** answered questions are distinguishable from pending questions (e.g., shown separately or with a visual indicator)

---

### User Story 3 - Agent Receives the Answer (Priority: P2)

After a human provides an answer, the waiting agent receives the answer text and can continue its task.

**Why this priority**: Completes the full interaction loop. Lower priority than P1/P2 only because it depends on them both being in place first.

**Independent Test**: Can be tested by simulating a question submission, providing an answer via the web page, and verifying the agent receives the answer text.

**Acceptance Scenarios**:

1. **Given** an agent is waiting for a human response, **When** the human submits an answer, **Then** the agent receives the answer text as the return value of the ask_human call
2. **Given** an agent is waiting and no answer arrives within a reasonable timeout, **When** the timeout is reached, **Then** the agent receives a clear timeout or no-response indication rather than hanging indefinitely

---

### Edge Cases

- What happens when multiple agents ask questions simultaneously? All questions should be queued and displayed independently.
- What happens when the human closes the browser before answering? The question remains pending until answered or timed out.
- What happens when two humans open the web page at the same time and both try to answer the same question? The first submitted answer wins; the second is rejected or ignored.
- What if the question text is very long? The web page should display it fully without truncation.
- What happens if the system restarts while a question is pending? Pending questions should survive restarts (persisted to storage).
- What happens when the human answers a timed-out question? The question remains visible on the web page after timeout expiry (distinguished from pending and answered questions); the human may still submit an answer, but the agent has already been unblocked and the late answer has no effect.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST expose an `ask_human` tool that agents can call with a text question
- **FR-002**: The system MUST store each submitted question with its submission timestamp and status (pending/answered)
- **FR-003**: The system MUST provide a web page that displays all questions, showing pending questions prominently
- **FR-004**: The web page MUST allow a human to enter and submit a text answer for any pending question
- **FR-005**: The system MUST deliver the human's answer back to the agent that submitted the corresponding question
- **FR-006**: The system MUST reject empty questions submitted by agents
- **FR-007**: The web page MUST prevent submission of empty answers
- **FR-008**: Pending questions MUST survive system restarts (persisted storage); answered and timed-out questions are retained for the lifetime of the service process and cleared on restart
- **FR-009**: The web page MUST automatically update when new questions arrive via a server-push mechanism (server-sent events), without requiring a manual page reload
- **FR-010**: The system MUST handle concurrent questions from multiple agents, queuing each independently
- **FR-011**: Each question MUST have a timeout after which the agent receives a no-response indication rather than waiting indefinitely
- **FR-012**: After a question times out, it MUST remain visible on the web page in a distinct "timed out" state; any answer submitted by the human at that point MUST be accepted by the UI but has no effect on the agent (which has already been unblocked)

### Key Entities *(include if feature involves data)*

- **Question**: Represents a question submitted by an agent. Attributes: unique identifier, question text, submission timestamp, status (pending/answered/timed-out), associated agent context
- **Answer**: Represents the human's response to a question. Attributes: answer text, submission timestamp, linked to the question it resolves

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Agents can submit a question and receive a human-provided answer in a complete round-trip interaction
- **SC-002**: All pending questions appear on the web page within 2 seconds of submission, without requiring a page reload
- **SC-003**: 100% of questions answered via the web page are delivered back to the originating agent
- **SC-004**: The web page is usable on any modern desktop browser without installation of additional software
- **SC-005**: Questions persist across service restarts — zero pending questions are lost due to a restart
- **SC-006**: Agents that receive no answer within the configured timeout period are unblocked within 5 seconds of the timeout expiry

## Clarifications

### Session 2026-04-12

- Q: After an agent's timeout expires, can the human still see and answer the timed-out question on the web page? → A: Timed-out questions remain visible and answerable on the web page (in a distinct "timed out" state), but any late answer has no effect — the agent has already been unblocked with a timeout indication.
- Q: What mechanism delivers live updates to the web page when new questions arrive? → A: Server-sent events (SSE) — the server pushes updates to the browser over a persistent connection.
- Q: How long are answered and timed-out questions retained? → A: Retained for the lifetime of the service process (visible on the web page until restart); pending questions survive restarts via persisted storage.

## Assumptions

- The system is used in a trusted environment; no user authentication is required for the human-facing web page
- A single human operator monitors and answers questions (multi-user coordination is out of scope for v1)
- Questions are text-only; file attachments and rich media are out of scope
- The web page is accessed from the same local network or machine as the running service; public internet exposure is out of scope
- The existing mcp-mailbox service infrastructure (HTTP server, persistent storage) will be extended to support this feature
- Default question timeout is 10 minutes, configurable at deployment time
