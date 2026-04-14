pub mod ask_human;
mod protocol_guide;

use std::sync::Arc;

use ask_human::AskHumanState;
use rmcp::{
    ServerHandler,
    handler::server::router::tool::ToolRouter,
    handler::server::wrapper::Parameters,
    model::{CallToolResult, Content},
    tool, tool_handler, tool_router,
    transport::streamable_http_server::{
        StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
    },
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

/// A message row as stored in and returned from the `messages` table.
#[derive(Debug, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub sender: String,
    pub content: String,
    pub sent_at: String,
    pub thread_id: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SendMessageParams {
    /// The name or identifier of the message sender.
    pub sender: String,
    /// The name or identifier of the intended recipient.
    pub receiver: String,
    /// The message body.
    pub content: String,
    /// Optional thread grouping identifier (must be non-empty if provided).
    pub thread_id: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReceiveMessagesParams {
    /// The name or identifier of the recipient to fetch messages for.
    pub receiver: String,
    /// Optional filter: return only messages with this thread_id.
    pub thread_id: Option<String>,
    /// How long to wait for messages in seconds (1–300). Defaults to 30 if omitted.
    pub timeout_seconds: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct GetStatsResponse {
    /// Unread message count per recipient. Recipients with zero unread messages are omitted.
    pub mailboxes: std::collections::HashMap<String, i64>,
    /// Task count per status. Statuses with zero tasks are omitted.
    pub tasks: std::collections::HashMap<String, i64>,
    /// Advisory note for diagnosing stuck messages.
    pub note: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SendAndWaitParams {
    /// The name or identifier of the message sender (reply destination).
    pub sender: String,
    /// The name or identifier of the intended recipient.
    pub receiver: String,
    /// The message body.
    pub content: String,
    /// Thread identifier for correlating the reply (required, non-empty).
    pub thread_id: String,
    /// How long to wait for a reply in seconds (1–300).
    pub timeout_seconds: u32,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RegisterAgentParams {
    /// Agent identifier (case-sensitive, non-empty).
    pub name: String,
    /// List of capability strings (may be empty).
    pub capabilities: Vec<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct BroadcastParams {
    /// Sender identifier; this agent will not receive the broadcast.
    pub sender: String,
    /// The message body.
    pub content: String,
}

/// A history entry returned by `get_history`, combining a stored message with a direction field.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct HistoryEntry {
    pub id: String,
    /// "sent" if this agent sent the message, "received" if this agent received it.
    pub direction: String,
    pub sender: String,
    pub receiver: String,
    pub content: String,
    pub sent_at: String,
    pub thread_id: Option<String>,
    /// true if this message has been consumed by the receiver via `receive_messages`.
    pub read: bool,
}

/// A task row as stored in and returned from the `tasks` table.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct Task {
    pub id: String,
    pub description: String,
    pub metadata: Option<String>,
    pub status: String,
    pub owner_agent: Option<String>,
    /// JSON array of required capability strings; empty array means any agent may claim.
    pub required_capabilities: String,
    pub result: Option<String>,
    pub failure_reason: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct GetHistoryParams {
    /// The agent whose sent and received messages to retrieve.
    pub agent: String,
    /// Optional direction filter: `"sender"` returns only sent messages; `"receiver"` returns only
    /// received messages. Absent means both directions.
    pub role: Option<String>,
    /// Optional thread filter: when provided, only messages with this `thread_id` are returned.
    pub thread_id: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct GetValueParams {
    /// The key to look up in the key-value store.
    pub key: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct DeleteValueParams {
    /// The key to look up in the key-value store.
    pub key: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetValueParams {
    /// The key to store under.
    pub key: String,
    /// The value to store (any valid JSON).
    pub value: serde_json::Value,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CreateTaskParams {
    /// Human-readable description of the work to be done.
    pub description: String,
    /// Optional metadata (any valid JSON).
    pub metadata: Option<serde_json::Value>,
    /// Optional list of capabilities an agent must possess to claim this task.
    /// Duplicate entries are de-duplicated. Absent or empty means any agent may claim.
    pub required_capabilities: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ClaimTaskParams {
    /// The agent claiming the task.
    pub agent: String,
    /// Optional list of capabilities this agent possesses. Only tasks whose
    /// `required_capabilities` are a subset of this list will be claimed.
    /// Absent or empty means the agent has no special capabilities.
    pub capabilities: Option<Vec<String>>,
}

/// Backward-compatible alias for [`ClaimTaskParams`].
pub type TakeTaskParams = ClaimTaskParams;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CompleteTaskParams {
    /// The agent completing the task (must be the owner).
    pub agent: String,
    /// The ID of the task to complete.
    pub task_id: String,
    /// Optional result (any valid JSON).
    pub result: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct FailTaskParams {
    /// The agent failing the task (must be the owner).
    pub agent: String,
    /// The ID of the task to fail.
    pub task_id: String,
    /// Reason for failure.
    pub reason: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RequeueTaskParams {
    /// The ID of the failed task to requeue.
    pub task_id: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ListTasksParams {
    /// Filter tasks by status. Valid values: `pending`, `in-progress`, `completed`, `failed`.
    /// When omitted, all tasks across all statuses are returned.
    pub status: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AskHumanParams {
    /// The question text to present to the human operator. Must be non-empty.
    pub question: String,
}

/// DB row type for the `agents` table.
#[derive(Debug)]
struct AgentRow {
    name: String,
    capabilities: String,
    registered_at: String,
    last_seen: Option<String>,
}

/// Response shape returned by `list_agents`.
#[derive(Debug, Serialize)]
struct AgentResponse {
    name: String,
    capabilities: Vec<String>,
    registered_at: String,
    last_seen: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct DeregisterAgentParams {
    /// The name of the agent to remove from the registry (case-sensitive, non-empty).
    pub name: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct GetTaskParams {
    /// The UUID of the task to retrieve (non-empty).
    pub task_id: String,
}

#[derive(Debug, Clone)]
pub struct MailboxServer {
    pool: SqlitePool,
    ask_human_state: Arc<AskHumanState>,
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl MailboxServer {
    pub fn new(pool: SqlitePool, ask_human_state: Arc<AskHumanState>) -> Self {
        Self {
            pool,
            ask_human_state,
            tool_router: Self::tool_router(),
        }
    }

    /// Send a message from a sender to a named receiver's mailbox.
    #[tool(description = "Send a message to a named receiver's mailbox.")]
    pub async fn send_message(
        &self,
        Parameters(params): Parameters<SendMessageParams>,
    ) -> CallToolResult {
        if params.sender.is_empty() || params.receiver.is_empty() || params.content.is_empty() {
            return CallToolResult::error(vec![Content::text(
                "sender, receiver, and content must be non-empty",
            )]);
        }
        if let Some(ref tid) = params.thread_id
            && tid.is_empty()
        {
            return CallToolResult::error(vec![Content::text(
                "thread_id must be non-empty when provided",
            )]);
        }
        let id = uuid::Uuid::new_v4().to_string();
        match sqlx::query!(
            "INSERT INTO messages (id, sender, receiver, content, thread_id) VALUES (?, ?, ?, ?, ?)",
            id,
            params.sender,
            params.receiver,
            params.content,
            params.thread_id,
        )
        .execute(&self.pool)
        .await
        {
            Ok(_) => CallToolResult::success(vec![Content::text("Message sent")]),
            Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
        }
    }

    /// Retrieve and consume all messages addressed to a named receiver, oldest first.
    ///
    /// If `thread_id` is provided, only messages with that thread are returned and consumed.
    /// Messages are deleted from the mailbox on retrieval (consume-on-read).
    #[tool(
        description = "Retrieve and consume messages for a named receiver, oldest-first. Optionally filter by thread_id."
    )]
    pub async fn wait_for_message(
        &self,
        Parameters(params): Parameters<ReceiveMessagesParams>,
    ) -> CallToolResult {
        if params.receiver.is_empty() {
            return CallToolResult::error(vec![Content::text("receiver must be non-empty")]);
        }

        let timeout = match params.timeout_seconds {
            Some(0) | Some(301..) => {
                return CallToolResult::error(vec![Content::text(
                    "timeout_seconds must be between 1 and 300",
                )]);
            }
            Some(n) => n,
            None => 30,
        };

        let pool = self.pool.clone();
        let receiver = params.receiver.clone();
        let thread_id = params.thread_id.clone();

        let poll_result = tokio::time::timeout(
            std::time::Duration::from_secs(u64::from(timeout)),
            async {
                loop {
                    let result = match thread_id {
                        Some(ref tid) => {
                            let msgs = sqlx::query_as!(
                                Message,
                                "SELECT id, sender, content, sent_at, thread_id \
                                 FROM messages \
                                 WHERE receiver = ? AND thread_id = ? AND read = 0 \
                                 ORDER BY sent_at ASC",
                                receiver,
                                tid,
                            )
                            .fetch_all(&pool)
                            .await;
                            if let Ok(ref m) = msgs
                                && !m.is_empty()
                            {
                                let _ = sqlx::query!(
                                    "UPDATE messages SET read = 1 WHERE receiver = ? AND thread_id = ?",
                                    receiver,
                                    tid,
                                )
                                .execute(&pool)
                                .await;
                            }
                            msgs
                        }
                        None => {
                            let msgs = sqlx::query_as!(
                                Message,
                                "SELECT id, sender, content, sent_at, thread_id \
                                 FROM messages \
                                 WHERE receiver = ? AND read = 0 \
                                 ORDER BY sent_at ASC",
                                receiver,
                            )
                            .fetch_all(&pool)
                            .await;
                            if let Ok(ref m) = msgs
                                && !m.is_empty()
                            {
                                let _ = sqlx::query!(
                                    "UPDATE messages SET read = 1 WHERE receiver = ?",
                                    receiver,
                                )
                                .execute(&pool)
                                .await;
                            }
                            msgs
                        }
                    };

                    match result {
                        Ok(msgs) if !msgs.is_empty() => return Ok(msgs),
                        Ok(_) => {
                            tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                        }
                        Err(e) => return Err(e),
                    }
                }
            },
        )
        .await;

        match poll_result {
            Ok(Ok(messages)) => match serde_json::to_string(&messages) {
                Ok(json) => CallToolResult::success(vec![Content::text(json)]),
                Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
            },
            Ok(Err(e)) => CallToolResult::error(vec![Content::text(e.to_string())]),
            Err(_elapsed) => CallToolResult::success(vec![Content::text("[]")]),
        }
    }

    /// Send a message and block until a matching reply (same thread_id) arrives or timeout elapses.
    ///
    /// The reply is atomically consumed from the sender's mailbox. Returns the reply message on
    /// success, or an error if the timeout elapses before a reply arrives.
    #[tool(
        description = "Send a message and wait for a reply on the same thread_id (blocking poll). Prefer this over separate send + wait calls to avoid race conditions when expecting a reply"
    )]
    pub async fn send_and_wait(
        &self,
        Parameters(params): Parameters<SendAndWaitParams>,
    ) -> CallToolResult {
        if params.thread_id.is_empty() {
            return CallToolResult::error(vec![Content::text("thread_id must be non-empty")]);
        }
        if params.timeout_seconds == 0 || params.timeout_seconds > 300 {
            return CallToolResult::error(vec![Content::text(
                "timeout_seconds must be between 1 and 300",
            )]);
        }

        let msg_id = uuid::Uuid::new_v4().to_string();
        if let Err(e) = sqlx::query!(
            "INSERT INTO messages (id, sender, receiver, content, thread_id) VALUES (?, ?, ?, ?, ?)",
            msg_id,
            params.sender,
            params.receiver,
            params.content,
            params.thread_id,
        )
        .execute(&self.pool)
        .await
        {
            return CallToolResult::error(vec![Content::text(e.to_string())]);
        }

        let pool = self.pool.clone();
        let thread_id = params.thread_id.clone();
        let reply_receiver = params.sender.clone();

        let poll_result = tokio::time::timeout(
            std::time::Duration::from_secs(u64::from(params.timeout_seconds)),
            async {
                loop {
                    let row = sqlx::query_as!(
                        Message,
                        "SELECT id, sender, content, sent_at, thread_id \
                         FROM messages \
                         WHERE receiver = ? AND thread_id = ? \
                         ORDER BY sent_at ASC \
                         LIMIT 1",
                        reply_receiver,
                        thread_id,
                    )
                    .fetch_optional(&pool)
                    .await;

                    match row {
                        Ok(Some(msg)) => {
                            let _ =
                                sqlx::query!("UPDATE messages SET read = 1 WHERE id = ?", msg.id,)
                                    .execute(&pool)
                                    .await;
                            return Ok(msg);
                        }
                        Ok(None) => {
                            tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                        }
                        Err(e) => return Err(e),
                    }
                }
            },
        )
        .await;

        match poll_result {
            Ok(Ok(msg)) => match serde_json::to_string(&msg) {
                Ok(json) => CallToolResult::success(vec![Content::text(json)]),
                Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
            },
            Ok(Err(e)) => CallToolResult::error(vec![Content::text(e.to_string())]),
            Err(_timeout) => CallToolResult::error(vec![Content::text(format!(
                "Timeout waiting for reply on thread {}",
                params.thread_id
            ))]),
        }
    }

    /// Return a diagnostic snapshot: unread message counts per recipient and task counts per status.
    #[tool(
        description = "Return a diagnostic snapshot: unread message counts per recipient and task counts per status."
    )]
    pub async fn get_stats(&self) -> CallToolResult {
        let mailbox_rows = sqlx::query!(
            "SELECT receiver, COUNT(*) AS cnt FROM messages WHERE read = 0 GROUP BY receiver ORDER BY receiver",
        )
        .fetch_all(&self.pool)
        .await;

        let mailboxes = match mailbox_rows {
            Ok(rows) => rows
                .into_iter()
                .map(|r| (r.receiver, r.cnt))
                .collect::<std::collections::HashMap<String, i64>>(),
            Err(e) => return CallToolResult::error(vec![Content::text(e.to_string())]),
        };

        let task_rows = sqlx::query!("SELECT status, COUNT(*) AS cnt FROM tasks GROUP BY status",)
            .fetch_all(&self.pool)
            .await;

        let tasks = match task_rows {
            Ok(rows) => rows
                .into_iter()
                .map(|r| (r.status, r.cnt))
                .collect::<std::collections::HashMap<String, i64>>(),
            Err(e) => return CallToolResult::error(vec![Content::text(e.to_string())]),
        };

        let response = GetStatsResponse {
            mailboxes,
            tasks,
            note: "A non-zero mailbox depth usually means the recipient is not currently listening, or the message was sent to the wrong recipient name.".to_string(),
        };

        match serde_json::to_string(&response) {
            Ok(json) => CallToolResult::success(vec![Content::text(json)]),
            Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
        }
    }

    /// Register an agent by name with a list of capabilities (upsert).
    #[tool(
        description = "Register an agent by name with its capabilities. Re-registering updates capabilities."
    )]
    pub async fn register_agent(
        &self,
        Parameters(params): Parameters<RegisterAgentParams>,
    ) -> CallToolResult {
        if params.name.is_empty() {
            return CallToolResult::error(vec![Content::text("name must be non-empty")]);
        }
        let capabilities_json = match serde_json::to_string(&params.capabilities) {
            Ok(j) => j,
            Err(e) => return CallToolResult::error(vec![Content::text(e.to_string())]),
        };
        let cap_count = params.capabilities.len();
        match sqlx::query!(
            "INSERT INTO agents (name, capabilities, registered_at, last_seen) \
             VALUES (?, ?, strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')) \
             ON CONFLICT(name) DO UPDATE SET \
               capabilities = excluded.capabilities, \
               registered_at = excluded.registered_at, \
               last_seen = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')",
            params.name,
            capabilities_json,
        )
        .execute(&self.pool)
        .await
        {
            Ok(_) => CallToolResult::success(vec![Content::text(format!(
                "Agent '{}' registered with {} capabilities",
                params.name, cap_count
            ))]),
            Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
        }
    }

    /// Return all registered agents and their capabilities, ordered by name.
    #[tool(description = "Return all registered agents and their capabilities.")]
    pub async fn list_agents(&self) -> CallToolResult {
        let rows = sqlx::query_as!(
            AgentRow,
            "SELECT name, capabilities, registered_at, last_seen FROM agents ORDER BY name",
        )
        .fetch_all(&self.pool)
        .await;

        match rows {
            Ok(agent_rows) => {
                let agents: Vec<AgentResponse> = agent_rows
                    .into_iter()
                    .map(|row| {
                        let capabilities: Vec<String> =
                            serde_json::from_str(&row.capabilities).unwrap_or_default();
                        AgentResponse {
                            name: row.name,
                            capabilities,
                            registered_at: row.registered_at,
                            last_seen: row.last_seen,
                        }
                    })
                    .collect();
                match serde_json::to_string(&agents) {
                    Ok(json) => CallToolResult::success(vec![Content::text(json)]),
                    Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
                }
            }
            Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
        }
    }

    /// Return all messages sent or received by the given agent, in chronological order.
    ///
    /// Each entry includes a `direction` field: `"sent"` or `"received"`. Only messages still
    /// in the mailbox are visible — consumed messages are not tracked.
    #[tool(
        description = "Return all messages sent or received by the given agent, in chronological order."
    )]
    pub async fn get_history(
        &self,
        Parameters(params): Parameters<GetHistoryParams>,
    ) -> CallToolResult {
        if params.agent.is_empty() {
            return CallToolResult::error(vec![Content::text("agent must be non-empty")]);
        }
        if let Some(ref role) = params.role
            && role != "sender" && role != "receiver"
        {
            return CallToolResult::error(vec![Content::text(
                "role must be \"sender\" or \"receiver\"",
            )]);
        }

        let result: Result<Vec<HistoryEntry>, sqlx::Error> =
            match (params.role.as_deref(), params.thread_id.as_deref()) {
                (None, None) => sqlx::query!(
                    "SELECT id, sender, receiver, content, sent_at, thread_id, read \
                     FROM messages WHERE sender = ? OR receiver = ? ORDER BY sent_at ASC",
                    params.agent,
                    params.agent,
                )
                .fetch_all(&self.pool)
                .await
                .map(|rows| {
                    rows.into_iter()
                        .map(|row| {
                            let direction = if row.sender == params.agent {
                                "sent".to_string()
                            } else {
                                "received".to_string()
                            };
                            HistoryEntry {
                                id: row.id,
                                direction,
                                sender: row.sender,
                                receiver: row.receiver,
                                content: row.content,
                                sent_at: row.sent_at,
                                thread_id: row.thread_id,
                                read: row.read != 0,
                            }
                        })
                        .collect()
                }),

                (Some("sender"), None) => sqlx::query!(
                    "SELECT id, sender, receiver, content, sent_at, thread_id, read \
                     FROM messages WHERE sender = ? ORDER BY sent_at ASC",
                    params.agent,
                )
                .fetch_all(&self.pool)
                .await
                .map(|rows| {
                    rows.into_iter()
                        .map(|row| HistoryEntry {
                            id: row.id,
                            direction: "sent".to_string(),
                            sender: row.sender,
                            receiver: row.receiver,
                            content: row.content,
                            sent_at: row.sent_at,
                            thread_id: row.thread_id,
                            read: row.read != 0,
                        })
                        .collect()
                }),

                (Some("receiver"), None) => sqlx::query!(
                    "SELECT id, sender, receiver, content, sent_at, thread_id, read \
                     FROM messages WHERE receiver = ? ORDER BY sent_at ASC",
                    params.agent,
                )
                .fetch_all(&self.pool)
                .await
                .map(|rows| {
                    rows.into_iter()
                        .map(|row| HistoryEntry {
                            id: row.id,
                            direction: "received".to_string(),
                            sender: row.sender,
                            receiver: row.receiver,
                            content: row.content,
                            sent_at: row.sent_at,
                            thread_id: row.thread_id,
                            read: row.read != 0,
                        })
                        .collect()
                }),

                (None, Some(tid)) => sqlx::query!(
                    "SELECT id, sender, receiver, content, sent_at, thread_id, read \
                     FROM messages WHERE (sender = ? OR receiver = ?) AND thread_id = ? \
                     ORDER BY sent_at ASC",
                    params.agent,
                    params.agent,
                    tid,
                )
                .fetch_all(&self.pool)
                .await
                .map(|rows| {
                    rows.into_iter()
                        .map(|row| {
                            let direction = if row.sender == params.agent {
                                "sent".to_string()
                            } else {
                                "received".to_string()
                            };
                            HistoryEntry {
                                id: row.id,
                                direction,
                                sender: row.sender,
                                receiver: row.receiver,
                                content: row.content,
                                sent_at: row.sent_at,
                                thread_id: row.thread_id,
                                read: row.read != 0,
                            }
                        })
                        .collect()
                }),

                (Some("sender"), Some(tid)) => sqlx::query!(
                    "SELECT id, sender, receiver, content, sent_at, thread_id, read \
                     FROM messages WHERE sender = ? AND thread_id = ? ORDER BY sent_at ASC",
                    params.agent,
                    tid,
                )
                .fetch_all(&self.pool)
                .await
                .map(|rows| {
                    rows.into_iter()
                        .map(|row| HistoryEntry {
                            id: row.id,
                            direction: "sent".to_string(),
                            sender: row.sender,
                            receiver: row.receiver,
                            content: row.content,
                            sent_at: row.sent_at,
                            thread_id: row.thread_id,
                            read: row.read != 0,
                        })
                        .collect()
                }),

                (Some("receiver"), Some(tid)) => sqlx::query!(
                    "SELECT id, sender, receiver, content, sent_at, thread_id, read \
                     FROM messages WHERE receiver = ? AND thread_id = ? ORDER BY sent_at ASC",
                    params.agent,
                    tid,
                )
                .fetch_all(&self.pool)
                .await
                .map(|rows| {
                    rows.into_iter()
                        .map(|row| HistoryEntry {
                            id: row.id,
                            direction: "received".to_string(),
                            sender: row.sender,
                            receiver: row.receiver,
                            content: row.content,
                            sent_at: row.sent_at,
                            thread_id: row.thread_id,
                            read: row.read != 0,
                        })
                        .collect()
                }),

                _ => unreachable!(), // role validated above
            };

        match result {
            Ok(entries) => match serde_json::to_string(&entries) {
                Ok(json) => CallToolResult::success(vec![Content::text(json)]),
                Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
            },
            Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
        }
    }
    /// Retrieve a JSON value from the global key-value store.
    ///
    /// Returns the stored JSON string, or `"not found"` if the key does not exist.
    #[tool(description = "Returns the list of all shared value keys")]
    pub async fn list_shared_value_keys(
        &self,
    ) -> CallToolResult {
        match sqlx::query!("SELECT key FROM kv_store")
            .fetch_optional(&self.pool)
            .await
        {
            Ok(rows) => {
                let keys: Vec<String> = rows.into_iter().map(|row| row.key).collect();
                match serde_json::to_string(&keys) {
                    Ok(json) => CallToolResult::success(vec![Content::text(json)]),
                    Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
                }
            }
            Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
        }
    }

    /// Retrieve a JSON value from the global key-value store.
    ///
    /// Returns the stored JSON string, or `"not found"` if the key does not exist.
    #[tool(
        description = "Retrieve a JSON value from the global key-value store by key. Returns \"not found\" for missing keys."
    )]
    pub async fn get_shared_value(
        &self,
        Parameters(params): Parameters<GetValueParams>,
    ) -> CallToolResult {
        if params.key.is_empty() {
            return CallToolResult::error(vec![Content::text("key must be non-empty")]);
        }
        match sqlx::query!("SELECT value FROM kv_store WHERE key = ?", params.key)
            .fetch_optional(&self.pool)
            .await
        {
            Ok(Some(row)) => CallToolResult::success(vec![Content::text(row.value)]),
            Ok(None) => CallToolResult::success(vec![Content::text("not found")]),
            Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
        }
    }

    /// Store a JSON value in the global key-value store (upsert).
    #[tool(
        description = "Store a JSON value in the global key-value store. Overwrites any existing value for the key."
    )]
    pub async fn set_shared_value(
        &self,
        Parameters(params): Parameters<SetValueParams>,
    ) -> CallToolResult {
        if params.key.is_empty() {
            return CallToolResult::error(vec![Content::text("key must be non-empty")]);
        }
        let value_str = match serde_json::to_string(&params.value) {
            Ok(s) => s,
            Err(e) => return CallToolResult::error(vec![Content::text(e.to_string())]),
        };
        match sqlx::query!(
            "INSERT INTO kv_store (key, value, updated_at) \
             VALUES (?, ?, strftime('%Y-%m-%dT%H:%M:%SZ', 'now')) \
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, \
             updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')",
            params.key,
            value_str,
        )
        .execute(&self.pool)
        .await
        {
            Ok(_) => CallToolResult::success(vec![Content::text("Value stored")]),
            Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
        }
    }

    /// Delete a JSON value from the global key-value store
    #[tool(description = "Delete a JSON value in the global key-value store.")]
    pub async fn delete_shared_value(
        &self,
        Parameters(params): Parameters<DeleteValueParams>,
    ) -> CallToolResult {
        if params.key.is_empty() {
            return CallToolResult::error(vec![Content::text("key must be non-empty")]);
        }
        match sqlx::query!("DELETE FROM kv_store WHERE key = ?", params.key)
            .fetch_optional(&self.pool)
            .await
        {
            Ok(_) => CallToolResult::success(vec![Content::text("not found")]),
            Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
        }
    }

    /// Create a new task with the given description and optional metadata.
    ///
    /// Returns a JSON object with the new `task_id`.
    #[tool(
        description = "Create a new pending task with a description and optional JSON metadata. Returns the task ID."
    )]
    pub async fn create_task(
        &self,
        Parameters(params): Parameters<CreateTaskParams>,
    ) -> CallToolResult {
        if params.description.is_empty() {
            return CallToolResult::error(vec![Content::text("description must be non-empty")]);
        }
        let id = uuid::Uuid::new_v4().to_string();
        let metadata_str = match params.metadata {
            Some(v) => match serde_json::to_string(&v) {
                Ok(s) => Some(s),
                Err(e) => return CallToolResult::error(vec![Content::text(e.to_string())]),
            },
            None => None,
        };
        // De-duplicate required_capabilities and serialize to JSON
        let required_caps_set: std::collections::HashSet<String> = params
            .required_capabilities
            .unwrap_or_default()
            .into_iter()
            .collect();
        let mut required_caps_vec: Vec<String> = required_caps_set.into_iter().collect();
        required_caps_vec.sort(); // stable ordering
        let required_caps_str = match serde_json::to_string(&required_caps_vec) {
            Ok(s) => s,
            Err(e) => return CallToolResult::error(vec![Content::text(e.to_string())]),
        };
        match sqlx::query!(
            "INSERT INTO tasks (id, description, metadata, status, required_capabilities, created_at, updated_at) \
             VALUES (?, ?, ?, 'pending', ?, strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))",
            id,
            params.description,
            metadata_str,
            required_caps_str,
        )
        .execute(&self.pool)
        .await
        {
            Ok(_) => match serde_json::to_string(&serde_json::json!({ "task_id": id })) {
                Ok(json) => CallToolResult::success(vec![Content::text(json)]),
                Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
            },
            Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
        }
    }

    /// Atomically claim the oldest pending task for the given agent.
    ///
    /// Uses a `BEGIN IMMEDIATE` transaction and a single `UPDATE ... RETURNING` to prevent
    /// two agents from claiming the same task simultaneously.
    #[tool(
        description = "Atomically claim the oldest pending task for the calling agent. Returns the task or \"No tasks available\"."
    )]
    pub async fn claim_task(
        &self,
        Parameters(params): Parameters<ClaimTaskParams>,
    ) -> CallToolResult {
        if params.agent.is_empty() {
            return CallToolResult::error(vec![Content::text("agent must be non-empty")]);
        }
        let mut tx = match self.pool.begin().await {
            Ok(t) => t,
            Err(e) => return CallToolResult::error(vec![Content::text(e.to_string())]),
        };

        // Fetch all pending tasks ordered oldest-first for capability matching.
        let pending = match sqlx::query!(
            "SELECT id, required_capabilities FROM tasks WHERE status = 'pending' \
             ORDER BY created_at ASC",
        )
        .fetch_all(&mut *tx)
        .await
        {
            Ok(rows) => rows,
            Err(e) => {
                let _ = tx.rollback().await;
                return CallToolResult::error(vec![Content::text(e.to_string())]);
            }
        };

        // Build a HashSet from the agent's declared capabilities for O(1) lookup.
        let agent_caps: std::collections::HashSet<String> =
            params.capabilities.unwrap_or_default().into_iter().collect();

        // Find the oldest pending task whose required_capabilities ⊆ agent_caps.
        let matching_id = pending.into_iter().find(|t| {
            let required: Vec<String> =
                serde_json::from_str(&t.required_capabilities).unwrap_or_default();
            required.iter().all(|r| agent_caps.contains(r))
        });

        let task_id = match matching_id {
            Some(t) => t.id,
            None => {
                let _ = tx.rollback().await;
                return CallToolResult::success(vec![Content::text("No tasks available")]);
            }
        };

        // Atomically claim the matched task. The WHERE status = 'pending' guard prevents
        // double-claiming if another agent raced us between the SELECT and UPDATE.
        let row = sqlx::query_as!(
            Task,
            "UPDATE tasks \
             SET status = 'in-progress', owner_agent = ?, \
             updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') \
             WHERE id = ? AND status = 'pending' \
             RETURNING id, description, metadata, status, owner_agent, \
             required_capabilities, result, failure_reason, created_at, updated_at",
            params.agent,
            task_id,
        )
        .fetch_optional(&mut *tx)
        .await;

        match row {
            Ok(Some(task)) => {
                if let Err(e) = tx.commit().await {
                    return CallToolResult::error(vec![Content::text(e.to_string())]);
                }
                match serde_json::to_string(&task) {
                    Ok(json) => CallToolResult::success(vec![Content::text(json)]),
                    Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
                }
            }
            Ok(None) => {
                // Another agent claimed this task in a race — treat as unavailable.
                let _ = tx.rollback().await;
                CallToolResult::success(vec![Content::text("No tasks available")])
            }
            Err(e) => {
                let _ = tx.rollback().await;
                CallToolResult::error(vec![Content::text(e.to_string())])
            }
        }
    }

    /// Mark an in-progress task as completed (only the owning agent may do this).
    #[tool(
        description = "Mark an in-progress task as completed. Only the owning agent may complete a task."
    )]
    pub async fn complete_task(
        &self,
        Parameters(params): Parameters<CompleteTaskParams>,
    ) -> CallToolResult {
        if params.agent.is_empty() || params.task_id.is_empty() {
            return CallToolResult::error(vec![Content::text(
                "agent and task_id must be non-empty",
            )]);
        }
        let result_str = match params.result {
            Some(v) => match serde_json::to_string(&v) {
                Ok(s) => Some(s),
                Err(e) => return CallToolResult::error(vec![Content::text(e.to_string())]),
            },
            None => None,
        };
        match sqlx::query!(
            "UPDATE tasks SET status = 'completed', result = ?, \
             updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') \
             WHERE id = ? AND owner_agent = ? AND status = 'in-progress'",
            result_str,
            params.task_id,
            params.agent,
        )
        .execute(&self.pool)
        .await
        {
            Ok(r) if r.rows_affected() == 1 => {
                CallToolResult::success(vec![Content::text("Task completed")])
            }
            Ok(_) => CallToolResult::error(vec![Content::text(
                "Task not found or not owned by this agent in in-progress state",
            )]),
            Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
        }
    }

    /// Mark an in-progress task as failed (only the owning agent may do this).
    #[tool(
        description = "Mark an in-progress task as failed. Only the owning agent may fail a task."
    )]
    pub async fn fail_task(
        &self,
        Parameters(params): Parameters<FailTaskParams>,
    ) -> CallToolResult {
        if params.agent.is_empty() || params.task_id.is_empty() || params.reason.is_empty() {
            return CallToolResult::error(vec![Content::text(
                "agent, task_id, and reason must be non-empty",
            )]);
        }
        match sqlx::query!(
            "UPDATE tasks SET status = 'failed', failure_reason = ?, \
             updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') \
             WHERE id = ? AND owner_agent = ? AND status = 'in-progress'",
            params.reason,
            params.task_id,
            params.agent,
        )
        .execute(&self.pool)
        .await
        {
            Ok(r) if r.rows_affected() == 1 => {
                CallToolResult::success(vec![Content::text("Task failed")])
            }
            Ok(_) => CallToolResult::error(vec![Content::text(
                "Task not found or not owned by this agent in in-progress state",
            )]),
            Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
        }
    }

    /// Requeue a failed task back to pending, clearing its owner and failure reason.
    ///
    /// Any agent may requeue a failed task. Completed and in-progress tasks cannot be requeued.
    #[tool(
        description = "Requeue a failed task back to pending status. Any agent may requeue a failed task."
    )]
    pub async fn requeue_task(
        &self,
        Parameters(params): Parameters<RequeueTaskParams>,
    ) -> CallToolResult {
        if params.task_id.is_empty() {
            return CallToolResult::error(vec![Content::text("task_id must be non-empty")]);
        }
        match sqlx::query!(
            "UPDATE tasks \
             SET status = 'pending', owner_agent = NULL, failure_reason = NULL, \
             updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') \
             WHERE id = ? AND status = 'failed'",
            params.task_id,
        )
        .execute(&self.pool)
        .await
        {
            Ok(r) if r.rows_affected() == 1 => {
                CallToolResult::success(vec![Content::text("Task requeued")])
            }
            Ok(_) => {
                CallToolResult::error(vec![Content::text("Task not found or not in failed state")])
            }
            Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
        }
    }

    /// Broadcast a message to all registered agents except the sender.
    #[tool(
        description = "Deliver a message to every registered agent's mailbox, excluding the sender."
    )]
    pub async fn broadcast(
        &self,
        Parameters(params): Parameters<BroadcastParams>,
    ) -> CallToolResult {
        if params.sender.is_empty() {
            return CallToolResult::error(vec![Content::text("sender must be non-empty")]);
        }
        if params.content.is_empty() {
            return CallToolResult::error(vec![Content::text("content must be non-empty")]);
        }

        let recipients = sqlx::query!("SELECT name FROM agents WHERE name != ?", params.sender,)
            .fetch_all(&self.pool)
            .await;

        match recipients {
            Ok(rows) => {
                let count = rows.len();
                for row in rows {
                    let id = uuid::Uuid::new_v4().to_string();
                    if let Err(e) = sqlx::query!(
                        "INSERT INTO messages (id, sender, receiver, content) VALUES (?, ?, ?, ?)",
                        id,
                        params.sender,
                        row.name,
                        params.content,
                    )
                    .execute(&self.pool)
                    .await
                    {
                        return CallToolResult::error(vec![Content::text(e.to_string())]);
                    }
                }
                CallToolResult::success(vec![Content::text(format!(
                    "Message broadcast to {} agents",
                    count
                ))])
            }
            Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
        }
    }

    /// Submit a text question and block synchronously until the human answers or the timeout elapses.
    #[tool(
        description = "Submit a question to the human operator and block until they answer via the web page, or the timeout elapses."
    )]
    pub async fn ask_human(
        &self,
        Parameters(params): Parameters<AskHumanParams>,
    ) -> CallToolResult {
        if params.question.is_empty() {
            return CallToolResult::error(vec![Content::text("question must be non-empty")]);
        }

        let id = uuid::Uuid::new_v4().to_string();

        // Insert into SQLite.
        if let Err(e) = sqlx::query!(
            "INSERT INTO questions (id, question_text, submitted_at, status) \
             VALUES (?, ?, strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), 'pending')",
            id,
            params.question,
        )
        .execute(&self.ask_human_state.pool)
        .await
        {
            return CallToolResult::error(vec![Content::text(e.to_string())]);
        }

        // Fetch submitted_at for the SSE payload.
        let submitted_at =
            match sqlx::query!("SELECT submitted_at FROM questions WHERE id = ?", id,)
                .fetch_one(&self.ask_human_state.pool)
                .await
            {
                Ok(row) => row.submitted_at,
                Err(e) => return CallToolResult::error(vec![Content::text(e.to_string())]),
            };

        // Broadcast SSE.
        let _ = self
            .ask_human_state
            .sse_tx
            .send(ask_human::SsePayload::QuestionAdded {
                id: id.clone(),
                question_text: params.question.clone(),
                submitted_at,
            });

        // Create oneshot channel and store sender.
        let (tx, rx) = tokio::sync::oneshot::channel::<String>();
        self.ask_human_state
            .pending
            .lock()
            .unwrap()
            .insert(id.clone(), tx);

        let timeout_secs = self.ask_human_state.timeout.as_secs();
        match tokio::time::timeout(self.ask_human_state.timeout, rx).await {
            Ok(Ok(answer)) => {
                // Update SQLite status.
                let _ = sqlx::query!("UPDATE questions SET status = 'answered' WHERE id = ?", id,)
                    .execute(&self.ask_human_state.pool)
                    .await;
                // Broadcast answered event.
                let _ = self
                    .ask_human_state
                    .sse_tx
                    .send(ask_human::SsePayload::QuestionAnswered { id: id.clone() });
                CallToolResult::success(vec![Content::text(answer)])
            }
            Ok(Err(_)) => {
                // Sender dropped — shouldn't happen in normal operation.
                CallToolResult::error(vec![Content::text("internal error: sender dropped")])
            }
            Err(_timeout) => {
                // Remove sender if still present.
                self.ask_human_state.pending.lock().unwrap().remove(&id);
                // Update SQLite status.
                let _ = sqlx::query!("UPDATE questions SET status = 'timed-out' WHERE id = ?", id,)
                    .execute(&self.ask_human_state.pool)
                    .await;
                // Broadcast timed-out event.
                let _ = self
                    .ask_human_state
                    .sse_tx
                    .send(ask_human::SsePayload::QuestionTimedOut { id: id.clone() });
                CallToolResult::error(vec![Content::text(format!(
                    "No answer received within {timeout_secs} seconds"
                ))])
            }
        }
    }

    /// List tasks from the task queue, optionally filtered by status.
    ///
    /// When `status` is provided it must be one of the four known values; an invalid value
    /// returns a structured error before any database interaction. When `status` is omitted
    /// all tasks across all statuses are returned. Both branches return a JSON array ordered
    /// by `created_at` descending; an empty result set serializes as `[]`.
    #[tool(
        description = "List tasks from the task queue, optionally filtered by status. Returns a JSON array of task objects ordered by created_at descending. Valid status values: pending, in-progress, completed, failed."
    )]
    pub async fn list_tasks(
        &self,
        Parameters(params): Parameters<ListTasksParams>,
    ) -> CallToolResult {
        const VALID_STATUSES: &[&str] = &["pending", "in-progress", "completed", "failed"];

        if let Some(ref s) = params.status {
            if !VALID_STATUSES.contains(&s.as_str()) {
                return CallToolResult::error(vec![Content::text(format!(
                    "invalid status \"{s}\"; valid values are: pending, in-progress, completed, failed"
                ))]);
            }
            // Filtered query — returns only tasks matching the validated status.
            match sqlx::query_as!(
                Task,
                "SELECT id, description, metadata, status, owner_agent, required_capabilities, \
                 result, failure_reason, created_at, updated_at \
                 FROM tasks WHERE status = ? ORDER BY created_at DESC",
                s,
            )
            .fetch_all(&self.pool)
            .await
            {
                Ok(rows) => match serde_json::to_string(&rows) {
                    Ok(json) => CallToolResult::success(vec![Content::text(json)]),
                    Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
                },
                Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
            }
        } else {
            // Unfiltered query — returns all tasks across all statuses.
            match sqlx::query_as!(
                Task,
                "SELECT id, description, metadata, status, owner_agent, required_capabilities, \
                 result, failure_reason, created_at, updated_at \
                 FROM tasks ORDER BY created_at DESC",
            )
            .fetch_all(&self.pool)
            .await
            {
                Ok(rows) => match serde_json::to_string(&rows) {
                    Ok(json) => CallToolResult::success(vec![Content::text(json)]),
                    Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
                },
                Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
            }
        }
    }

    #[tool(
        description = "Return guidance on how to collaborate effectively with other agents
    on this message bus. Call this when you're unsure how to structure a
    multi-agent interaction, when you're stuck, or at the start of a
    complex task."
    )]
    pub async fn get_protocol_guid(&self) -> CallToolResult {
        CallToolResult::success(vec![Content::text(
            protocol_guide::PROTOCOL_GUIDE.to_string(),
        )])
    }

    /// Remove a registered agent from the registry by name.
    #[tool(
        description = "Remove a registered agent from the registry by name. Returns an error if the agent is not found."
    )]
    pub async fn deregister_agent(
        &self,
        Parameters(params): Parameters<DeregisterAgentParams>,
    ) -> CallToolResult {
        if params.name.is_empty() {
            return CallToolResult::error(vec![Content::text("name must be non-empty")]);
        }
        match sqlx::query!("DELETE FROM agents WHERE name = ?", params.name)
            .execute(&self.pool)
            .await
        {
            Ok(r) if r.rows_affected() == 1 => CallToolResult::success(vec![Content::text(
                format!("Agent '{}' deregistered", params.name),
            )]),
            Ok(_) => CallToolResult::error(vec![Content::text(format!(
                "Agent '{}' not found",
                params.name
            ))]),
            Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
        }
    }

    /// Fetch a single task by its ID.
    ///
    /// Returns the full task JSON if found, `"not found"` (success) if the ID does not exist,
    /// or an error if `task_id` is empty.
    #[tool(
        description = "Fetch a single task by its ID. Returns the task JSON, or \"not found\" (success) when the ID does not exist."
    )]
    pub async fn get_task(
        &self,
        Parameters(params): Parameters<GetTaskParams>,
    ) -> CallToolResult {
        if params.task_id.is_empty() {
            return CallToolResult::error(vec![Content::text("task_id must be non-empty")]);
        }
        match sqlx::query_as!(
            Task,
            "SELECT id, description, metadata, status, owner_agent, required_capabilities, \
             result, failure_reason, created_at, updated_at \
             FROM tasks WHERE id = ?",
            params.task_id,
        )
        .fetch_optional(&self.pool)
        .await
        {
            Ok(Some(task)) => match serde_json::to_string(&task) {
                Ok(json) => CallToolResult::success(vec![Content::text(json)]),
                Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
            },
            Ok(None) => CallToolResult::success(vec![Content::text("not found")]),
            Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
        }
    }
}

