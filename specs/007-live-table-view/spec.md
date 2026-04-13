# Feature Specification: Live Data Table View

**Feature Branch**: `007-live-table-view`
**Created**: 2026-04-13
**Status**: Draft
**Input**: User description: "Add view to the bottom of the / web page where all tables are rendered and updated automatically."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - View live system state at a glance (Priority: P1)

An operator opens the web UI to check what the agent hub currently contains. Below the questions panel they see a set of tables — one per data entity — populated with live data. Each table shows the most recent rows and refreshes automatically without a page reload.

**Why this priority**: This is the core value of the feature. Without live data the tables are just a static snapshot that becomes stale immediately.

**Independent Test**: Open `/` in a browser with data already in the database. Scroll to the bottom. Verify that tables for Agents, Messages, KV Store, Tasks, and Questions are rendered with correct column headings and populated rows.

**Acceptance Scenarios**:

1. **Given** the hub has registered agents, messages, kv entries, tasks, and questions in the database, **When** an operator loads `/`, **Then** each table section appears at the bottom of the page with the correct columns and data rows.
2. **Given** the page is open, **When** a new row is added to any table, **Then** that table updates within 5 seconds to reflect the change — without a page reload.
3. **Given** a table has no data, **When** the section renders, **Then** an empty-state message is shown instead of an empty table.

---

### User Story 2 - Monitor task and message activity in real time (Priority: P2)

An operator is watching the hub during an active agent run. Tasks change status from `pending` → `in-progress` → `completed`/`failed` and new messages arrive. The table view reflects these changes as they happen so the operator can spot stuck or failed tasks immediately.

**Why this priority**: Real-time reflection of changing state (especially tasks and messages) is the primary operational use-case for a human watching the hub.

**Independent Test**: With the page open, use the MCP tools or a test client to create a task, take it, and complete it. Verify the Tasks table row updates at each stage without reloading the page.

**Acceptance Scenarios**:

1. **Given** a task exists with status `pending`, **When** an agent claims it (status becomes `in-progress`), **Then** the Tasks table row updates to show the new status and owner agent.
2. **Given** a message is delivered to an agent's mailbox, **When** it is read (marked read), **Then** the Messages table reflects the updated read status.

---

### User Story 3 - Inspect KV store and agent registry (Priority: P3)

An operator wants to see which agents are registered and what values are in the shared key-value store. These change less frequently but are useful for debugging agent coordination.

**Why this priority**: Useful for debugging but changes are infrequent; polling is acceptable rather than real-time push.

**Independent Test**: Register an agent and set a KV key via the MCP tools. Reload or wait for the next poll cycle. Verify the Agents and KV Store tables show the new data.

**Acceptance Scenarios**:

1. **Given** an agent is registered with capabilities, **When** the Agents table renders, **Then** the agent name, capabilities, and registration time are displayed.
2. **Given** a KV key has been set, **When** the KV Store table renders, **Then** the key, value (truncated if long), and last-updated timestamp are displayed.

---

### Edge Cases

- What happens when a table has thousands of rows? Display is limited to the most recent N rows (see Assumptions) with a count indicator showing total rows.
- How does the system handle a long JSON value in the KV store or task metadata? Values are truncated with an ellipsis at a reasonable character limit.
- What happens if the server is unreachable during a polling cycle? The tables retain their last-known state and the connection status indicator shows a warning.
- What if the database has no rows in any table? Each table section shows an empty-state message.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The page MUST display a dedicated section below the existing questions panel containing one sub-section per data table: Agents, Messages, KV Store, Tasks, and Questions (summary).
- **FR-002**: Each sub-section MUST display a labelled table with appropriate columns for the entity (see Key Entities below).
- **FR-003**: Each table MUST show the most recent rows up to a configurable display limit (default 50), sorted by the most recently created or updated timestamp descending.
- **FR-004**: All tables MUST refresh automatically at a regular poll interval (default 5 seconds) so that data changes are reflected without a page reload.
- **FR-005**: New API endpoints MUST be added to serve each table's data as JSON, accessible without authentication.
- **FR-006**: Long text values (content, JSON metadata, KV values) MUST be truncated in the table display to preserve readability, with the full value accessible on hover or expansion.
- **FR-007**: When a table has no rows, the sub-section MUST display a clear empty-state message instead of an empty table.
- **FR-008**: The existing questions panel and its SSE-driven live update behaviour MUST be unaffected by this change.
- **FR-009**: The connection status indicator MUST reflect the live/offline state of the polling mechanism for the data tables.

### Key Entities

- **Agents**: name, capabilities (comma-separated list), registered_at
- **Messages**: id (short), sender, receiver, content (truncated), sent_at, read status
- **KV Store**: key, value (truncated), updated_at
- **Tasks**: id (short), description (truncated), status, owner_agent, created_at, updated_at
- **Questions**: id (short), question_text (truncated), status, submitted_at — displayed as a compact summary table distinct from the interactive card view above

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: All five data tables are visible below the questions panel on a single page load with no additional navigation required.
- **SC-002**: Table data reflects changes made to the database within 10 seconds of the change occurring (2× the default poll interval as tolerance).
- **SC-003**: The page remains fully functional (questions panel, answer submission, SSE connection) after the table view is added — no regressions.
- **SC-004**: Tables with more than 50 rows display only the 50 most recent, with a row count indicator showing the total.
- **SC-005**: An operator can determine the current status of all active tasks and unread messages without leaving the page.

## Assumptions

- The display row limit of 50 per table is sufficient for operational monitoring; full data export is out of scope.
- Poll-based refresh (every 5 seconds) is acceptable for all tables; SSE push is not extended to the new tables in this iteration.
- No authentication or access control is added; the page is assumed to run in a trusted internal network.
- The page layout remains single-column; no responsive breakpoints or mobile-specific layout changes are required.
- Truncation limit for long text fields is 120 characters displayed, full text shown on title/hover.
- The Questions summary table is read-only; the interactive answer-submission cards above remain the primary interface for human-in-the-loop responses.
