//! Self-tests, DSP callback micro-benchmark, and adversarial audio fuzz checks
//! shared between `cargo test` and Android Beta B1 on-device diagnostics.

use crate::eq::{EqConfig, EqEffect, EqRuntime, EqShared};
use crate::flac::decode_flac;
use crate::local::{decode_file_bytes, StreamDecoder};
use crate::loudness::{self, Loudness};
use crate::mix::{Blend, Blender, EqBlend, FilterBlend, Phrase, VolumeBlend};
use crate::ogg::decode_ogg_vorbis;
use crate::spectrum::Spectrum;
use std::io::Cursor;
use std::sync::Arc;
use std::time::Instant;

/// Summary of the Beta B1 audio/DSP pipeline self-test.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AudioB1Report {
    pub flac24_ok: bool,
    pub ogg_ok: bool,
    pub eq_12band_ok: bool,
    pub spectrum_ok: bool,
    pub crossfade_ok: bool,
    pub loudness_ok: bool,
    pub fuzz_ok: bool,
    pub dsp_10ms_callback_us: u64,
}

impl AudioB1Report {
    pub fn all_ok(&self) -> bool {
        self.flac24_ok
            && self.ogg_ok
            && self.eq_12band_ok
            && self.spectrum_ok
            && self.crossfade_ok
            && self.loudness_ok
            && self.fuzz_ok
    }
}

