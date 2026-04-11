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

// T003: Message struct — receiver is excluded (filter field, not returned to caller)
#[derive(Debug, Serialize)]
struct Message {
    id: String,
    sender: String,
    content: String,
    sent_at: String,
}

// T007: SendMessageParams struct
#[derive(Debug, Deserialize, JsonSchema)]
struct SendMessageParams {
    /// The name or identifier of the message sender.
    sender: String,
    /// The name or identifier of the intended recipient.
    receiver: String,
    /// The message body.
    content: String,
}

// T010: ReceiveMessagesParams struct
#[derive(Debug, Deserialize, JsonSchema)]
struct ReceiveMessagesParams {
    /// The name or identifier of the recipient to fetch messages for.
    receiver: String,
}

// T005: MailboxServer struct
#[derive(Debug, Clone)]
struct MailboxServer {
    pool: SqlitePool,
    tool_router: ToolRouter<Self>,
}

// T008 + T009 + T011: tool_router impl block containing all tools
#[tool_router]
impl MailboxServer {
    fn new(pool: SqlitePool) -> Self {
        Self {
            pool,
            tool_router: Self::tool_router(),
        }
    }

    /// Send a message from a sender to a named receiver's mailbox.
    #[tool(description = "Send a message to a named receiver's mailbox.")]
    async fn send_message(
        &self,
        Parameters(params): Parameters<SendMessageParams>,
    ) -> CallToolResult {
        if params.sender.is_empty() || params.receiver.is_empty() || params.content.is_empty() {
            return CallToolResult::error(vec![Content::text(
                "sender, receiver, and content must be non-empty",
            )]);
        }
        let id = uuid::Uuid::new_v4().to_string();
        match sqlx::query!(
            "INSERT INTO messages (id, sender, receiver, content) VALUES (?, ?, ?, ?)",
            id,
            params.sender,
            params.receiver,
            params.content,
        )
        .execute(&self.pool)
        .await
        {
            Ok(_) => CallToolResult::success(vec![Content::text("Message sent")]),
            Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
        }
    }

    /// Retrieve all messages addressed to a named receiver, oldest first.
    #[tool(description = "Retrieve all messages for a named receiver, ordered oldest-first.")]
    async fn receive_messages(
        &self,
        Parameters(params): Parameters<ReceiveMessagesParams>,
    ) -> CallToolResult {
        if params.receiver.is_empty() {
            return CallToolResult::error(vec![Content::text("receiver must be non-empty")]);
        }
        match sqlx::query_as!(
            Message,
            "SELECT id, sender, content, sent_at \
             FROM messages \
             WHERE receiver = ? \
             ORDER BY sent_at ASC",
            params.receiver,
        )
        .fetch_all(&self.pool)
        .await
        {
            Ok(messages) => match serde_json::to_string(&messages) {
                Ok(json) => CallToolResult::success(vec![Content::text(json)]),
                Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
            },
            Err(e) => CallToolResult::error(vec![Content::text(e.to_string())]),
        }
    }
}

// T012: ServerHandler impl with custom server info
#[tool_handler(
    router = self.tool_router,
    name = "mcp-mailbox",
    version = "0.1.0"
)]
impl ServerHandler for MailboxServer {}

#[tokio::main]
async fn main() {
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

    let pool = SqlitePool::connect_with(connect_opts).await.unwrap_or_else(|e| {
        eprintln!("Failed to connect to database: {e}");
        std::process::exit(1);
    });

    if let Err(e) = sqlx::migrate!().run(&pool).await {
        eprintln!("Failed to run database migrations: {e}");
        std::process::exit(1);
    }

    let service = StreamableHttpService::new(
        move || Ok(MailboxServer::new(pool.clone())),
        LocalSessionManager::default().into(),
        StreamableHttpServerConfig::default().disable_allowed_hosts(),
    );

    let router = axum::Router::new().nest_service("/mcp", service);
    let port = std::env::var("HTTP_PORT").unwrap_or_else(|_| "8080".to_string());
    tracing::info!("MCP at 0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .unwrap_or_else(|e| {
            eprintln!("Failed to bind to port {port}: {e}");
            std::process::exit(1);
        });

    if let Err(e) = axum::serve(listener, router).await {
        eprintln!("Server error: {e}");
        std::process::exit(1);
    }
}
