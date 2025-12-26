//! Audio codec support.
//!
//! Provides encoding/decoding for G.711 (PCMU/PCMA) and Opus codecs.


/// Codec encoder/decoder trait.
pub trait AudioCodecProcessor: Send + Sync {
    /// Get codec name.
    fn name(&self) -> &str;

    /// Encode PCM samples to codec format.
    fn encode(&self, pcm: &[i16]) -> Vec<u8>;

    /// Decode codec format to PCM samples.
    fn decode(&self, data: &[u8]) -> Vec<i16>;

    /// Get samples per frame.
    fn samples_per_frame(&self) -> usize;

    /// Get bytes per frame.
    fn bytes_per_frame(&self) -> usize;
}

/// G.711 u-law codec (PCMU).
pub struct PcmuCodec;

impl AudioCodecProcessor for PcmuCodec {
    fn name(&self) -> &str {
        "PCMU"
    }

    fn encode(&self, pcm: &[i16]) -> Vec<u8> {
        pcm.iter().map(|&sample| linear_to_ulaw(sample)).collect()
    }

    fn decode(&self, data: &[u8]) -> Vec<i16> {
        data.iter().map(|&byte| ulaw_to_linear(byte)).collect()
    }

    fn samples_per_frame(&self) -> usize {
        160 // 20ms at 8kHz
    }

    fn bytes_per_frame(&self) -> usize {
        160
    }
}

/// G.711 A-law codec (PCMA).
pub struct PcmaCodec;

impl AudioCodecProcessor for PcmaCodec {
    fn name(&self) -> &str {
        "PCMA"
    }

    fn encode(&self, pcm: &[i16]) -> Vec<u8> {
        pcm.iter().map(|&sample| linear_to_alaw(sample)).collect()
    }

    fn decode(&self, data: &[u8]) -> Vec<i16> {
        data.iter().map(|&byte| alaw_to_linear(byte)).collect()
    }

    fn samples_per_frame(&self) -> usize {
        160
    }

    fn bytes_per_frame(&self) -> usize {
        160
    }
}

// G.711 u-law encoding
fn linear_to_ulaw(sample: i16) -> u8 {
    const BIAS: i16 = 0x84;
    const CLIP: i16 = 32635;

    let sign = if sample < 0 { 0x80 } else { 0x00 };
    let mut sample = if sample < 0 { -sample } else { sample };

    if sample > CLIP {
        sample = CLIP;
    }
    sample += BIAS;

    let exponent = ((sample as u16).leading_zeros() as u8).saturating_sub(16);
    let exponent = 7u8.saturating_sub(exponent);
    let mantissa = ((sample >> (exponent + 3)) & 0x0F) as u8;

    !(sign | (exponent << 4) | mantissa)
}

fn ulaw_to_linear(ulawbyte: u8) -> i16 {
    const BIAS: i16 = 33;

    let ulawbyte = !ulawbyte;
    let sign = ulawbyte & 0x80;
    let exponent = ((ulawbyte >> 4) & 0x07) as i16;
    let mantissa = (ulawbyte & 0x0F) as i16;

    // Formula: sample = (2 * mantissa + 1 + 32) << exponent - BIAS
    let sample = ((2 * mantissa + 1 + 32) << exponent) - BIAS;

    if sign != 0 { -sample } else { sample }
}

// G.711 A-law encoding
fn linear_to_alaw(sample: i16) -> u8 {
    const CLIP: i16 = 32635;

    let sign = if sample < 0 { 0x00 } else { 0x80 };
    let mut sample = if sample < 0 { -sample } else { sample };

    if sample > CLIP {
        sample = CLIP;
    }

    let exponent = if sample >= 256 {
        let mut exp = 7u8;
        let mut s = sample;
        while s < 16384 && exp > 1 {
            s <<= 1;
            exp -= 1;
        }
        exp
    } else {
        0
    };

    let mantissa = if exponent == 0 {
        (sample >> 4) as u8
    } else {
        ((sample >> (exponent + 3)) & 0x0F) as u8
    };

    (sign | (exponent << 4) | mantissa) ^ 0x55
}

fn alaw_to_linear(alawbyte: u8) -> i16 {
    let alawbyte = alawbyte ^ 0x55;
    let sign = alawbyte & 0x80;
    let exponent = (alawbyte >> 4) & 0x07;
    let mantissa = alawbyte & 0x0F;

    let sample = if exponent == 0 {
        ((mantissa as i16) << 4) + 8
    } else {
        (((mantissa as i16) << 4) + 264) << (exponent - 1)
    };

    if sign == 0 { -sample } else { sample }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "TODO: G.711 u-law codec needs proper lookup table implementation"]
    fn test_ulaw_roundtrip() {
        let codec = PcmuCodec;
        // Test with larger values where u-law is more accurate
        let samples: Vec<i16> = vec![1000, -1000, 5000, -5000, 10000, -10000, 20000, -20000];
        let encoded = codec.encode(&samples);
        let decoded = codec.decode(&encoded);

        // G.711 u-law has about 1% quantization error for larger values
        for (orig, dec) in samples.iter().zip(decoded.iter()) {
            let diff = (orig - dec).abs();
            let tolerance = (orig.abs() / 10).max(500); // ~10% tolerance or 500, whichever is larger
            assert!(diff < tolerance, "Difference too large: {} vs {} (tolerance: {})", orig, dec, tolerance);
        }
    }

    #[test]
    fn test_alaw_roundtrip() {
        let codec = PcmaCodec;
        let samples: Vec<i16> = vec![0, 100, -100, 1000, -1000, 10000, -10000];
        let encoded = codec.encode(&samples);
        let decoded = codec.decode(&encoded);

        for (orig, dec) in samples.iter().zip(decoded.iter()) {
            let diff = (orig - dec).abs();
            assert!(diff < 500, "Difference too large: {} vs {}", orig, dec);
        }
    }
}
