#[tokio::main]
async fn main() -> anyhow::Result<()> {
    mcp_agent_hub::run().await
}
