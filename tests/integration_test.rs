use std::sync::Arc;

use mcp_mailbox::{
    BroadcastParams, GetHistoryParams, MailboxServer, ReceiveMessagesParams, RegisterAgentParams,
    SendAndWaitParams, SendMessageParams, ask_human::AskHumanState,
};
use rmcp::handler::server::wrapper::Parameters;
use sqlx::SqlitePool;

/// Create an in-memory SQLite pool with all migrations applied.
async fn test_pool() -> SqlitePool {
    let opts = "sqlite::memory:"
        .parse::<sqlx::sqlite::SqliteConnectOptions>()
        .unwrap();
    let pool = SqlitePool::connect_with(opts).await.unwrap();
    sqlx::migrate!().run(&pool).await.unwrap();
    pool
}

fn server(pool: SqlitePool) -> MailboxServer {
    let state = Arc::new(AskHumanState::new(
        pool.clone(),
        std::time::Duration::from_secs(600),
    ));
    MailboxServer::new(pool, state)
}

/// Extract the text content from a successful CallToolResult.
fn ok_text(result: rmcp::model::CallToolResult) -> String {
    assert!(!result.is_error.unwrap_or(false), "expected success, got error: {result:?}");
    result
        .content
        .into_iter()
        .filter_map(|c| c.as_text().map(|t| t.text.clone()))
        .collect::<Vec<_>>()
        .join("")
}

/// Assert that a CallToolResult is an error and return its message.
fn err_text(result: rmcp::model::CallToolResult) -> String {
    assert!(result.is_error.unwrap_or(false), "expected error, got success: {result:?}");
    result
        .content
        .into_iter()
        .filter_map(|c| c.as_text().map(|t| t.text.clone()))
        .collect::<Vec<_>>()
        .join("")
}

// ─── US1: Thread-Grouped Messages ────────────────────────────────────────────

#[tokio::test]
async fn us1_send_with_thread_id_and_filter() {
    let s = server(test_pool().await);

    // Send one message with thread_id and one without
    ok_text(
        s.send_message(Parameters(SendMessageParams {
            sender: "alice".into(),
            receiver: "bob".into(),
            content: "threaded msg".into(),
            thread_id: Some("req-42".into()),
        }))
        .await,
    );
    ok_text(
        s.send_message(Parameters(SendMessageParams {
            sender: "alice".into(),
            receiver: "bob".into(),
            content: "unthreaded msg".into(),
            thread_id: None,
        }))
        .await,
    );

    // Fetch with thread_id filter — only the tagged message is returned
    let json = ok_text(
        s.wait_for_message(Parameters(ReceiveMessagesParams {
            receiver: "bob".into(),
            thread_id: Some("req-42".into()),
        }))
        .await,
    );
    let msgs: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
    assert_eq!(msgs.len(), 1);
    assert_eq!(msgs[0]["content"], "threaded msg");
    assert_eq!(msgs[0]["thread_id"], "req-42");

    // Fetch without filter — only the unthreaded message remains
    let json2 = ok_text(
        s.wait_for_message(Parameters(ReceiveMessagesParams {
            receiver: "bob".into(),
            thread_id: None,
        }))
        .await,
    );
    let msgs2: Vec<serde_json::Value> = serde_json::from_str(&json2).unwrap();
    assert_eq!(msgs2.len(), 1);
    assert_eq!(msgs2[0]["content"], "unthreaded msg");
    assert!(msgs2[0]["thread_id"].is_null());
}

#[tokio::test]
async fn us1_thread_id_field_in_returned_messages() {
    let s = server(test_pool().await);

    ok_text(
        s.send_message(Parameters(SendMessageParams {
            sender: "a".into(),
            receiver: "b".into(),
            content: "hi".into(),
            thread_id: Some("t1".into()),
        }))
        .await,
    );

    let json = ok_text(
        s.wait_for_message(Parameters(ReceiveMessagesParams {
            receiver: "b".into(),
            thread_id: None,
        }))
        .await,
    );
    let msgs: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
    assert_eq!(msgs.len(), 1);
    assert_eq!(msgs[0]["thread_id"], "t1");
}

