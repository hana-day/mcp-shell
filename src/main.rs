use clap::Parser;
use tracing::info;
use tracing_subscriber::EnvFilter;

use mcp_shell::config::Config;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let config = Config::parse();
    info!("mcp-shell starting with config: {:?}", config);

    // TODO: Initialize MCP server
    // TODO: Connect to target device
    // TODO: Run MCP server
}
