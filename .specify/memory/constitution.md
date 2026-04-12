<!--
SYNC IMPACT REPORT
==================
Version change: (unversioned template) → 1.0.0
Type: MINOR — initial fill of all principles and governance sections from template state.

Modified principles: N/A (initial ratification — all sections are new)

Added sections:
  - I. MCP Protocol Compliance
  - II. Async-First Design
  - III. Durable SQLite Persistence
  - IV. Input Validation & Error Safety
  - V. Simplicity & Minimal Scope
  - Technology Stack
  - Development Workflow
  - Governance

Removed sections: N/A

Templates requiring updates:
  ✅ .specify/templates/plan-template.md  — Constitution Check section present; aligns with principles
  ✅ .specify/templates/spec-template.md  — Requirements format aligns with validation/scope principles
  ✅ .specify/templates/tasks-template.md — Task phases align with principle-driven categories
  ⚠  specs/001-mcp-mailbox-server/quickstart.md — still references PostgreSQL; MUST be updated
     to reflect SQLite (DATABASE_URL pointing to a .db file, no createdb step)

Follow-up TODOs:
  - Update quickstart.md to reference SQLite instead of PostgreSQL
-->

# mcp-mailbox Constitution

## Core Principles

### I. MCP Protocol Compliance

The server MUST implement the MCP protocol correctly via the `rmcp` crate.
All exposed tools MUST declare a valid JSON Schema for their input arguments.
Tool responses MUST use the MCP-defined result/error envelope — raw panics or
unhandled Rust errors MUST NOT propagate to the MCP caller.

*Rationale*: Interoperability with any spec-compliant MCP client depends on
strict protocol adherence. Deviations silently break client integrations.

### II. Async-First Design

All I/O operations (database access, HTTP handling) MUST be implemented using
`async`/`await` with the `tokio` runtime.
Blocking operations (synchronous file I/O, `std::thread::sleep`, CPU-bound
loops) are PROHIBITED inside async tasks without explicit `spawn_blocking`.

*Rationale*: The server handles concurrent MCP requests over HTTP. Blocking
the tokio thread pool causes latency spikes and deadlocks under load.

### III. Durable SQLite Persistence

All messages MUST be stored in SQLite via `sqlx`.
The database schema MUST be automatically applied on startup using
`CREATE TABLE IF NOT EXISTS` — no external migration tooling is required.
The server MUST fail fast (log error + `std::process::exit` with non-zero
code) if the SQLite database file cannot be opened or migrated on startup.
Messages persist indefinitely; no TTL, eviction, or count limit is applied.

*Rationale*: Consumers of `receive_messages` rely on durability across
restarts. Fail-fast on startup prevents silent data loss from a misconfigured
`DATABASE_URL`.

### IV. Input Validation & Error Safety

All tool inputs (`sender`, `receiver`, `content`) MUST be validated before any
database interaction.
Empty strings for any required field MUST return a structured MCP tool error
response — not a panic, server exit, or unhandled `Result::unwrap`.
Validation MUST occur at the tool boundary (the MCP handler), not deep inside
service or storage layers.

*Rationale*: Graceful error responses preserve server availability. Panics on
bad input are a reliability and security risk.

### V. Simplicity & Minimal Scope

Only add crate dependencies that are demonstrably necessary for the current
feature set. YAGNI applies: do not implement authentication, pagination,
message deletion, read receipts, or a GUI unless explicitly added to scope.
Complexity MUST be justified against a simpler alternative before introduction.

*Rationale*: The mailbox is an infrastructure utility. Scope creep increases
maintenance burden and attack surface without corresponding value.

## Technology Stack

- **Language**: Rust 1.87+, edition 2024
- **MCP SDK**: `rmcp` 1.4.0 (features: `server`, `macros`,
  `transport-streamable-http-server`)
- **HTTP runtime**: `axum` 0.8 on `tokio` 1.51
- **Database**: SQLite via `sqlx` 0.8.6; connection configured via the
  `DATABASE_URL` environment variable (path to a `.db` file)
- **Serialization**: `serde` + `serde_json` + `schemars` 1.0
- **IDs**: `uuid` 1 (v4)
- **Error handling**: `anyhow` 1
- **Observability**: `tracing` + `tracing-subscriber` with `env-filter`

Deviations from this stack MUST be recorded as a constitution amendment.

## Development Workflow

- `cargo clippy` MUST pass (zero warnings) before every build and before
  opening a PR.
- `cargo test` MUST pass before merging any change.
- The combined gate `cargo test && cargo clippy` is the canonical CI check.
- Complicated or non-obvious functions MUST include doc comments (`///`)
  explaining intent and invariants.
- Environment configuration is loaded via `dotenvy`; a `.env` file at the
  project root is the standard local-development mechanism.

## Governance

This constitution supersedes all other project practices. When the constitution
conflicts with a plan, spec, or task document, the constitution wins and the
other document MUST be updated to align.

**Amendment procedure**:
1. Propose the change in a feature spec or PR description.
2. Increment `CONSTITUTION_VERSION` following semantic versioning:
   - MAJOR: backward-incompatible governance change or principle removal.
   - MINOR: new principle or section added.
   - PATCH: clarification, wording, or typo fix.
3. Update `LAST_AMENDED_DATE` to today's date (ISO 8601).
4. Propagate changes to any dependent templates or docs and record them in the
   Sync Impact Report HTML comment at the top of this file.

**Compliance review**: Every PR MUST verify compliance with all five Core
Principles. The Constitution Check section in `plan-template.md` is the
gate — it MUST be completed before Phase 0 research and re-checked after Phase 1
design.

**Runtime guidance**: See `CLAUDE.md` at the project root for agent-specific
development instructions (linting, documentation standards).

**Version**: 1.0.0 | **Ratified**: 2026-04-12 | **Last Amended**: 2026-04-12