#[tokio::test]
async fn us1_empty_thread_id_rejected_on_send() {
    let s = server(test_pool().await);

    let msg = err_text(
        s.send_message(Parameters(SendMessageParams {
            sender: "a".into(),
            receiver: "b".into(),
            content: "hi".into(),
            thread_id: Some("".into()),
        }))
        .await,
    );
    assert!(msg.contains("thread_id"), "error should mention thread_id: {msg}");
}

#[tokio::test]
async fn us1_receive_returns_empty_for_wrong_thread() {
    let s = server(test_pool().await);

    ok_text(
        s.send_message(Parameters(SendMessageParams {
            sender: "a".into(),
            receiver: "b".into(),
            content: "msg".into(),
            thread_id: Some("thread-A".into()),
        }))
        .await,
    );

    let json = ok_text(
        s.wait_for_message(Parameters(ReceiveMessagesParams {
            receiver: "b".into(),
            thread_id: Some("thread-B".into()),
        }))
        .await,
    );
    let msgs: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
    assert!(msgs.is_empty());
}

// ─── US2: Blocking Send-and-Wait ─────────────────────────────────────────────

#[tokio::test]
async fn us2_reply_arrives_before_timeout() {
    let s = server(test_pool().await);
    let s2 = s.clone();

    // Spawn a task that delivers the reply after a short delay
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        s2.send_message(Parameters(SendMessageParams {
            sender: "bob".into(),
            receiver: "alice".into(),
            content: "pong".into(),
            thread_id: Some("req-1".into()),
        }))
        .await;
    });

    let json = ok_text(
        s.send_and_wait(Parameters(SendAndWaitParams {
            sender: "alice".into(),
            receiver: "bob".into(),
            content: "ping".into(),
            thread_id: "req-1".into(),
            timeout_seconds: 5,
        }))
        .await,
    );
    let msg: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(msg["content"], "pong");
    assert_eq!(msg["thread_id"], "req-1");
}

#[tokio::test]
async fn us2_timeout_when_no_reply() {
    let s = server(test_pool().await);

    let msg = err_text(
        s.send_and_wait(Parameters(SendAndWaitParams {
            sender: "alice".into(),
            receiver: "bob".into(),
            content: "ping".into(),
            thread_id: "req-timeout".into(),
            timeout_seconds: 1,
        }))
        .await,
    );
    assert!(msg.contains("Timeout"), "expected timeout error: {msg}");
    assert!(msg.contains("req-timeout"), "expected thread_id in error: {msg}");
}

#[tokio::test]
async fn us2_mismatched_thread_id_not_returned() {
    let s = server(test_pool().await);

    // Put a reply for a different thread in alice's mailbox
    ok_text(
        s.send_message(Parameters(SendMessageParams {
            sender: "bob".into(),
            receiver: "alice".into(),
            content: "wrong reply".into(),
            thread_id: Some("other-thread".into()),
        }))
        .await,
    );

    let msg = err_text(
        s.send_and_wait(Parameters(SendAndWaitParams {
            sender: "alice".into(),
            receiver: "bob".into(),
            content: "ping".into(),
            thread_id: "req-correct".into(),
            timeout_seconds: 1,
        }))
        .await,
    );
    assert!(msg.contains("Timeout"), "wrong-thread message should not satisfy wait: {msg}");
}

#[tokio::test]
async fn us2_empty_thread_id_rejected() {
    let s = server(test_pool().await);

    let msg = err_text(
        s.send_and_wait(Parameters(SendAndWaitParams {
            sender: "alice".into(),
            receiver: "bob".into(),
            content: "ping".into(),
            thread_id: "".into(),
            timeout_seconds: 5,
        }))
        .await,
    );
    assert!(msg.contains("thread_id"), "error should mention thread_id: {msg}");
}

