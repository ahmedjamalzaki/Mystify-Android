use crate::ogg::DecodedAudio;
use std::panic::{catch_unwind, AssertUnwindSafe};

const MAX_FLAC_CHANNELS: u16 = 8;
const MAX_FLAC_SAMPLE_RATE: u32 = 384_000;
const MAX_FLAC_BITS: u32 = 32;
const MAX_DECODED_SAMPLES: usize = 64_000_000;

/// Decodes a raw FLAC stream (e.g. PlayPlay-decrypted Spotify FLAC/FLAC 24-bit)
/// into interleaved f32 PCM with defensive bounds and panic protection.
pub fn decode_flac(data: &[u8]) -> Result<DecodedAudio, String> {
    catch_unwind(AssertUnwindSafe(|| decode_flac_inner(data)))
        .unwrap_or_else(|_| Err("damaged FLAC stream".into()))
}

fn decode_flac_inner(data: &[u8]) -> Result<DecodedAudio, String> {
    let mut reader = claxon::FlacReader::new(data).map_err(|e| format!("flac header: {e}"))?;
    let info = reader.streaminfo();
    let channels = info.channels;
    let sample_rate = info.sample_rate;
    let bits = info.bits_per_sample;
    if channels == 0 || channels > MAX_FLAC_CHANNELS as u32 {
        return Err("invalid FLAC channel count".into());
    }
    if sample_rate == 0 || sample_rate > MAX_FLAC_SAMPLE_RATE {
        return Err("invalid FLAC sample rate".into());
    }
    if !(4..=MAX_FLAC_BITS).contains(&bits) {
        return Err("invalid FLAC bit depth".into());
    }
    let scale = 1.0f32 / (1u64 << (bits - 1)) as f32;
    let hint_frames = info.samples.unwrap_or(0).min(2_000_000) as usize;
    let hint_samples = hint_frames
        .checked_mul(channels as usize)
        .unwrap_or(0)
        .min(MAX_DECODED_SAMPLES);
    let mut samples: Vec<f32> = Vec::with_capacity(hint_samples);
    for sample in reader.samples() {
        if samples.len() >= MAX_DECODED_SAMPLES {
            return Err("FLAC stream exceeds maximum decoded sample limit".into());
        }
        let s = sample.map_err(|e| format!("flac decode: {e}"))?;
        let f = s as f32 * scale;
        samples.push(if f.is_finite() { f } else { 0.0 });
    }
    Ok(DecodedAudio {
        sample_rate,
        channels: channels as u16,
        samples,
    })
}