fn crc8_flac(bytes: &[u8]) -> u8 {
    let mut crc = 0u8;
    for &b in bytes {
        crc ^= b;
        for _ in 0..8 {
            if crc & 0x80 != 0 {
                crc = (crc << 1) ^ 0x07;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

fn crc16_flac(bytes: &[u8]) -> u16 {
    let mut crc = 0u16;
    for &b in bytes {
        crc ^= (b as u16) << 8;
        for _ in 0..8 {
            if crc & 0x8000 != 0 {
                crc = (crc << 1) ^ 0x8005;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

/// Generates a minimal RFC 9639 valid 24-bit stereo FLAC stream in memory with
/// known L = +0.5 full-scale and R = -0.5 full-scale samples.
pub fn synthetic_flac_24bit_stereo(sample_rate: u32, frames: u8) -> Vec<u8> {
    let frames = frames.max(16);
    let mut out = Vec::with_capacity(128 + frames as usize * 6);
    out.extend_from_slice(b"fLaC");

    // STREAMINFO block: last=1, type=0, length=34 bytes.
    out.push(0x80);
    out.extend_from_slice(&[0x00, 0x00, 0x22]);
    let bs = (frames as u16).to_be_bytes();
    out.extend_from_slice(&bs); // min_block_size
    out.extend_from_slice(&bs); // max_block_size
    out.extend_from_slice(&[0x00, 0x00, 0x00]); // min_frame_size (unknown)
    out.extend_from_slice(&[0x00, 0x00, 0x00]); // max_frame_size (unknown)
    let packed: u64 = ((sample_rate as u64 & 0x0F_FFFF) << 44)
        | (1u64 << 41) // channels - 1 = 1 (stereo)
        | (23u64 << 36) // bits_per_sample - 1 = 23 (24-bit)
        | (frames as u64);
    out.extend_from_slice(&packed.to_be_bytes());
    out.extend_from_slice(&[0u8; 16]); // MD5 signature (unset)

    // Frame header.
    let frame_start = out.len();
    out.extend_from_slice(&[
        0xFF,
        0xF8, // sync + fixed blocksize
        0x60, // 8-bit blocksize in header, sample_rate from STREAMINFO
        0x1C, // 2ch independent (0b0001), 24-bit (0b110), reserved=0
        0x00, // UTF-8 frame number 0
        frames - 1,
    ]);
    let hcrc = crc8_flac(&out[frame_start..]);
    out.push(hcrc);

    // Subframe 0 (Left): VERBATIM, 24-bit signed big-endian (+0.5 = +0x400000).
    out.push(0x02);
    for _ in 0..frames {
        out.extend_from_slice(&[0x40, 0x00, 0x00]);
    }

    // Subframe 1 (Right): VERBATIM, 24-bit signed big-endian (-0.5 = -0x400000 = 0xC00000).
    out.push(0x02);
    for _ in 0..frames {
        out.extend_from_slice(&[0xC0, 0x00, 0x00]);
    }

    let fcrc = crc16_flac(&out[frame_start..]);
    out.extend_from_slice(&fcrc.to_be_bytes());
    out
}

fn synthetic_wav_stereo(sample_rate: u32, secs: u32, amp: f32) -> Vec<u8> {
    let frames = sample_rate * secs;
    let data_bytes = frames * 4; // 2 channels * 16-bit
    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&2u16.to_le_bytes()); // stereo
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 4).to_le_bytes()); // byte rate
    out.extend_from_slice(&4u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for n in 0..frames {
        let s = (n as f32 * std::f32::consts::TAU * 997.0 / sample_rate as f32).sin() * amp;
        let q = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        out.extend_from_slice(&q.to_le_bytes());
        out.extend_from_slice(&q.to_le_bytes());
    }
    out
}

fn check_flac24() -> bool {
    let bytes = synthetic_flac_24bit_stereo(48_000, 16);
    let Ok(decoded) = decode_flac(&bytes) else {
        return false;
    };
    if decoded.sample_rate != 48_000 || decoded.channels != 2 || decoded.samples.len() != 32 {
        return false;
    }
    let samples_ok = decoded.samples.chunks_exact(2).all(|lr| {
        (lr[0] - 0.5).abs() < 1e-4 && (lr[1] + 0.5).abs() < 1e-4
    });
    if !samples_ok {
        return false;
    }
    match StreamDecoder::audio(Arc::new(bytes)) {
        Ok(sd) => {
            sd.rate == 48_000
                && sd.channels == 2
                && sd.samples().len() >= 2
                && (sd.samples()[0] - 0.5).abs() < 1e-4
                && (sd.samples()[1] + 0.5).abs() < 1e-4
        }
        Err(_) => false,
    }
}

fn check_ogg() -> bool {
    let bytes = include_bytes!("loud.ogg");
    let Ok(mut stream) = StreamDecoder::open(Box::new(Cursor::new(&bytes[..])), "ogg") else {
        return false;
    };
    let mut frames = 0usize;
    let mut peak = 0.0f32;
    loop {
        let s = stream.samples();
        if stream.channels > 0 {
            frames += s.len() / stream.channels;
        }
        for &v in s {
            if !v.is_finite() {
                return false;
            }
            peak = peak.max(v.abs());
        }
        match stream.advance() {
            Ok(true) => {}
            Ok(false) => break,
            Err(_) => return false,
        }
    }
    frames > 0 && peak > 1.0
}

fn check_eq_and_spectrum() -> (bool, bool) {
    let eq = Arc::new(EqShared::new());
    let mut cfg = EqConfig {
        enabled: true,
        gains: [3.0, 4.5, 2.0, -1.0, 0.5, 2.5, -2.0, 3.5, 1.5, -0.5, 4.0, 2.0],
        preamp: None,
        effect: EqEffect::Reverb,
    };
    eq.configure(cfg);

    let mut eq_ok = true;
    for effect in EqEffect::ALL {
        cfg.effect = effect;
        eq.configure(cfg);
        let mut rt = EqRuntime::new(eq.clone(), 48_000.0, 2);
        rt.begin_buffer();
        let mut buf = vec![0.0f32; 512 * 2];
        for i in 0..512 {
            let x = (i as f32 * std::f32::consts::TAU * 1000.0 / 48_000.0).sin() * 0.6;
            buf[i * 2] = x;
            buf[i * 2 + 1] = -x;
            rt.process_frame(&mut buf[i * 2..i * 2 + 2], 1.0);
        }
        rt.limit_buffer(&mut buf, 2);
        if buf.iter().any(|s| !s.is_finite() || s.abs() > 1.0001) {
            eq_ok = false;
            break;
        }
    }

    // Spectrum check on clean 1 kHz stereo anti-phase tone.
    let spec_eq = Arc::new(EqShared::new());
    let mut fft = Spectrum::default();
    let mut levels = [0.0f32; 3];
    let edges = [20.0f32, 800.0, 1200.0, 20_000.0];
    fft.read(&spec_eq, &edges, &mut levels);
    let mut rt = EqRuntime::new(spec_eq.clone(), 48_000.0, 2);
    rt.begin_buffer();
    for i in 0..4096 {
        let x = (i as f32 * std::f32::consts::TAU * 1000.0 / 48_000.0).sin() * 0.5;
        rt.process_frame(&mut [x, -x], 0.0);
    }
    fft.read(&spec_eq, &edges, &mut levels);
    let spectrum_ok = levels[1] > 0.5 && levels[1] > levels[0] && levels[1] > levels[2];

    (eq_ok, spectrum_ok)
}

fn check_crossfade() -> bool {
    const RATE: u32 = 48_000;
    const LEN: u64 = 24_000; // 0.5s synthetic transition
    let blend = Blend {
        leave_ms: 0,
        enter_ms: 0,
        length_ms: 500,
        speed: 1.0,
        volume: VolumeBlend::Smooth,
        eq: EqBlend::BassSwap,
        filter: FilterBlend::LowPass,
        ..Default::default()
    };
    let mut blender = Blender::new(RATE, 2);
    blender.begin();
    let mut phrase = Phrase::new(RATE, 2, LEN);
    let mut prev = [0.0f32; 2];
    let mut max_step = 0.0f32;
    for n in 0..LEN {
        let a = (n as f64 * std::f64::consts::TAU * 180.0 / RATE as f64).sin() as f32 * 0.4;
        let b = (n as f64 * std::f64::consts::TAU * 440.0 / RATE as f64).sin() as f32 * 0.4;
        blender.from.copy_from_slice(&[a, a]);
        blender.to.copy_from_slice(&[b, b]);
        phrase.apply(&blend, n, LEN, &mut blender.from);
        let mut out = [0.0f32; 2];
        blender.mix(&blend, n, LEN, &mut out);
        if !out[0].is_finite() || !out[1].is_finite() {
            return false;
        }
        max_step = max_step.max((out[0] - prev[0]).abs());
        prev = out;
    }
    max_step < 0.08
}

fn check_loudness() -> bool {
    let wav = synthetic_wav_stereo(48_000, 3, 0.1);
    let Ok(decoder) = StreamDecoder::open(Box::new(Cursor::new(wav)), "wav") else {
        return false;
    };
    let Some(measured) = Loudness::measure(decoder) else {
        return false;
    };
    let lufs_ok = (measured.lufs + 20.0).abs() < 0.5;
    let peak_ok = (measured.peak - 0.1).abs() < 0.01;
    let g = loudness::gain(Some(measured), Some(-14.0));
    let ceil_ok = g.is_finite() && g > 0.0 && g * measured.peak <= 0.967;
    let hot_ok = loudness::gain(Loudness::new(-12.0, 1.05), Some(-11.0)) * 1.05 <= 0.967;
    lufs_ok && peak_ok && ceil_ok && hot_ok
}

fn synthetic_mp4_bomb() -> Vec<u8> {
    let mut b = Vec::new();
    // ftyp atom (20 bytes)
    b.extend_from_slice(&20u32.to_be_bytes());
    b.extend_from_slice(b"ftypisom");
    b.extend_from_slice(&0u32.to_be_bytes());
    b.extend_from_slice(b"isom");
    // moov -> stsz atom claiming 0xFFFF_FFFF entries
    let stsz_len = 20u32;
    let moov_len = 8u32 + stsz_len;
    b.extend_from_slice(&moov_len.to_be_bytes());
    b.extend_from_slice(b"moov");
    b.extend_from_slice(&stsz_len.to_be_bytes());
    b.extend_from_slice(b"stsz");
    b.extend_from_slice(&0u32.to_be_bytes()); // version/flags
    b.extend_from_slice(&0u32.to_be_bytes()); // sample_size = 0 (table present)
    b.extend_from_slice(&u32::MAX.to_be_bytes()); // sample_count bomb
    b
}

fn check_adversarial_fuzz() -> bool {
    let bad_flacs: &[&[u8]] = &[
        b"",
        b"fLaC",
        b"fLaC\x80\x00\x00\x22\x00\x10\x00\x10\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00",
        // bps=0, channels=0, rate=0
        b"fLaC\x80\x00\x00\x22\x00\x10\x00\x10\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00",
    ];
    for &data in bad_flacs {
        if decode_flac(data).is_ok() {
            return false;
        }
    }

    // Crafted FLAC header with valid magic but zero sample rate / huge channels.
    let mut extreme_flac = synthetic_flac_24bit_stereo(48_000, 16);
    extreme_flac[18..26].fill(0xFF); // max rate, 8ch, 32-bit, max samples
    if decode_flac(&extreme_flac).is_ok() {
        return false;
    }

    let bad_oggs: &[&[u8]] = &[
        b"",
        b"OggS",
        b"OggS\x00\x02\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\xFF",
        b"OggS\x00\x02\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x10\x01vorbis\x00\x00\x00\x00\x00\x00\x00\x00\x00",
    ];
    for &data in bad_oggs {
        if decode_ogg_vorbis(data).is_ok() {
            return false;
        }
    }

    // MP4 OOM table bomb must be rejected immediately.
    if decode_file_bytes(synthetic_mp4_bomb(), "m4a").is_ok() {
        return false;
    }

    // Generic damaged containers across enabled formats.
    for ext in ["mp3", "flac", "ogg", "wav", "m4a"] {
        if decode_file_bytes(vec![0xDE, 0xAD, 0xBE, 0xEF], ext).is_ok() {
            return false;
        }
    }

    // DSP NaN/Inf/extreme/subnormal resilience across all 8 effects.
    let extreme_inputs = [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        1e30,
        -1e30,
        1e-40,
        -1e-40,
        0.0,
    ];
    let eq = Arc::new(EqShared::new());
    for effect in EqEffect::ALL {
        eq.configure(EqConfig {
            enabled: true,
            gains: [6.0; 12],
            preamp: Some(6.0),
            effect,
        });
        let mut rt = EqRuntime::new(eq.clone(), 48_000.0, 2);
        rt.begin_buffer();
        let mut buf = Vec::with_capacity(extreme_inputs.len() * 2);
        for &v in &extreme_inputs {
            let mut frame = [v, -v];
            rt.process_frame(&mut frame, 1.0);
            buf.extend_from_slice(&frame);
        }
        rt.limit_buffer(&mut buf, 2);
        if buf.iter().any(|s| !s.is_finite() || s.abs() > 1.0001) {
            return false;
        }
    }

    true
}

/// Benchmarks `iterations` consecutive 10 ms (480-frame, 48 kHz stereo) audio callbacks
/// running Blender crossfade + 12-band EQ + Reverb + Spectrum tap + SoftLimiter.
/// Returns average microseconds per 10 ms callback.
pub fn bench_dsp_10ms_callback_us(iterations: usize) -> u64 {
    const RATE: u32 = 48_000;
    const FRAMES: usize = 480; // 10 ms @ 48 kHz
    const CH: usize = 2;
    let eq = Arc::new(EqShared::new());
    eq.configure(EqConfig {
        enabled: true,
        gains: [2.0, 3.0, 1.5, -1.0, 0.5, 2.0, -1.5, 3.0, 1.0, -0.5, 2.5, 1.5],
        preamp: None,
        effect: EqEffect::Reverb,
    });
    let mut fft = Spectrum::default();
    let mut levels = [0.0f32; 3];
    fft.read(&eq, &[20.0, 500.0, 4000.0, 20_000.0], &mut levels);

    let mut rt = EqRuntime::new(eq, RATE as f32, CH);
    let mut blender = Blender::new(RATE, CH);
    blender.begin();
    let blend = Blend {
        leave_ms: 0,
        enter_ms: 0,
        length_ms: 4000,
        speed: 1.0,
        volume: VolumeBlend::Smooth,
        eq: EqBlend::BassSwap,
        filter: FilterBlend::LowPass,
        ..Default::default()
    };
    let mut buf = vec![0.0f32; FRAMES * CH];
    let mut sink = 0.0f32;
    let start = Instant::now();
    for iter in 0..iterations {
        rt.begin_buffer();
        let base_at = (iter * FRAMES) as u64;
        for f in 0..FRAMES {
            let x = ((base_at + f as u64) as f32 * 0.05).sin() * 0.4;
            blender.from.copy_from_slice(&[x, x]);
            blender.to.copy_from_slice(&[x * 0.8, -x * 0.8]);
            let out = &mut buf[f * CH..(f + 1) * CH];
            blender.mix(&blend, (base_at + f as u64) % (RATE as u64 * 4), RATE as u64 * 4, out);
            rt.process_frame(out, 0.9);
        }
        rt.limit_buffer(&mut buf, CH);
        sink += buf[0];
    }
    let elapsed_us = start.elapsed().as_micros() as u64;
    std::hint::black_box(sink);
    elapsed_us / iterations.max(1) as u64
}

/// Runs the full Beta B1 audio self-test suite.
pub fn run_b1_self_test() -> AudioB1Report {
    let flac24_ok = check_flac24();
    let ogg_ok = check_ogg();
    let (eq_12band_ok, spectrum_ok) = check_eq_and_spectrum();
    let crossfade_ok = check_crossfade();
    let loudness_ok = check_loudness();
    let fuzz_ok = check_adversarial_fuzz();
    let dsp_10ms_callback_us = bench_dsp_10ms_callback_us(50);

    AudioB1Report {
        flac24_ok,
        ogg_ok,
        eq_12band_ok,
        spectrum_ok,
        crossfade_ok,
        loudness_ok,
        fuzz_ok,
        dsp_10ms_callback_us,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b1_full_audio_pipeline_self_test_passes() {
        let report = run_b1_self_test();
        assert!(report.flac24_ok, "FLAC 24-bit decode failed: {report:?}");
        assert!(report.ogg_ok, "Ogg Vorbis decode failed: {report:?}");
        assert!(report.eq_12band_ok, "12-band EQ/effects failed: {report:?}");
        assert!(report.spectrum_ok, "Spectrum FFT check failed: {report:?}");
        assert!(report.crossfade_ok, "Crossfade/Blender check failed: {report:?}");
        assert!(report.loudness_ok, "Loudness BS.1770 check failed: {report:?}");
        assert!(report.fuzz_ok, "Adversarial fuzz check failed: {report:?}");
    }

    #[test]
    fn perf_dsp_10ms_callback_under_budget() {
        let avg_us = bench_dsp_10ms_callback_us(200);
        let cpu_pct = avg_us as f64 / 100.0; // out of 10_000 us real-time window
        println!("dsp_10ms_callback_avg_us={avg_us} dsp_cpu_pct={cpu_pct:.2}");
        let budget_us = if cfg!(debug_assertions) { 5_000 } else { 1_000 };
        assert!(
            avg_us < budget_us,
            "DSP 10ms callback avg {avg_us}us exceeded budget {budget_us}us"
        );
    }

    #[test]
    fn adversarial_malformed_audio_never_panics_or_ooms() {
        assert!(check_adversarial_fuzz());
        let valid_flac = synthetic_flac_24bit_stereo(48_000, 16);
        for i in (0..valid_flac.len()).step_by(16) {
            let mut mutated = valid_flac.clone();
            mutated[i] ^= 0xA5;
            let _ = decode_flac(&mutated);
            let mut truncated = valid_flac[..i].to_vec();
            truncated.shrink_to_fit();
            let _ = decode_flac(&truncated);
        }
        let valid_ogg = include_bytes!("loud.ogg");
        for i in (0..valid_ogg.len()).step_by(64) {
            let mut mutated = valid_ogg.to_vec();
            mutated[i] ^= 0x5A;
            let _ = decode_ogg_vorbis(&mutated);
        }
    }
}
