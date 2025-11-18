//! Audio output handling
//!
//! Supports:
//! - Direct playback (via cpal/DirectSound on Windows)
//! - WAV file output
//! - Streaming

use anyhow::Result;
use std::path::Path;

/// Play audio samples directly to output device
pub fn play_audio(samples: &[f32], sample_rate: u32) -> Result<()> {
    log::info!("🔊 Playing audio ({} samples at {}Hz)", samples.len(), sample_rate);

    // TODO: Implement actual audio playback using cpal
    // This would use DirectSound on Windows automatically via cpal

    // For now, just log
    log::debug!("   Audio playback complete (placeholder)");

    Ok(())
}

/// Save audio samples to WAV file
pub fn save_wav(samples: &[f32], sample_rate: u32, path: &Path) -> Result<()> {
    log::info!("💾 Saving audio to {:?}", path);

    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let mut writer = hound::WavWriter::create(path, spec)?;

    for sample in samples {
        let amplitude = i16::MAX as f32;
        let sample_i16 = (*sample * amplitude) as i16;
        writer.write_sample(sample_i16)?;
    }

    writer.finalize()?;

    log::info!("✅ Audio saved");

    Ok(())
}

/// Convert audio samples to base64 for API responses
pub fn samples_to_base64(samples: &[f32], sample_rate: u32) -> Result<String> {
    use std::io::Cursor;

    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = hound::WavWriter::new(&mut cursor, spec)?;
        for sample in samples {
            let amplitude = i16::MAX as f32;
            let sample_i16 = (*sample * amplitude) as i16;
            writer.write_sample(sample_i16)?;
        }
        writer.finalize()?;
    }

    let wav_data = cursor.into_inner();
    Ok(base64::engine::general_purpose::STANDARD.encode(wav_data))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_save_wav() {
        let temp_file = NamedTempFile::new().unwrap();
        let samples = vec![0.0f32; 16000]; // 1 second of silence

        save_wav(&samples, 16000, temp_file.path()).unwrap();

        assert!(temp_file.path().exists());
    }
}