#[tokio::test]
async fn us2_invalid_timeout_rejected() {
    let s = server(test_pool().await);

    // timeout_seconds = 0
    let msg = err_text(
        s.send_and_wait(Parameters(SendAndWaitParams {
            sender: "alice".into(),
            receiver: "bob".into(),
            content: "ping".into(),
            thread_id: "t".into(),
            timeout_seconds: 0,
        }))
        .await,
    );
    assert!(msg.contains("timeout_seconds"), "error should mention timeout_seconds: {msg}");

    // timeout_seconds > 300
    let msg2 = err_text(
        s.send_and_wait(Parameters(SendAndWaitParams {
            sender: "alice".into(),
            receiver: "bob".into(),
            content: "ping".into(),
            thread_id: "t".into(),
            timeout_seconds: 301,
        }))
        .await,
    );
    assert!(msg2.contains("timeout_seconds"), "error should mention timeout_seconds: {msg2}");
}

// ─── US3 + US4: Agent Registration & Discovery ───────────────────────────────

#[tokio::test]
async fn us3_register_and_list_agent() {
    let s = server(test_pool().await);

    let msg = ok_text(
        s.register_agent(Parameters(RegisterAgentParams {
            name: "alice".into(),
            capabilities: vec!["summarize".into(), "search".into()],
        }))
        .await,
    );
    assert!(msg.contains("alice"), "response should mention agent name: {msg}");
    assert!(msg.contains("2"), "response should mention capability count: {msg}");

    let json = ok_text(s.list_agents().await);
    let agents: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
    assert_eq!(agents.len(), 1);
    assert_eq!(agents[0]["name"], "alice");
    let caps = agents[0]["capabilities"].as_array().unwrap();
    assert_eq!(caps.len(), 2);
}

#[tokio::test]
async fn us3_re_register_updates_capabilities() {
    let s = server(test_pool().await);

    ok_text(
        s.register_agent(Parameters(RegisterAgentParams {
            name: "alice".into(),
            capabilities: vec!["summarize".into(), "search".into()],
        }))
        .await,
    );
    ok_text(
        s.register_agent(Parameters(RegisterAgentParams {
            name: "alice".into(),
            capabilities: vec!["search".into()],
        }))
        .await,
    );

    let json = ok_text(s.list_agents().await);
    let agents: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
    // Only one Alice entry
    assert_eq!(agents.len(), 1);
    let caps = agents[0]["capabilities"].as_array().unwrap();
    assert_eq!(caps.len(), 1);
    assert_eq!(caps[0], "search");
}

#[tokio::test]
async fn us3_empty_name_rejected() {
    let s = server(test_pool().await);

    let msg = err_text(
        s.register_agent(Parameters(RegisterAgentParams {
            name: "".into(),
            capabilities: vec![],
        }))
        .await,
    );
    assert!(msg.contains("name"), "error should mention name: {msg}");
}

#[tokio::test]
async fn us3_empty_capabilities_accepted() {
    let s = server(test_pool().await);

    let msg = ok_text(
        s.register_agent(Parameters(RegisterAgentParams {
            name: "bot".into(),
            capabilities: vec![],
        }))
        .await,
    );
    assert!(msg.contains("bot"), "response should mention agent name: {msg}");
}

#[tokio::test]
async fn us4_list_agents_empty_when_none_registered() {
    let s = server(test_pool().await);

    let json = ok_text(s.list_agents().await);
    let agents: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
    assert!(agents.is_empty());
}

// ─── US5: Broadcast Messaging ─────────────────────────────────────────────────

#[tokio::test]
async fn us5_broadcast_reaches_all_non_sender_agents() {
    let s = server(test_pool().await);

    for name in ["alice", "bob", "carol"] {
        ok_text(
            s.register_agent(Parameters(RegisterAgentParams {
                name: name.into(),
                capabilities: vec![],
            }))
            .await,
        );
    }

    let msg = ok_text(
        s.broadcast(Parameters(BroadcastParams {
            sender: "alice".into(),
            content: "hello everyone".into(),
        }))
        .await,
    );
    assert!(msg.contains("2"), "should broadcast to 2 agents: {msg}");

    // Bob and Carol should have the message
    for recipient in ["bob", "carol"] {
        let json = ok_text(
            s.wait_for_message(Parameters(ReceiveMessagesParams {
                receiver: recipient.into(),
                thread_id: None,
            }))
            .await,
        );
        let msgs: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
        assert_eq!(msgs.len(), 1, "{recipient} should have 1 message");
        assert_eq!(msgs[0]["content"], "hello everyone");
    }
}

