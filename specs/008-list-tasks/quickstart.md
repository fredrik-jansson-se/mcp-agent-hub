# Quickstart: List Tasks by Status

**Feature Branch**: `008-list-tasks`  
**Date**: 2026-04-13

## Prerequisites

```bash
# Start the server
DATABASE_URL=sqlite:./dev.db cargo run

# Seed test data (run once)
# Use create_task + claim_task + complete_task/fail_task to populate mixed statuses
```

---

## Test Scenario 1 — Filter by status: pending

**Goal**: Verify only pending tasks are returned.

**Setup**: Ensure tasks exist in multiple states:
- Task A: `pending`
- Task B: `in-progress` (claimed by an agent)
- Task C: `completed`
- Task D: `failed`

**Call**:
```json
{ "tool": "list_tasks", "arguments": { "status": "pending" } }
```

**Expected**: JSON array containing only Task A. Tasks B, C, D are absent.

---

## Test Scenario 2 — Empty result (no matching tasks)

**Goal**: Verify an empty list is returned, not an error.

**Call**:
```json
{ "tool": "list_tasks", "arguments": { "status": "completed" } }
```
*(when no completed tasks exist)*

**Expected**: `[]` — an empty JSON array with no error.

---

## Test Scenario 3 — Filter by status: in-progress (owner visible)

**Goal**: Verify in-progress tasks include the claiming agent name.

**Call**:
```json
{ "tool": "list_tasks", "arguments": { "status": "in-progress" } }
```

**Expected**: Each returned task has `"owner_agent": "<agent-name>"` populated (non-null).

---

## Test Scenario 4 — Invalid status value

**Goal**: Verify a clear error is returned for unrecognized status.

**Call**:
```json
{ "tool": "list_tasks", "arguments": { "status": "unknown" } }
```

**Expected**: Tool error message explaining valid status values. No crash or server exit.

**Also test**: `{ "status": "" }` — should return same style of error.

---

## Test Scenario 5 — No filter (all tasks)

**Goal**: Verify all tasks are returned when status is omitted.

**Call**:
```json
{ "tool": "list_tasks", "arguments": {} }
```

**Expected**: All tasks across all statuses are returned, ordered by `created_at` descending.

---

## Test Scenario 6 — Ordering

**Goal**: Verify newest tasks appear first.

**Setup**: Create Task X, then Task Y (both pending).

**Call**:
```json
{ "tool": "list_tasks", "arguments": { "status": "pending" } }
```

**Expected**: Task Y (most recently created) appears before Task X in the array.
