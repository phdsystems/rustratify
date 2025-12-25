//! Terminal events for streaming output
//!
//! Events emitted by providers and consumed through the API.

use crate::models::{SessionId, TerminalSize};
use serde::{Deserialize, Serialize};

/// Events emitted by terminal sessions
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TerminalEvent {
    /// Output data from the terminal
    Output(OutputEvent),
    /// Terminal was resized
    Resized(ResizedEvent),
    /// Session has exited
    Exited(ExitedEvent),
    /// Error occurred
    Error(ErrorEvent),
}

/// Output data from the terminal
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputEvent {
    /// Session that produced the output
    pub session_id: SessionId,
    /// Output data (may contain ANSI escape codes)
    #[serde(with = "serde_bytes_base64")]
    pub data: Vec<u8>,
}

impl OutputEvent {
    pub fn new(session_id: SessionId, data: Vec<u8>) -> Self {
        Self { session_id, data }
    }
}

/// Terminal resize event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResizedEvent {
    /// Session that was resized
    pub session_id: SessionId,
    /// New terminal size
    pub size: TerminalSize,
}

impl ResizedEvent {
    pub fn new(session_id: SessionId, size: TerminalSize) -> Self {
        Self { session_id, size }
    }
}

/// Session exit event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExitedEvent {
    /// Session that exited
    pub session_id: SessionId,
    /// Exit code (if available)
    pub exit_code: Option<i32>,
}

impl ExitedEvent {
    pub fn new(session_id: SessionId, exit_code: Option<i32>) -> Self {
        Self {
            session_id,
            exit_code,
        }
    }
}

/// Error event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorEvent {
    /// Session that encountered the error
    pub session_id: SessionId,
    /// Error message
    pub message: String,
}

impl ErrorEvent {
    pub fn new(session_id: SessionId, message: impl Into<String>) -> Self {
        Self {
            session_id,
            message: message.into(),
        }
    }
}

// Helper module for serializing bytes as base64
mod serde_bytes_base64 {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        // For JSON, use base64; for other formats, use raw bytes
        if serializer.is_human_readable() {
            use serde::Serialize;
            base64_encode(bytes).serialize(serializer)
        } else {
            serializer.serialize_bytes(bytes)
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec<u8>, D::Error>
    where
        D: Deserializer<'de>,
    {
        if deserializer.is_human_readable() {
            let s = String::deserialize(deserializer)?;
            base64_decode(&s).map_err(serde::de::Error::custom)
        } else {
            Vec::<u8>::deserialize(deserializer)
        }
    }

    fn base64_encode(bytes: &[u8]) -> String {
        use std::io::Write;
        let mut buf = Vec::with_capacity(bytes.len() * 4 / 3 + 4);
        {
            let mut encoder =
                super::base64_writer::Base64Encoder::new(&mut buf, super::base64_writer::Base64Config::STANDARD);
            encoder.write_all(bytes).unwrap();
        }
        String::from_utf8(buf).unwrap()
    }

    fn base64_decode(s: &str) -> Result<Vec<u8>, String> {
        // Simple base64 decode
        let mut result = Vec::with_capacity(s.len() * 3 / 4);
        let chars: Vec<u8> = s.bytes().filter(|&c| c != b'\n' && c != b'\r').collect();

        for chunk in chars.chunks(4) {
            let mut buf = [0u8; 4];
            let mut valid = 0;

            for (i, &c) in chunk.iter().enumerate() {
                buf[i] = match c {
                    b'A'..=b'Z' => c - b'A',
                    b'a'..=b'z' => c - b'a' + 26,
                    b'0'..=b'9' => c - b'0' + 52,
                    b'+' => 62,
                    b'/' => 63,
                    b'=' => 0,
                    _ => return Err(format!("invalid base64 character: {}", c as char)),
                };
                if c != b'=' {
                    valid = i + 1;
                }
            }

            if valid > 1 {
                result.push((buf[0] << 2) | (buf[1] >> 4));
            }
            if valid > 2 {
                result.push((buf[1] << 4) | (buf[2] >> 2));
            }
            if valid > 3 {
                result.push((buf[2] << 6) | buf[3]);
            }
        }

        Ok(result)
    }
}

// Simple base64 encoder
mod base64_writer {
    use std::io::{Result, Write};

    pub struct Base64Config;
    impl Base64Config {
        pub const STANDARD: Self = Self;
    }

    const ALPHABET: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    pub struct Base64Encoder<'a, W: Write> {
        writer: &'a mut W,
        buffer: [u8; 3],
        buffer_len: usize,
    }

    impl<'a, W: Write> Base64Encoder<'a, W> {
        pub fn new(writer: &'a mut W, _config: Base64Config) -> Self {
            Self {
                writer,
                buffer: [0; 3],
                buffer_len: 0,
            }
        }

        fn flush_buffer(&mut self) -> Result<()> {
            if self.buffer_len == 0 {
                return Ok(());
            }

            let b = &self.buffer;
            let mut output = [b'='; 4];

            output[0] = ALPHABET[(b[0] >> 2) as usize];
            output[1] = ALPHABET[((b[0] & 0x03) << 4 | b[1] >> 4) as usize];

            if self.buffer_len > 1 {
                output[2] = ALPHABET[((b[1] & 0x0f) << 2 | b[2] >> 6) as usize];
            }
            if self.buffer_len > 2 {
                output[3] = ALPHABET[(b[2] & 0x3f) as usize];
            }

            self.writer.write_all(&output)?;
            self.buffer = [0; 3];
            self.buffer_len = 0;
            Ok(())
        }
    }

    impl<W: Write> Write for Base64Encoder<'_, W> {
        fn write(&mut self, buf: &[u8]) -> Result<usize> {
            for &byte in buf {
                self.buffer[self.buffer_len] = byte;
                self.buffer_len += 1;

                if self.buffer_len == 3 {
                    self.flush_buffer()?;
                }
            }
            Ok(buf.len())
        }

        fn flush(&mut self) -> Result<()> {
            self.flush_buffer()?;
            self.writer.flush()
        }
    }

    impl<W: Write> Drop for Base64Encoder<'_, W> {
        fn drop(&mut self) {
            let _ = self.flush_buffer();
        }
    }
}
