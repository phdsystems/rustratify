//! Call recording support.
//!
//! Provides audio recording in WAV format.

use pbx_spi::ProviderResult;
use std::io::Write;

/// Recording state.
#[derive(Debug)]
pub struct Recording {
    id: String,
    path: String,
    sample_rate: u32,
    channels: u16,
    samples: Vec<i16>,
    start_time: std::time::Instant,
}

impl Recording {
    /// Create a new recording.
    pub fn new(id: impl Into<String>, path: impl Into<String>, sample_rate: u32) -> Self {
        Self {
            id: id.into(),
            path: path.into(),
            sample_rate,
            channels: 1,
            samples: Vec::new(),
            start_time: std::time::Instant::now(),
        }
    }

    /// Get recording ID.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Get output path.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Add samples to recording.
    pub fn add_samples(&mut self, samples: &[i16]) {
        self.samples.extend_from_slice(samples);
    }

    /// Get recording duration in seconds.
    pub fn duration_secs(&self) -> f64 {
        self.samples.len() as f64 / self.sample_rate as f64
    }

    /// Get elapsed time since start.
    pub fn elapsed(&self) -> std::time::Duration {
        self.start_time.elapsed()
    }

    /// Save recording to WAV file.
    pub fn save(&self) -> ProviderResult<()> {
        let wav_data = self.to_wav()?;
        std::fs::write(&self.path, wav_data)
            .map_err(|e| pbx_spi::ProviderError::Internal(format!("Failed to save recording: {}", e)))?;
        Ok(())
    }

    /// Convert to WAV format.
    fn to_wav(&self) -> ProviderResult<Vec<u8>> {
        let mut buffer = Vec::new();

        let write_err = |e: std::io::Error| {
            pbx_spi::ProviderError::Internal(format!("WAV encoding error: {}", e))
        };

        // RIFF header
        buffer.write_all(b"RIFF").map_err(write_err)?;
        let file_size = 36 + self.samples.len() * 2;
        buffer.write_all(&(file_size as u32).to_le_bytes()).map_err(write_err)?;
        buffer.write_all(b"WAVE").map_err(write_err)?;

        // Format chunk
        buffer.write_all(b"fmt ").map_err(write_err)?;
        buffer.write_all(&16u32.to_le_bytes()).map_err(write_err)?; // Chunk size
        buffer.write_all(&1u16.to_le_bytes()).map_err(write_err)?; // Audio format (PCM)
        buffer.write_all(&self.channels.to_le_bytes()).map_err(write_err)?;
        buffer.write_all(&self.sample_rate.to_le_bytes()).map_err(write_err)?;
        let byte_rate = self.sample_rate * self.channels as u32 * 2;
        buffer.write_all(&byte_rate.to_le_bytes()).map_err(write_err)?;
        let block_align = self.channels * 2;
        buffer.write_all(&block_align.to_le_bytes()).map_err(write_err)?;
        buffer.write_all(&16u16.to_le_bytes()).map_err(write_err)?; // Bits per sample

        // Data chunk
        buffer.write_all(b"data").map_err(write_err)?;
        let data_size = self.samples.len() * 2;
        buffer.write_all(&(data_size as u32).to_le_bytes()).map_err(write_err)?;
        for sample in &self.samples {
            buffer.write_all(&sample.to_le_bytes()).map_err(write_err)?;
        }

        Ok(buffer)
    }
}

/// Recording manager for handling multiple recordings.
#[derive(Debug, Default)]
pub struct RecordingManager {
    recordings: std::collections::HashMap<String, Recording>,
    output_dir: Option<String>,
}

impl RecordingManager {
    /// Create a new recording manager.
    pub fn new() -> Self {
        Self {
            recordings: std::collections::HashMap::new(),
            output_dir: None,
        }
    }

    /// Set output directory.
    pub fn with_output_dir(mut self, dir: impl Into<String>) -> Self {
        self.output_dir = Some(dir.into());
        self
    }

    /// Start a new recording.
    pub fn start(&mut self, id: impl Into<String>, sample_rate: u32) -> ProviderResult<String> {
        let id = id.into();
        let path = self.generate_path(&id);

        let recording = Recording::new(id.clone(), path, sample_rate);
        self.recordings.insert(id.clone(), recording);

        Ok(id)
    }

    /// Add samples to a recording.
    pub fn add_samples(&mut self, id: &str, samples: &[i16]) -> ProviderResult<()> {
        let recording = self.recordings.get_mut(id)
            .ok_or_else(|| pbx_spi::ProviderError::Internal(format!("Recording not found: {}", id)))?;
        recording.add_samples(samples);
        Ok(())
    }

    /// Stop and save a recording.
    pub fn stop(&mut self, id: &str) -> ProviderResult<(String, f64)> {
        let recording = self.recordings.remove(id)
            .ok_or_else(|| pbx_spi::ProviderError::Internal(format!("Recording not found: {}", id)))?;

        let path = recording.path().to_string();
        let duration = recording.duration_secs();
        recording.save()?;

        Ok((path, duration))
    }

    fn generate_path(&self, id: &str) -> String {
        let dir = self.output_dir.as_deref().unwrap_or("/tmp");
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        format!("{}/{}_{}.wav", dir, id, timestamp)
    }
}

impl std::io::Write for Recording {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        // Convert bytes to i16 samples (assuming little-endian)
        for chunk in buf.chunks(2) {
            if chunk.len() == 2 {
                let sample = i16::from_le_bytes([chunk[0], chunk[1]]);
                self.samples.push(sample);
            }
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_recording_creation() {
        let rec = Recording::new("test-1", "/tmp/test.wav", 8000);
        assert_eq!(rec.id(), "test-1");
        assert_eq!(rec.duration_secs(), 0.0);
    }

    #[test]
    fn test_recording_samples() {
        let mut rec = Recording::new("test-2", "/tmp/test.wav", 8000);
        let samples: Vec<i16> = (0..8000).map(|i| (i % 1000) as i16).collect();
        rec.add_samples(&samples);

        assert_eq!(rec.duration_secs(), 1.0);
    }

    #[test]
    fn test_wav_generation() {
        let mut rec = Recording::new("test-3", "/tmp/test.wav", 8000);
        rec.add_samples(&[0i16; 160]); // 20ms of silence

        let wav = rec.to_wav().unwrap();

        // Check WAV header
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[12..16], b"fmt ");
    }
}
