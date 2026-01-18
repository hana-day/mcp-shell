use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(name = "mcp-shell")]
#[command(about = "MCP server for embedded device shell access")]
pub struct Config {
    /// Target host address
    #[arg(long, env = "MCP_SHELL_HOST", default_value = "localhost")]
    pub host: String,

    /// Target port number
    #[arg(long, env = "MCP_SHELL_PORT", default_value = "8500")]
    pub port: u16,

    /// Shell prompt pattern (regex)
    #[arg(long, env = "MCP_SHELL_PROMPT", default_value = ">")]
    pub prompt: String,

    /// Command timeout in milliseconds
    #[arg(long, env = "MCP_SHELL_TIMEOUT", default_value = "5000")]
    pub timeout_ms: u64,
}
