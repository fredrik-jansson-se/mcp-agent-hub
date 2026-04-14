# Data Model: List Tasks by Status

**Feature Branch**: `008-list-tasks`  
**Date**: 2026-04-13

## Entities

### Task *(existing — no changes)*

Defined in `src/lib.rs:108-120` and persisted in the `tasks` table (migration `0005_create_tasks.sql`).

| Field | Type | Nullable | Notes |
|-------|------|----------|-------|
| `id` | `String` (UUID v4) | No | Primary key |
| `description` | `String` | No | Human-readable work description |
| `metadata` | `Option<String>` | Yes | JSON blob; not returned by `list_tasks` per assumption in spec |
| `status` | `String` | No | One of: `pending`, `in-progress`, `completed`, `failed` |
| `owner_agent` | `Option<String>` | Yes | Agent name that claimed the task |
| `result` | `Option<String>` | Yes | JSON result set on completion |
| `failure_reason` | `Option<String>` | Yes | Set on failure |
| `created_at` | `String` (ISO 8601) | No | Set at insert |
| `updated_at` | `String` (ISO 8601) | No | Updated on status transitions |

**Existing index**: `idx_tasks_status ON tasks (status)` — covers the filtered query.

### ListTasksParams *(new)*

Input struct for the `list_tasks` MCP tool. Added to `src/lib.rs`.

| Field | Type | Required | Notes |
|-------|------|----------|-------|
| `status` | `Option<String>` | No | One of: `pending`, `in-progress`, `completed`, `failed`. Omit to return all tasks. |

**Validation rule**: If `status` is `Some(s)` and `s` is not one of the four valid values (including empty string), the tool returns a structured error. Validation occurs at the tool boundary before any database interaction.

## No New Migrations

The `tasks` table schema already satisfies all requirements for this feature. No `migrations/` changes are needed.