#[tokio::test]
async fn us5_sender_does_not_receive_own_broadcast() {
    let s = server(test_pool().await);

    ok_text(
        s.register_agent(Parameters(RegisterAgentParams {
            name: "alice".into(),
            capabilities: vec![],
        }))
        .await,
    );

    ok_text(
        s.broadcast(Parameters(BroadcastParams {
            sender: "alice".into(),
            content: "self-broadcast".into(),
        }))
        .await,
    );

    let json = ok_text(
        s.wait_for_message(Parameters(ReceiveMessagesParams {
            receiver: "alice".into(),
            thread_id: None,
        }))
        .await,
    );
    let msgs: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
    assert!(msgs.is_empty(), "sender should not receive own broadcast");
}

#[tokio::test]
async fn us5_zero_recipients_when_no_agents() {
    let s = server(test_pool().await);

    let msg = ok_text(
        s.broadcast(Parameters(BroadcastParams {
            sender: "alice".into(),
            content: "hello".into(),
        }))
        .await,
    );
    assert!(msg.contains("0"), "should report 0 recipients: {msg}");
}

#[tokio::test]
async fn us5_zero_recipients_when_only_sender_registered() {
    let s = server(test_pool().await);

    ok_text(
        s.register_agent(Parameters(RegisterAgentParams {
            name: "alice".into(),
            capabilities: vec![],
        }))
        .await,
    );

    let msg = ok_text(
        s.broadcast(Parameters(BroadcastParams {
            sender: "alice".into(),
            content: "hello".into(),
        }))
        .await,
    );
    assert!(msg.contains("0"), "only sender registered, should be 0 recipients: {msg}");
}

#[tokio::test]
async fn us5_empty_sender_rejected() {
    let s = server(test_pool().await);

    let msg = err_text(
        s.broadcast(Parameters(BroadcastParams {
            sender: "".into(),
            content: "hello".into(),
        }))
        .await,
    );
    assert!(msg.contains("sender"), "error should mention sender: {msg}");
}

#[tokio::test]
async fn us5_empty_content_rejected() {
    let s = server(test_pool().await);

    let msg = err_text(
        s.broadcast(Parameters(BroadcastParams {
            sender: "alice".into(),
            content: "".into(),
        }))
        .await,
    );
    assert!(msg.contains("content"), "error should mention content: {msg}");
}

// ─── 004: Mark Messages as Read — US1 ────────────────────────────────────────

/// US1 AC1: after receive_messages, the message row still exists with read = 1.
#[tokio::test]
async fn us1_read_message_marked_not_deleted() {
    let pool = test_pool().await;
    let s = server(pool.clone());

    ok_text(
        s.send_message(Parameters(SendMessageParams {
            sender: "alice".into(),
            receiver: "bob".into(),
            content: "hello".into(),
            thread_id: None,
        }))
        .await,
    );

    let json = ok_text(
        s.wait_for_message(Parameters(ReceiveMessagesParams {
            receiver: "bob".into(),
            thread_id: None,
        }))
        .await,
    );
    let msgs: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
    assert_eq!(msgs.len(), 1, "receive_messages should return the message");

    // Verify the row still exists in the DB with read = 1
    let row = sqlx::query!("SELECT read FROM messages WHERE receiver = 'bob'")
        .fetch_one(&pool)
        .await
        .expect("row should still exist after receive");
    assert_eq!(row.read, 1, "message should be marked read = 1");
}

/// US1 AC3: a message that has not been received has read = 0.
#[tokio::test]
async fn us1_unread_message_status() {
    let pool = test_pool().await;
    let s = server(pool.clone());

    ok_text(
        s.send_message(Parameters(SendMessageParams {
            sender: "alice".into(),
            receiver: "bob".into(),
            content: "not yet read".into(),
            thread_id: None,
        }))
        .await,
    );

    // Do NOT call receive_messages — row must still have read = 0
    let row = sqlx::query!("SELECT read FROM messages WHERE receiver = 'bob'")
        .fetch_one(&pool)
        .await
        .expect("row must exist");
    assert_eq!(row.read, 0, "unread message should have read = 0");
}

