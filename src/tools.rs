use std::sync::Arc;

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, Content, ServerCapabilities, ServerInfo};
use rmcp::{tool, tool_handler, tool_router, ErrorData as McpError, ServerHandler};
use schemars::JsonSchema;
use serde::Deserialize;
use tokio::sync::Mutex;

use crate::handler::Handler;
use crate::log_buffer::SharedLogBuffer;

#[derive(Clone)]
pub struct ShellTools {
    handler: Arc<Mutex<Handler>>,
    log_buffer: SharedLogBuffer,
    tool_router: ToolRouter<Self>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ExecuteCommandParams {
    /// The command to execute on the device shell
    pub command: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReadEventLogsParams {
    /// Maximum number of lines to retrieve (default: 20)
    #[serde(default)]
    pub max_lines: Option<usize>,
    /// Clear buffer after reading (default: false)
    #[serde(default)]
    pub clear_after_read: Option<bool>,
}

impl ShellTools {
    pub fn new(handler: Handler, log_buffer: SharedLogBuffer) -> Self {
        Self {
            handler: Arc::new(Mutex::new(handler)),
            log_buffer,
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

    #[tool(description = "Read event logs from the background buffer")]
    async fn read_event_logs(
        &self,
        params: Parameters<ReadEventLogsParams>,
    ) -> Result<CallToolResult, McpError> {
        let mut buffer = self.log_buffer.lock().await;

        let logs = if params.0.clear_after_read.unwrap_or(false) {
            buffer.read_and_clear(params.0.max_lines)
        } else {
            buffer.read(params.0.max_lines)
        };

        let output = if logs.is_empty() {
            "No logs available".to_string()
        } else {
            logs.join("\n")
        };

        Ok(CallToolResult::success(vec![Content::text(output)]))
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
