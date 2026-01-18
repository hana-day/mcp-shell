use thiserror::Error;

#[derive(Error, Debug)]
pub enum ShellError {
    #[error("Connection failed: {0}")]
    Connection(String),

    #[error("Command timeout after {0}ms")]
    Timeout(u64),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
