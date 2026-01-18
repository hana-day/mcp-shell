pub mod tcp;

use crate::error::ShellError;
use async_trait::async_trait;

#[async_trait]
pub trait Connection: Send + Sync {
    async fn connect(&mut self) -> Result<(), ShellError>;
    async fn send(&mut self, data: &[u8]) -> Result<(), ShellError>;
    async fn recv(&mut self, buf: &mut [u8]) -> Result<usize, ShellError>;
    async fn close(&mut self) -> Result<(), ShellError>;
    fn is_connected(&self) -> bool;
}
