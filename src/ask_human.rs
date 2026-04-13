use std::{collections::HashMap, convert::Infallible, fmt, sync::Mutex, time::Duration};

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{
        sse::{Event, KeepAlive, Sse},
        IntoResponse,
    },
    Json,
};
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use tokio::sync::{broadcast, oneshot};
use tokio_stream::wrappers::BroadcastStream;

// ── State ──────────────────────────────────────────────────────────────────

pub struct AskHumanState {
    /// Maps question_id → oneshot sender awaiting an answer from the human.
    pub pending: Mutex<HashMap<String, oneshot::Sender<String>>>,
    /// Broadcast channel for SSE push to connected browser clients.
    pub sse_tx: broadcast::Sender<SsePayload>,
    /// SQLite pool for reading/writing question status.
    pub pool: SqlitePool,
    /// Per-question timeout duration (configurable via ASK_HUMAN_TIMEOUT_SECS).
    pub timeout: Duration,
}

impl fmt::Debug for AskHumanState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AskHumanState")
            .field("timeout", &self.timeout)
            .finish_non_exhaustive()
    }
}

impl AskHumanState {
    pub fn new(pool: SqlitePool, timeout: Duration) -> Self {
        let (sse_tx, _) = broadcast::channel(64);
        Self {
            pending: Mutex::new(HashMap::new()),
            sse_tx,
            pool,
            timeout,
        }
    }
}

// ── SSE payload ────────────────────────────────────────────────────────────

// Variant names are dictated by the SSE contract (question_added, etc.) — prefix is intentional.
#[allow(clippy::enum_variant_names)]
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum SsePayload {
    QuestionAdded {
        id: String,
        question_text: String,
        submitted_at: String,
    },
    QuestionAnswered {
        id: String,
    },
    QuestionTimedOut {
        id: String,
    },
}

// ── DB row ─────────────────────────────────────────────────────────────────

