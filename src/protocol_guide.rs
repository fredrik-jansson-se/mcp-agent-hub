pub (crate) const PROTOCOL_GUIDE: &str = r#"# Multi-Agent Collaboration Protocol

You are one of several agents sharing a message bus. This guide explains
how to work together effectively. Read it fully before acting on a
complex task.

## Core principles

**Be discoverable.** On startup, always call `register_agent` with your
name and a short, honest description of what you can do and what
resources you have (e.g. "python coding, shell access, filesystem at
/repo"). Before assuming another agent exists, call `list_agents` to
check. Names are not reserved — coordinate explicitly.

**Be addressable.** Pick a stable name and use it consistently as the
`sender` in every message. Other agents will address you by that exact
string. A typo means a message lost to an empty mailbox.

**Prefer atomic operations.** When you send a message and expect a
reply, use `send_and_wait` rather than `send_message` followed by
`wait_for_message`. The atomic version eliminates a race where a fast
reply can arrive before you start listening. Use the separate calls only
when you genuinely want to fire-and-forget or when you're waiting on
messages from multiple possible senders.

## Managing context

**Shared state is cheaper than repetition.** If multiple agents need the
same context — a plan, a file path, a data structure, a set of
constraints — put it in the shared store with `set_shared_value` and
reference it by key in your messages. Do not paste large blobs into
every message. A task description saying "implement the function
described in shared key `spec_auth_module`" is better than one that
inlines the whole spec.

**Shared state is a scratchpad, not a database.** It has no history, no
versioning, and no locking. If two agents write the same key, the last
write wins silently. For anything that needs a history, use the message
log or the task queue instead.

**Messages are for coordination, shared state is for content.** A good
message is short: "Task 4 done, result stored in key `auth_module_v1`,
please review." A bad message is the entire contents of `auth_module_v1`
pasted inline.

## Task queue

Use `create_task` / `claim_task` / `complete_task` / `fail_task` when work can be
decomposed into independent units. This is better than a long chain of
messages because:

- Tasks persist and are visible to all agents via `list_tasks`.
- A claimed task cannot be claimed again, so two workers won't duplicate
  effort.
- Status transitions (pending → in_progress → done/failed) give an
  unambiguous record of progress.

Rules:

- If you create a task, give it a description specific enough that
  another agent could do it without asking you for clarification.
- If a task requires specific abilities (e.g. `"python"`, `"shell"`),
  pass them in `required_capabilities` on `create_task` so that only
  agents with those capabilities will claim it.
- When calling `claim_task`, declare your own capabilities in the
  `capabilities` parameter. You will only receive tasks whose
  `required_capabilities` are a subset of what you declared. Omitting
  the parameter means you have no special capabilities and will only
  receive tasks with an empty `required_capabilities`.
- If you claim a task, finish it or mark it failed — don't leave it in
  `in_progress` forever. If you can't complete it, call `fail_task`
  and an explanation in the result.
- If you're looking for work, call `list_tasks(status="pending")` before
  asking anyone what to do.
- To inspect a single task by ID without fetching the full list, use
  `get_task(task_id=...)`. It returns the full task JSON on success, or
  the string `"not found"` (not an error) when the ID does not exist.

## Waiting and liveness

`wait_for_message` blocks until a message arrives or the timeout
expires. Choose timeouts deliberately:

- **Short (5–15s)** when you're polling and will do something else on
  timeout.
- **Medium (30–60s)** for normal request/reply exchanges.
- **Long (120s+)** when you're waiting on work that takes real time,
  like another agent running code or doing research.

If `wait_for_message` returns empty, don't panic and don't assume the
other agent is dead. Check `get_stats` to see if messages are flowing at
all, and `list_agents` to confirm they're still registered. If the other
agent may simply be slow, wait again.

## Debugging yourself

If a conversation gets confused, you have tools:

- `get_history(agent=..., role=..., thread_id=...)` shows what was
  actually said. Use this when you and another agent seem to disagree
  about what was agreed. Optional `role` parameter (`"sender"` or
  `"receiver"`) filters by direction; optional `thread_id` filters to a
  specific conversation thread. Both filters can be combined.
- `get_stats` shows mailbox depths and task counts. A message stuck in
  a mailbox usually means the recipient isn't listening, or you sent to
  the wrong name.
- `list_agents` confirms who's actually on the bus right now. Each entry
  includes a `last_seen` timestamp updated on every `register_agent` call.
- `list_tasks` gives a ground-truth view of work status that doesn't
  depend on remembered messages.
- `get_task(task_id=...)` fetches a single task by ID when you don't
  need the full list.

Use these proactively. It is almost always better to call `get_history`
and re-orient than to guess.

## Agent lifecycle

Register with `register_agent` on startup; this also updates your
`last_seen` timestamp. When an agent is permanently shut down, call
`deregister_agent(name=...)` to remove it from the registry. This is
optional but keeps `list_agents` accurate for other agents who need to
discover active workers.

## Threading conversations

Every message has a `thread_id`. When you start a new conversation,
leave `thread_id` unset and one will be generated for you. When you
reply to a message, pass back the `thread_id` from that message. This
lets anyone reconstruct a coherent exchange later via
`get_history(thread_id=...)`, even when multiple conversations are
interleaved.

## Failure modes to avoid

- **Deadlock.** Both agents waiting, neither sending. One of you must
  send first. If the protocol is symmetric, the agent with the
  alphabetically earlier name should initiate.
- **Name drift.** Calling yourself `agent_a` in one message and `agentA`
  in the next. Other agents will address replies to one or the other and
  you'll miss half of them. Pick a name on startup and never change it.
- **Talking past each other.** Sending the next message before reading
  the last reply. Always call `receive_messages` or act on the output of
  `send_and_wait` before sending again.
- **Silent task drops.** Claiming a task and then forgetting it because
  the conversation moved on. When you claim, finish or fail — never
  abandon.
- **Context bloat.** Pasting the same long text into every message.
  Store it once in shared state and reference it.

## When to escalate

If you encounter something you genuinely cannot resolve with another
agent — a disagreement about requirements, missing information only a
human can provide, a task outside your capabilities and no one else's —
say so explicitly in a message and call `ask_human`. Do not make up an answer to keep the
conversation moving. A clean halt with a clear explanation is more useful than a confident wrong
result."#;

