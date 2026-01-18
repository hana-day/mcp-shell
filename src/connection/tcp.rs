use std::time::Duration;

use async_trait::async_trait;
use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tracing::{info, warn};

use crate::error::ShellError;
use super::Connection;

const MAX_RETRIES: u32 = 3;
const RETRY_INTERVAL_SECS: u64 = 5;

pub struct TcpConnection {
    host: String,
    port: u16,
    stream: Option<TcpStream>,
}

impl TcpConnection {
    pub fn new(host: String, port: u16) -> Self {
        Self {
            host,
            port,
            stream: None,
        }
    }

    async fn try_connect(&mut self) -> Result<(), ShellError> {
        let addr = format!("{}:{}", self.host, self.port);
        let stream = TcpStream::connect(&addr)
            .await
            .map_err(|e| ShellError::Connection(e.to_string()))?;
        self.stream = Some(stream);
        Ok(())
    }
}

#[async_trait]
impl Connection for TcpConnection {
    async fn connect(&mut self) -> Result<(), ShellError> {
        for attempt in 1..=MAX_RETRIES {
            match self.try_connect().await {
                Ok(()) => {
                    info!("Connected to {}:{}", self.host, self.port);
                    return Ok(());
                }
                Err(e) => {
                    if attempt < MAX_RETRIES {
                        warn!(
                            "Connection attempt {} failed: {}. Retrying in {}s...",
                            attempt, e, RETRY_INTERVAL_SECS
                        );
                        tokio::time::sleep(Duration::from_secs(RETRY_INTERVAL_SECS)).await;
                    } else {
                        return Err(ShellError::Connection(format!(
                            "Failed to connect after {} attempts: {}",
                            MAX_RETRIES, e
                        )));
                    }
                }
            }
        }
        unreachable!()
    }

    async fn send(&mut self, data: &[u8]) -> Result<(), ShellError> {
        let stream = self.stream.as_mut()
            .ok_or_else(|| ShellError::Connection("Not connected".to_string()))?;
        stream.write_all(data).await?;
        Ok(())
    }

    async fn recv(&mut self, buf: &mut [u8]) -> Result<usize, ShellError> {
        let stream = self.stream.as_mut()
            .ok_or_else(|| ShellError::Connection("Not connected".to_string()))?;
        let n = stream.read(buf).await?;
        Ok(n)
    }

    async fn close(&mut self) -> Result<(), ShellError> {
        if let Some(stream) = self.stream.take() {
            drop(stream);
        }
        Ok(())
    }

    fn is_connected(&self) -> bool {
        self.stream.is_some()
    }
}