/// Generic response envelope returned by all `/api/data/*` endpoints.
#[derive(Serialize)]
pub struct DataResponse<T> {
    pub rows: Vec<T>,
    pub total: i64,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct AgentDataRow {
    pub name: String,
    pub capabilities: String,
    pub registered_at: String,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct MessageDataRow {
    pub id: String,
    pub sender: String,
    pub receiver: String,
    pub content: String,
    pub sent_at: String,
    pub read: bool,
    pub thread_id: Option<String>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct KvDataRow {
    pub key: String,
    pub value: String,
    pub updated_at: String,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct TaskDataRow {
    pub id: String,
    pub description: String,
    pub status: String,
    pub owner_agent: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct QuestionDataRow {
    pub id: String,
    pub question_text: String,
    pub status: String,
    pub submitted_at: String,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct QuestionRow {
    pub id: String,
    pub question_text: String,
    pub submitted_at: String,
    pub status: String,
}

// ── GET / ──────────────────────────────────────────────────────────────────

pub async fn serve_index() -> impl IntoResponse {
    (
        [(axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8")],
        include_str!("ask_human.html"),
    )
}

// ── GET /api/questions ─────────────────────────────────────────────────────

pub async fn list_questions(
    State(state): State<std::sync::Arc<AskHumanState>>,
) -> impl IntoResponse {
    match sqlx::query_as!(
        QuestionRow,
        "SELECT id, question_text, submitted_at, status FROM questions ORDER BY submitted_at ASC",
    )
    .fetch_all(&state.pool)
    .await
    {
        Ok(rows) => Json::<Vec<QuestionRow>>(rows).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

// ── POST /api/questions/:id/answer ─────────────────────────────────────────

#[derive(Deserialize)]
pub struct AnswerBody {
    pub answer: String,
}

pub async fn submit_answer(
    State(state): State<std::sync::Arc<AskHumanState>>,
    Path(id): Path<String>,
    Json(body): Json<AnswerBody>,
) -> impl IntoResponse {
    if body.answer.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "answer must be non-empty" })),
        )
            .into_response();
    }

    // Check the question exists in SQLite.
    match sqlx::query!("SELECT id FROM questions WHERE id = ?", id)
        .fetch_optional(&state.pool)
        .await
    {
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": "question not found" })),
            )
                .into_response();
        }
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
                .into_response();
        }
        Ok(Some(_)) => {}
    }

    // Remove the oneshot sender under the mutex lock.
    let sender = {
        let mut map = state.pending.lock().unwrap();
        map.remove(&id)
    };

    match sender {
        None => (
            StatusCode::CONFLICT,
            Json(serde_json::json!({ "error": "question is not awaiting an answer" })),
        )
            .into_response(),
        Some(tx) => {
            // Ignore send errors — the receiver may have been dropped by a concurrent timeout.
            let _ = tx.send(body.answer);
            (StatusCode::OK, Json(serde_json::json!({ "ok": true }))).into_response()
        }
    }
}

// ── GET /api/questions/events (SSE) ────────────────────────────────────────

pub async fn sse_events(
    State(state): State<std::sync::Arc<AskHumanState>>,
) -> Sse<impl futures::Stream<Item = Result<Event, Infallible>>> {
    let rx = state.sse_tx.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(|msg| async move {
        match msg {
            Ok(payload) => {
                let data = serde_json::to_string(&payload).ok()?;
                Some(Ok(Event::default().data(data)))
            }
            Err(_) => None,
        }
    });
    Sse::new(stream).keep_alive(KeepAlive::default())
}

// ── GET /api/data/agents ───────────────────────────────────────────────────

pub async fn get_agents_data(
    State(state): State<std::sync::Arc<AskHumanState>>,
) -> impl IntoResponse {
    let rows = sqlx::query_as!(
        AgentDataRow,
        "SELECT name, capabilities, registered_at FROM agents ORDER BY registered_at DESC LIMIT 50"
    )
    .fetch_all(&state.pool)
    .await;

    let total = sqlx::query_scalar!("SELECT COUNT(*) FROM agents")
        .fetch_one(&state.pool)
        .await;

    match (rows, total) {
        (Ok(rows), Ok(total)) => Json(serde_json::json!({
            "rows": rows,
            "total": total
        }))
        .into_response(),
        (Err(e), _) | (_, Err(e)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

// ── GET /api/data/messages ─────────────────────────────────────────────────

pub async fn get_messages_data(
    State(state): State<std::sync::Arc<AskHumanState>>,
) -> impl IntoResponse {
    let rows = sqlx::query_as!(
        MessageDataRow,
        r#"SELECT id, sender, receiver, content, sent_at, read as "read: bool", thread_id
           FROM messages ORDER BY sent_at DESC LIMIT 50"#
    )
    .fetch_all(&state.pool)
    .await;

    let total = sqlx::query_scalar!("SELECT COUNT(*) FROM messages")
        .fetch_one(&state.pool)
        .await;

    match (rows, total) {
        (Ok(rows), Ok(total)) => Json(serde_json::json!({
            "rows": rows,
            "total": total
        }))
        .into_response(),
        (Err(e), _) | (_, Err(e)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

// ── GET /api/data/kv ───────────────────────────────────────────────────────

pub async fn get_kv_data(
    State(state): State<std::sync::Arc<AskHumanState>>,
) -> impl IntoResponse {
    let rows = sqlx::query_as!(
        KvDataRow,
        "SELECT key, value, updated_at FROM kv_store ORDER BY updated_at DESC LIMIT 50"
    )
    .fetch_all(&state.pool)
    .await;

    let total = sqlx::query_scalar!("SELECT COUNT(*) FROM kv_store")
        .fetch_one(&state.pool)
        .await;

    match (rows, total) {
        (Ok(rows), Ok(total)) => Json(serde_json::json!({
            "rows": rows,
            "total": total
        }))
        .into_response(),
        (Err(e), _) | (_, Err(e)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

// ── GET /api/data/tasks ────────────────────────────────────────────────────

pub async fn get_tasks_data(
    State(state): State<std::sync::Arc<AskHumanState>>,
) -> impl IntoResponse {
    let rows = sqlx::query_as!(
        TaskDataRow,
        "SELECT id, description, status, owner_agent, created_at, updated_at FROM tasks ORDER BY updated_at DESC LIMIT 50"
    )
    .fetch_all(&state.pool)
    .await;

    let total = sqlx::query_scalar!("SELECT COUNT(*) FROM tasks")
        .fetch_one(&state.pool)
        .await;

    match (rows, total) {
        (Ok(rows), Ok(total)) => Json(serde_json::json!({
            "rows": rows,
            "total": total
        }))
        .into_response(),
        (Err(e), _) | (_, Err(e)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

// ── GET /api/data/questions ────────────────────────────────────────────────

pub async fn get_questions_data(
    State(state): State<std::sync::Arc<AskHumanState>>,
) -> impl IntoResponse {
    let rows = sqlx::query_as!(
        QuestionDataRow,
        "SELECT id, question_text, status, submitted_at FROM questions ORDER BY submitted_at DESC LIMIT 50"
    )
    .fetch_all(&state.pool)
    .await;

    let total = sqlx::query_scalar!("SELECT COUNT(*) FROM questions")
        .fetch_one(&state.pool)
        .await;

    match (rows, total) {
        (Ok(rows), Ok(total)) => Json(serde_json::json!({
            "rows": rows,
            "total": total
        }))
        .into_response(),
        (Err(e), _) | (_, Err(e)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}
