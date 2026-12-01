/// Pure in-memory RIFF/WAVE PCM (`16 kHz`, `16-bit`, mono) encoder for AI audio payloads.
/// Never touches the filesystem so temporary audio clips leave zero disk footprint.
pub const AI_WAV_SAMPLE_RATE: u32 = 16_000;

/// Encodes `16 kHz` mono `f32` samples (`[-1.0, 1.0]`) into a canonical 44-byte header WAV buffer.
pub fn encode_wav_mono_16k_f32(samples: &[f32]) -> Vec<u8> {
    let num_samples = samples.len();
    let data_bytes = num_samples.saturating_mul(2);
    let riff_chunk_size = 36_u32.saturating_add(data_bytes as u32);
    let byte_rate = AI_WAV_SAMPLE_RATE * 2; // 1ch * 2 bytes/sample
    let block_align: u16 = 2;
    let bits_per_sample: u16 = 16;

    let mut out = Vec::with_capacity(44 + data_bytes);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_chunk_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");

    // fmt subchunk (16 bytes PCM)
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16_u32.to_le_bytes());
    out.extend_from_slice(&1_u16.to_le_bytes()); // PCM = 1
    out.extend_from_slice(&1_u16.to_le_bytes()); // Mono = 1
    out.extend_from_slice(&AI_WAV_SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&bits_per_sample.to_le_bytes());

    // data subchunk
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data_bytes as u32).to_le_bytes());

    for &s in samples {
        let clamped = if s.is_finite() {
            s.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let pcm = (clamped * 32_767.0).round() as i16;
        out.extend_from_slice(&pcm.to_le_bytes());
    }

    out
}

/// Encodes `16 kHz` mono `i16` PCM samples directly into a canonical 44-byte header WAV buffer.
pub fn encode_wav_mono_16k_i16(samples: &[i16]) -> Vec<u8> {
    let num_samples = samples.len();
    let data_bytes = num_samples.saturating_mul(2);
    let riff_chunk_size = 36_u32.saturating_add(data_bytes as u32);
    let byte_rate = AI_WAV_SAMPLE_RATE * 2;
    let block_align: u16 = 2;
    let bits_per_sample: u16 = 16;

    let mut out = Vec::with_capacity(44 + data_bytes);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_chunk_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");

    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16_u32.to_le_bytes());
    out.extend_from_slice(&1_u16.to_le_bytes()); // PCM = 1
    out.extend_from_slice(&1_u16.to_le_bytes()); // Mono = 1
    out.extend_from_slice(&AI_WAV_SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&bits_per_sample.to_le_bytes());

    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data_bytes as u32).to_le_bytes());

    for &pcm in samples {
        out.extend_from_slice(&pcm.to_le_bytes());
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_wav_mono_16k_header_and_clamping() {
        let samples = [0.0_f32, 1.0, -1.0, 2.5, -3.0, f32::NAN, f32::INFINITY];
        let wav = encode_wav_mono_16k_f32(&samples);

        assert_eq!(wav.len(), 44 + samples.len() * 2);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[12..16], b"fmt ");
        assert_eq!(&wav[36..40], b"data");

        let sr = u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]);
        assert_eq!(sr, 16_000);
        let data_len = u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]) as usize;
        assert_eq!(data_len, samples.len() * 2);

        let read_i16 = |idx: usize| -> i16 {
            let off = 44 + idx * 2;
            i16::from_le_bytes([wav[off], wav[off + 1]])
        };
        assert_eq!(read_i16(0), 0);
        assert_eq!(read_i16(1), 32_767);
        assert_eq!(read_i16(2), -32_767);
        assert_eq!(read_i16(3), 32_767);
        assert_eq!(read_i16(4), -32_767);
        assert_eq!(read_i16(5), 0);
        assert_eq!(read_i16(6), 0);
    }
}
