use std::sync::Arc;
use std::time::Duration;

use regex::Regex;
use tokio::sync::Mutex;
use tokio::time::timeout;
use tracing::{debug, warn};

use crate::connection::Connection;
use crate::error::ShellError;

pub struct Handler {
    connection: Arc<Mutex<Box<dyn Connection>>>,
    prompt_regex: Regex,
    timeout_ms: u64,
    host: String,
    port: u16,
}

impl Handler {
    pub fn new(
        connection: Box<dyn Connection>,
        prompt_pattern: &str,
        timeout_ms: u64,
        host: String,
        port: u16,
    ) -> Result<Self, ShellError> {
        let prompt_regex = Regex::new(prompt_pattern)
            .map_err(|e| ShellError::Connection(format!("Invalid prompt pattern: {}", e)))?;

        Ok(Self {
            connection: Arc::new(Mutex::new(connection)),
            prompt_regex,
            timeout_ms,
            host,
            port,
        })
    }

    pub async fn connect(&self) -> Result<String, ShellError> {
        let mut conn = self.connection.lock().await;
        if conn.is_connected() {
            return Ok(format!("Already connected to {}:{}", self.host, self.port));
        }
        conn.connect().await?;
        Ok(format!("Connected to {}:{}", self.host, self.port))
    }

    pub async fn disconnect(&self) -> Result<String, ShellError> {
        let mut conn = self.connection.lock().await;
        if !conn.is_connected() {
            return Ok("Not connected".to_string());
        }
        conn.close().await?;
        Ok(format!("Disconnected from {}:{}", self.host, self.port))
    }

    pub fn get_connection_info(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }

    pub async fn is_connected(&self) -> bool {
        let conn = self.connection.lock().await;
        conn.is_connected()
    }

    pub async fn execute_command(&self, command: &str) -> Result<String, ShellError> {
        let mut conn = self.connection.lock().await;

        // Send command with newline
        let cmd_with_newline = format!("{}\r\n", command);
        conn.send(cmd_with_newline.as_bytes()).await?;
        debug!("Command sent: {}", command);

        // Receive response until prompt is detected
        let mut response = String::new();
        let mut buf = [0u8; 4096];

        let result = timeout(Duration::from_millis(self.timeout_ms), async {
            loop {
                let n = conn.recv(&mut buf).await?;
                if n == 0 {
                    return Err(ShellError::Connection("Connection closed".to_string()));
                }

                let chunk = String::from_utf8_lossy(&buf[..n]);
                response.push_str(&chunk);
                debug!("Received chunk: {:?}", chunk);

                // Check if prompt is detected
                if self.prompt_regex.is_match(&response) {
                    break;
                }
            }
            Ok::<_, ShellError>(())
        })
        .await;

        match result {
            Ok(Ok(())) => {
                debug!("Response complete: {:?}", response);
                Ok(response)
            }
            Ok(Err(e)) => Err(e),
            Err(_) => {
                warn!("Command timeout after {}ms", self.timeout_ms);
                Err(ShellError::Timeout(self.timeout_ms))
            }
        }
    }

    pub fn connection(&self) -> Arc<Mutex<Box<dyn Connection>>> {
        self.connection.clone()
    }
}
