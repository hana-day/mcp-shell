use async_trait::async_trait;
use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::error::ShellError;
use super::Connection;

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
}

#[async_trait]
impl Connection for TcpConnection {
    async fn connect(&mut self) -> Result<(), ShellError> {
        let addr = format!("{}:{}", self.host, self.port);
        let stream = TcpStream::connect(&addr)
            .await
            .map_err(|e| ShellError::Connection(e.to_string()))?;
        self.stream = Some(stream);
        Ok(())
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
