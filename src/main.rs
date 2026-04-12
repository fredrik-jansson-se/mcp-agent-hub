#[tokio::main]
async fn main() -> anyhow::Result<()> {
    mcp_mailbox::run().await
}
