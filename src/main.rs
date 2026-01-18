use clap::Parser;
use rmcp::transport::stdio;
use rmcp::ServiceExt;
use tokio::signal;
use tracing::{error, info};
use tracing_subscriber::EnvFilter;

use mcp_shell::config::Config;
use mcp_shell::connection::tcp::TcpConnection;
use mcp_shell::handler::Handler;
use mcp_shell::log_buffer::new_shared_log_buffer;
use mcp_shell::tools::ShellTools;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();

    let config = Config::parse();
    info!("mcp-shell starting with config: {:?}", config);

    // Create connection
    let connection = TcpConnection::new(config.host.clone(), config.port);

    // Create handler
    let handler = match Handler::new(Box::new(connection), &config.prompt, config.timeout_ms) {
        Ok(h) => h,
        Err(e) => {
            error!("Failed to create handler: {}", e);
            return;
        }
    };

    // Connect to target device
    if let Err(e) = handler.connect().await {
        error!("Failed to connect to device: {}", e);
        return;
    }
    info!("Connected to {}:{}", config.host, config.port);

    // Create log buffer
    let log_buffer = new_shared_log_buffer();

    // Create MCP server
    let shell_tools = ShellTools::new(handler, log_buffer);

    // Run MCP server with stdio transport
    info!("Starting MCP server...");
    let service = match shell_tools.serve(stdio()).await {
        Ok(s) => s,
        Err(e) => {
            error!("Failed to start MCP server: {}", e);
            return;
        }
    };

    info!("MCP server running");

    // Get cancellation token before moving service
    let cancel_token = service.cancellation_token();

    // Spawn Ctrl+C handler
    tokio::spawn(async move {
        if signal::ctrl_c().await.is_ok() {
            info!("Received Ctrl+C, shutting down...");
            cancel_token.cancel();
        }
    });

    // Wait for service to complete
    if let Err(e) = service.waiting().await {
        error!("MCP server error: {}", e);
    }

    info!("mcp-shell stopped");
}
