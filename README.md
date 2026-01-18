# mcp-shell

A Model Context Protocol (MCP) server that enables AI to interact with embedded device shells over TCP connections.

- **Direct shell access** - Send commands and receive responses from device CLI
- **Explicit connection control** - AI manages connection lifecycle via `connect`/`disconnect` tools
- **Prompt detection** - Configurable regex-based prompt detection for reliable command completion

## Requirements

- Rust 1.70 or later
- Target device with TCP-accessible shell interface

## Installation

```bash
cargo install --path .
```

## Configuration

### Claude Desktop

Add the following to your Claude Desktop configuration:

```json
{
  "mcpServers": {
    "mcp-shell": {
      "command": "mcp-shell",
      "env": {
        "MCP_SHELL_HOST": "192.168.1.10",
        "MCP_SHELL_PORT": "8500",
        "MCP_SHELL_PROMPT": ">",
        "MCP_SHELL_TIMEOUT": "5000"
      }
    }
  }
}
```

### VS Code with Claude Code

```json
{
  "mcpServers": {
    "mcp-shell": {
      "command": "mcp-shell",
      "args": ["--host", "192.168.1.10", "--port", "8500"]
    }
  }
}
```

### Command Line Options

```
--host <HOST>        Target host address [env: MCP_SHELL_HOST] [default: localhost]
--port <PORT>        Target port number [env: MCP_SHELL_PORT] [default: 8500]
--prompt <PROMPT>    Shell prompt pattern (regex) [env: MCP_SHELL_PROMPT] [default: >]
--timeout-ms <MS>    Command timeout in milliseconds [env: MCP_SHELL_TIMEOUT] [default: 5000]
```

## Tools

### Connection Management

- **connect** - Connect to the device using configured host and port
- **disconnect** - Disconnect from the device
- **get_connection_status** - Check current connection state

### Command Execution

- **execute_command** - Send a command to the device shell and return the response

## Example Usage

Once configured, the AI can interact with your device:

1. AI calls `connect` to establish connection
2. AI calls `execute_command` with commands like `GET_STATUS`, `GET_CONFIG`
3. AI receives response and can analyze/act on it
4. AI calls `disconnect` when done

## Development

```bash
# Build
cargo build

# Run tests
cargo test

# Run with debug logging
RUST_LOG=debug cargo run -- --host localhost --port 8500
```

## License

MIT
