use std::sync::Arc;

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, Content, ServerCapabilities, ServerInfo};
use rmcp::{tool, tool_handler, tool_router, ErrorData as McpError, ServerHandler};
use schemars::JsonSchema;
use serde::Deserialize;
use tokio::sync::Mutex;

use crate::handler::Handler;

#[derive(Clone)]
pub struct ShellTools {
    handler: Arc<Mutex<Handler>>,
    tool_router: ToolRouter<Self>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ExecuteCommandParams {
    /// The command to execute on the device shell
    pub command: String,
}

impl ShellTools {
    pub fn new(handler: Handler) -> Self {
        Self {
            handler: Arc::new(Mutex::new(handler)),
            tool_router: Self::tool_router(),
        }
    }

    pub fn tool_router_ref(&self) -> &ToolRouter<Self> {
        &self.tool_router
    }
}

#[tool_router(router = tool_router)]
impl ShellTools {
    #[tool(description = "Connect to the device. Uses the host and port specified in CLI arguments.")]
    async fn connect(&self) -> Result<CallToolResult, McpError> {
        let handler = self.handler.lock().await;

        match handler.connect().await {
            Ok(msg) => Ok(CallToolResult::success(vec![Content::text(msg)])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(description = "Disconnect from the device.")]
    async fn disconnect(&self) -> Result<CallToolResult, McpError> {
        let handler = self.handler.lock().await;

        match handler.disconnect().await {
            Ok(msg) => Ok(CallToolResult::success(vec![Content::text(msg)])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(description = "Get the current connection status.")]
    async fn get_connection_status(&self) -> Result<CallToolResult, McpError> {
        let handler = self.handler.lock().await;

        let status = if handler.is_connected().await {
            format!("Connected to {}", handler.get_connection_info())
        } else {
            "Not connected".to_string()
        };

        Ok(CallToolResult::success(vec![Content::text(status)]))
    }

    #[tool(description = "Execute a command on the device shell and return the response")]
    async fn execute_command(
        &self,
        params: Parameters<ExecuteCommandParams>,
    ) -> Result<CallToolResult, McpError> {
        let handler = self.handler.lock().await;

        match handler.execute_command(&params.0.command).await {
            Ok(response) => Ok(CallToolResult::success(vec![Content::text(response)])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }
}

#[tool_handler]
impl ServerHandler for ShellTools {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            instructions: Some("MCP server for embedded device shell access. Use connect to establish connection, execute_command to send commands and read_event_logs to get background logs.".into()),
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            ..Default::default()
        }
    }
}