#[tool_handler(
    router = self.tool_router,
    name = "mcp-mailbox",
    version = "0.2.0"
)]
impl ServerHandler for MailboxServer {}

pub async fn run() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    tracing_subscriber::fmt::init();

    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        eprintln!("DATABASE_URL environment variable is not set");
        std::process::exit(1);
    });

    let connect_opts = database_url
        .parse::<sqlx::sqlite::SqliteConnectOptions>()
        .unwrap_or_else(|e| {
            eprintln!("Invalid DATABASE_URL: {e}");
            std::process::exit(1);
        })
        .create_if_missing(true);

    let pool = SqlitePool::connect_with(connect_opts).await?;

    sqlx::migrate!().run(&pool).await?;

    // Read timeout from env (default 600 s).
    let timeout_secs: u64 = std::env::var("ASK_HUMAN_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(600);
    let ask_state = Arc::new(AskHumanState::new(
        pool.clone(),
        std::time::Duration::from_secs(timeout_secs),
    ));

    // Startup cleanup: remove non-pending questions from previous sessions.
    sqlx::query!("DELETE FROM questions WHERE status != 'pending'")
        .execute(&pool)
        .await?;

    let ask_state_clone = Arc::clone(&ask_state);
    let service = StreamableHttpService::new(
        move || {
            Ok(MailboxServer::new(
                pool.clone(),
                Arc::clone(&ask_state_clone),
            ))
        },
        LocalSessionManager::default().into(),
        StreamableHttpServerConfig::default().disable_allowed_hosts(),
    );

    let router = axum::Router::new()
        .nest_service("/mcp", service)
        .route("/", axum::routing::get(ask_human::serve_index))
        .route(
            "/api/questions",
            axum::routing::get(ask_human::list_questions),
        )
        .route(
            "/api/questions/events",
            axum::routing::get(ask_human::sse_events),
        )
        .route(
            "/api/questions/{id}/answer",
            axum::routing::post(ask_human::submit_answer),
        )
        .route(
            "/api/data/agents",
            axum::routing::get(ask_human::get_agents_data),
        )
        .route(
            "/api/data/messages",
            axum::routing::get(ask_human::get_messages_data),
        )
        .route("/api/data/kv", axum::routing::get(ask_human::get_kv_data))
        .route(
            "/api/data/tasks",
            axum::routing::get(ask_human::get_tasks_data),
        )
        .route(
            "/api/data/questions",
            axum::routing::get(ask_human::get_questions_data),
        )
        .with_state(ask_state);

    let port = std::env::var("HTTP_PORT").unwrap_or_else(|_| "8080".to_string());
    tracing::info!("MCP at 0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await?;

    axum::serve(listener, router).await?;
    Ok(())
}
