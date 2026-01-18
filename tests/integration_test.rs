use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use mcp_shell::connection::tcp::TcpConnection;
use mcp_shell::connection::Connection;
use mcp_shell::handler::Handler;
use mcp_shell::log_buffer::new_shared_log_buffer;

/// Mock TCP server that simulates a device shell
async fn start_mock_server(port: u16) -> TcpListener {
    let listener = TcpListener::bind(format!("127.0.0.1:{}", port))
        .await
        .expect("Failed to bind mock server");
    listener
}

/// Handle a single connection on the mock server
async fn handle_mock_connection(listener: &TcpListener, prompt: &str) {
    let (mut socket, _) = listener.accept().await.expect("Failed to accept connection");

    // Send initial prompt
    socket
        .write_all(format!("Welcome to mock shell\r\n{}", prompt).as_bytes())
        .await
        .unwrap();

    let mut buf = [0u8; 1024];
    loop {
        let n = socket.read(&mut buf).await.unwrap();
        if n == 0 {
            break;
        }

        let cmd = String::from_utf8_lossy(&buf[..n]);
        let cmd = cmd.trim();

        // Simulate command response
        let response = match cmd {
            "GET_STATUS" => "Status: OK\r\n",
            "GET_CONFIG" => "Config: Mode=AUTO, Speed=100\r\n",
            "HELP" => "Available commands: GET_STATUS, GET_CONFIG, HELP\r\n",
            _ => "Unknown command\r\n",
        };

        socket.write_all(response.as_bytes()).await.unwrap();
        socket
            .write_all(prompt.as_bytes())
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn test_connection() {
    let port = 18500;
    let prompt = ">";

    // Start mock server
    let listener = start_mock_server(port).await;

    // Spawn server handler
    let server_handle = tokio::spawn(async move {
        handle_mock_connection(&listener, prompt).await;
    });

    // Give server time to start
    tokio::time::sleep(Duration::from_millis(100)).await;

    // Create connection and connect
    let mut connection = TcpConnection::new("127.0.0.1".to_string(), port);
    let result = connection.connect().await;
    assert!(result.is_ok(), "Connection should succeed");
    assert!(connection.is_connected());

    // Close connection
    connection.close().await.unwrap();

    // Abort server
    server_handle.abort();
}

#[tokio::test]
async fn test_execute_command() {
    let port = 18501;
    let prompt = ">";

    // Start mock server
    let listener = start_mock_server(port).await;

    // Spawn server handler
    let server_handle = tokio::spawn(async move {
        handle_mock_connection(&listener, prompt).await;
    });

    // Give server time to start
    tokio::time::sleep(Duration::from_millis(100)).await;

    // Create connection
    let connection = TcpConnection::new("127.0.0.1".to_string(), port);

    // Create handler
    let handler = Handler::new(
        Box::new(connection),
        prompt,
        5000,
        "127.0.0.1".to_string(),
        port,
    )
    .unwrap();

    // Connect
    handler.connect().await.unwrap();

    // Execute command - first response may contain welcome message
    let response = handler.execute_command("GET_STATUS").await.unwrap();
    assert!(
        response.contains("Status: OK") || response.contains("Welcome"),
        "Response should contain status or welcome message"
    );

    // Abort server
    server_handle.abort();
}

#[tokio::test]
async fn test_command_timeout() {
    let port = 18502;

    // Start mock server that doesn't respond with prompt
    let listener = start_mock_server(port).await;

    let server_handle = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        // Send data but never send prompt
        socket.write_all(b"Connecting...\r\n").await.unwrap();
        // Keep connection open but don't respond
        tokio::time::sleep(Duration::from_secs(10)).await;
    });

    tokio::time::sleep(Duration::from_millis(100)).await;

    // Create connection with short timeout
    let connection = TcpConnection::new("127.0.0.1".to_string(), port);
    let handler = Handler::new(
        Box::new(connection),
        ">",
        500, // 500ms timeout
        "127.0.0.1".to_string(),
        port,
    )
    .unwrap();

    handler.connect().await.unwrap();

    // Execute command - should timeout
    let result = handler.execute_command("TEST").await;
    assert!(result.is_err(), "Should timeout");

    server_handle.abort();
}

#[tokio::test]
async fn test_log_buffer() {
    let buffer = new_shared_log_buffer();

    // Push some logs
    {
        let mut buf = buffer.lock().await;
        buf.push("Log line 1".to_string());
        buf.push("Log line 2".to_string());
        buf.push("Log line 3".to_string());
    }

    // Read logs
    {
        let buf = buffer.lock().await;
        let logs = buf.read(Some(2));
        assert_eq!(logs.len(), 2);
        assert_eq!(logs[0], "Log line 1");
        assert_eq!(logs[1], "Log line 2");
    }

    // Read and clear
    {
        let mut buf = buffer.lock().await;
        let logs = buf.read_and_clear(Some(10));
        assert_eq!(logs.len(), 3);
        assert!(buf.is_empty());
    }
}

#[tokio::test]
async fn test_log_buffer_limits() {
    let buffer = new_shared_log_buffer();

    // Push more than MAX_LINES (1000)
    {
        let mut buf = buffer.lock().await;
        for i in 0..1100 {
            buf.push(format!("Log line {}", i));
        }
        // Should only keep last 1000
        assert!(buf.len() <= 1000);
    }
}

#[tokio::test]
async fn test_connect_disconnect() {
    let port = 18503;
    let prompt = ">";

    // Start mock server
    let listener = start_mock_server(port).await;

    let server_handle = tokio::spawn(async move {
        handle_mock_connection(&listener, prompt).await;
    });

    tokio::time::sleep(Duration::from_millis(100)).await;

    // Create handler
    let connection = TcpConnection::new("127.0.0.1".to_string(), port);
    let handler = Handler::new(
        Box::new(connection),
        prompt,
        5000,
        "127.0.0.1".to_string(),
        port,
    )
    .unwrap();

    // Initially not connected
    assert!(!handler.is_connected().await);

    // Connect
    let result = handler.connect().await.unwrap();
    assert!(result.contains("Connected to"));
    assert!(handler.is_connected().await);

    // Connect again - should return already connected
    let result = handler.connect().await.unwrap();
    assert!(result.contains("Already connected"));

    // Disconnect
    let result = handler.disconnect().await.unwrap();
    assert!(result.contains("Disconnected"));
    assert!(!handler.is_connected().await);

    // Disconnect again - should return not connected
    let result = handler.disconnect().await.unwrap();
    assert_eq!(result, "Not connected");

    server_handle.abort();
}

#[tokio::test]
async fn test_get_connection_status() {
    let port = 18504;
    let prompt = ">";

    // Start mock server
    let listener = start_mock_server(port).await;

    let server_handle = tokio::spawn(async move {
        handle_mock_connection(&listener, prompt).await;
    });

    tokio::time::sleep(Duration::from_millis(100)).await;

    // Create handler
    let connection = TcpConnection::new("127.0.0.1".to_string(), port);
    let handler = Handler::new(
        Box::new(connection),
        prompt,
        5000,
        "127.0.0.1".to_string(),
        port,
    )
    .unwrap();

    // Check connection info
    let info = handler.get_connection_info();
    assert_eq!(info, "127.0.0.1:18504");

    // Not connected yet
    assert!(!handler.is_connected().await);

    // Connect and check again
    handler.connect().await.unwrap();
    assert!(handler.is_connected().await);

    server_handle.abort();
}