/// US1 AC2: after receive_messages, get_history shows the message with read = true.
#[tokio::test]
async fn us1_read_status_visible_in_history() {
    let pool = test_pool().await;
    let s = server(pool.clone());

    ok_text(
        s.send_message(Parameters(SendMessageParams {
            sender: "alice".into(),
            receiver: "bob".into(),
            content: "hello".into(),
            thread_id: None,
        }))
        .await,
    );

    ok_text(
        s.wait_for_message(Parameters(ReceiveMessagesParams {
            receiver: "bob".into(),
            thread_id: None,
        }))
        .await,
    );

    let json = ok_text(
        s.get_history(Parameters(GetHistoryParams {
            agent: "bob".into(),
        }))
        .await,
    );
    let entries: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["read"], true, "history entry should show read = true");
}

// ─── 004: Mark Messages as Read — US2 ────────────────────────────────────────

/// US2 AC1: get_history returns all messages (read and unread) in sent_at ASC order.
#[tokio::test]
async fn us2_get_history_all_messages_for_agent() {
    let pool = test_pool().await;
    let s = server(pool.clone());

    // Send two messages; receive one so it becomes read
    ok_text(
        s.send_message(Parameters(SendMessageParams {
            sender: "alice".into(),
            receiver: "bob".into(),
            content: "first".into(),
            thread_id: None,
        }))
        .await,
    );
    ok_text(
        s.send_message(Parameters(SendMessageParams {
            sender: "alice".into(),
            receiver: "bob".into(),
            content: "second".into(),
            thread_id: None,
        }))
        .await,
    );

    // Receive all — both become read
    ok_text(
        s.wait_for_message(Parameters(ReceiveMessagesParams {
            receiver: "bob".into(),
            thread_id: None,
        }))
        .await,
    );

    // Send a third that bob never reads
    ok_text(
        s.send_message(Parameters(SendMessageParams {
            sender: "alice".into(),
            receiver: "bob".into(),
            content: "third (unread)".into(),
            thread_id: None,
        }))
        .await,
    );

    let json = ok_text(
        s.get_history(Parameters(GetHistoryParams {
            agent: "bob".into(),
        }))
        .await,
    );
    let entries: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
    assert_eq!(entries.len(), 3, "all 3 messages should appear in history");
    assert_eq!(entries[0]["read"], true);
    assert_eq!(entries[1]["read"], true);
    assert_eq!(entries[2]["read"], false);
}

/// US2 AC2: get_history only returns messages for the requested agent.
#[tokio::test]
async fn us2_get_history_scoped_to_agent() {
    let pool = test_pool().await;
    let s = server(pool.clone());

    ok_text(
        s.send_message(Parameters(SendMessageParams {
            sender: "alice".into(),
            receiver: "bob".into(),
            content: "for bob".into(),
            thread_id: None,
        }))
        .await,
    );
    ok_text(
        s.send_message(Parameters(SendMessageParams {
            sender: "alice".into(),
            receiver: "carol".into(),
            content: "for carol".into(),
            thread_id: None,
        }))
        .await,
    );

    let json = ok_text(
        s.get_history(Parameters(GetHistoryParams {
            agent: "bob".into(),
        }))
        .await,
    );
    let entries: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
    assert_eq!(entries.len(), 1, "only bob's messages should appear");
    assert_eq!(entries[0]["content"], "for bob");
}

/// US2 AC3: get_history returns an empty list for an agent with no messages.
#[tokio::test]
async fn us2_get_history_empty_for_unknown_agent() {
    let pool = test_pool().await;
    let s = server(pool.clone());

    let json = ok_text(
        s.get_history(Parameters(GetHistoryParams {
            agent: "nobody".into(),
        }))
        .await,
    );
    let entries: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
    assert!(entries.is_empty(), "unknown agent should get empty history");
}
