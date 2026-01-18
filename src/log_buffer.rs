use std::collections::VecDeque;
use std::sync::Arc;

use tokio::sync::Mutex;

const MAX_LINES: usize = 1000;
const MAX_BYTES: usize = 1024 * 1024; // 1MB

pub struct LogBuffer {
    lines: VecDeque<String>,
    total_bytes: usize,
}

impl LogBuffer {
    pub fn new() -> Self {
        Self {
            lines: VecDeque::new(),
            total_bytes: 0,
        }
    }

    pub fn push(&mut self, line: String) {
        let line_bytes = line.len();

        // Remove old lines if limits exceeded
        while (self.lines.len() >= MAX_LINES || self.total_bytes + line_bytes > MAX_BYTES)
            && !self.lines.is_empty()
        {
            if let Some(old_line) = self.lines.pop_front() {
                self.total_bytes = self.total_bytes.saturating_sub(old_line.len());
            }
        }

        self.total_bytes += line_bytes;
        self.lines.push_back(line);
    }

    pub fn read(&self, max_lines: Option<usize>) -> Vec<String> {
        let limit = max_lines.unwrap_or(20);
        self.lines.iter().take(limit).cloned().collect()
    }

    pub fn read_and_clear(&mut self, max_lines: Option<usize>) -> Vec<String> {
        let limit = max_lines.unwrap_or(20);
        let result: Vec<String> = self.lines.drain(..limit.min(self.lines.len())).collect();

        // Recalculate total bytes
        self.total_bytes = self.lines.iter().map(|l| l.len()).sum();

        result
    }

    pub fn clear(&mut self) {
        self.lines.clear();
        self.total_bytes = 0;
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }
}

impl Default for LogBuffer {
    fn default() -> Self {
        Self::new()
    }
}

pub type SharedLogBuffer = Arc<Mutex<LogBuffer>>;

pub fn new_shared_log_buffer() -> SharedLogBuffer {
    Arc::new(Mutex::new(LogBuffer::new()))
}
