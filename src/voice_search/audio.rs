//! Microphone capture (`cpal`), stereo-to-mono + 16 kHz anti-aliased resampler, and word formatting.
#[cfg(feature = "voice-search")]
use anyhow::{Context, Result, anyhow};
#[cfg(feature = "voice-search")]
use std::sync::Arc;
#[cfg(feature = "voice-search")]
use std::sync::atomic::{AtomicU32, Ordering};

pub const TARGET_SAMPLE_RATE: u32 = 16_000;
/// 40 ms frame at 16 kHz, matching `tinyasr`'s internal `FR = 640` frame granularity.
pub const FRAME_SAMPLES_16K: usize = 640;

#[derive(Clone, Debug, PartialEq)]
pub struct WordPiece {
    pub text: String,
    pub join: bool,
}

#[cfg(feature = "voice-search")]
impl From<&tinyasr::Word> for WordPiece {
    fn from(w: &tinyasr::Word) -> Self {
        Self { text: w.text.clone(), join: w.join }
    }
}

pub struct Resampler16k {
    in_rate: u32,
    channels: usize,
    step: f64,
    bucket_sum: f64,
    bucket_time: f64,
}

impl Resampler16k {
    pub fn new(in_rate: u32, channels: u16) -> Self {
        let rate = in_rate.max(1);
        Self {
            in_rate: rate,
            channels: usize::from(channels.max(1)),
            step: rate as f64 / TARGET_SAMPLE_RATE as f64,
            bucket_sum: 0.0,
            bucket_time: 0.0,
        }
    }

    /// Downmixes interleaved `channels` samples to mono, applies fractional boxcar anti-aliased
    /// resampling to 16 kHz, appends to `out`, and returns the RMS level in `0.0..=1.0`.
    pub fn process_f32(&mut self, interleaved: &[f32], out: &mut Vec<f32>) -> f32 {
        let ch = self.channels;
        let frames = interleaved.len() / ch;
        if frames == 0 {
            return 0.0;
        }
        let inv_ch = 1.0 / ch as f32;
        let step = self.step;
        let passthrough = self.in_rate == TARGET_SAMPLE_RATE;
        let mut sum_sq = 0.0_f64;

        for frame in interleaved.chunks_exact(ch) {
            let mut mono = 0.0_f32;
            for &s in frame {
                if s.is_finite() {
                    mono += s;
                }
            }
            mono = (mono * inv_ch).clamp(-1.0, 1.0);
            sum_sq += (mono as f64) * (mono as f64);

            if passthrough {
                out.push(mono);
                continue;
            }

            let mut left = 1.0_f64;
            let x = mono as f64;
            while left > 1e-9 {
                let need = step - self.bucket_time;
                if left + 1e-12 >= need {
                    let total = self.bucket_sum + x * need;
                    out.push(((total / step) as f32).clamp(-1.0, 1.0));
                    left = (left - need).max(0.0);
                    self.bucket_sum = 0.0;
                    self.bucket_time = 0.0;
                } else {
                    self.bucket_sum += x * left;
                    self.bucket_time += left;
                    left = 0.0;
                }
            }
        }

        ((sum_sq / frames as f64).sqrt() as f32).clamp(0.0, 1.0)
    }
}

#[inline]
pub fn i16_to_f32(s: i16) -> f32 {
    (s as f32 / 32_768.0).clamp(-1.0, 1.0)
}

#[inline]
pub fn u16_to_f32(s: u16) -> f32 {
    ((s as f32 - 32_768.0) / 32_768.0).clamp(-1.0, 1.0)
}

fn format_iter<'a>(
    words: impl Iterator<Item = (&'a str, bool)>,
    clean_trailing_period: bool,
) -> String {
    let mut buf = String::new();
    for (raw, join) in words {
        let t = raw.trim();
        if t.is_empty() {
            continue;
        }
        if !buf.is_empty() && !join {
            buf.push(' ');
        }
        buf.push_str(t);
    }
    let trimmed = buf.trim();
    let cleaned = if clean_trailing_period
        && !trimmed.contains("://")
        && !trimmed.contains("youtube.com")
        && !trimmed.contains("youtu.be")
    {
        trimmed.trim_end_matches(['.', '。']).trim()
    } else {
        trimmed
    };
    if !cleaned.chars().any(char::is_alphanumeric) {
        return String::new();
    }
    cleaned.to_string()
}

/// Formats committed + open + tail ASR words into a clean search-bar query string.
pub fn format_word_pieces(
    committed: &[WordPiece],
    open: &[WordPiece],
    tail: &[WordPiece],
    clean_trailing_period: bool,
) -> String {
    let iter = committed
        .iter()
        .chain(open.iter())
        .chain(tail.iter())
        .map(|w| (w.text.as_str(), w.join));
    format_iter(iter, clean_trailing_period)
}

#[cfg(feature = "voice-search")]
pub fn start_mic_capture(
    tx: std::sync::mpsc::SyncSender<Vec<f32>>,
    level_bits: Arc<AtomicU32>,
) -> Result<cpal::Stream> {
    use cpal::SampleFormat;
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .ok_or_else(|| anyhow!("{}", crate::i18n::t("No microphone found. Check your audio input device.")))?;

    // Prefer the OS native default input configuration (e.g. 48 kHz WASAPI shared mode / PipeWire)
    // for lowest latency and highest driver stability; `Resampler16k` handles anti-aliased conversion.
    let supported = device
        .default_input_config()
        .with_context(|| crate::i18n::t("Could not open microphone configuration."))?;

    let sample_format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let in_rate = config.sample_rate.0;
    let channels = config.channels;
    let err_fn = |err| eprintln!("voice_search: microphone stream error: {err}");

    let mut resampler = Resampler16k::new(in_rate, channels);
    let mut staged = Vec::with_capacity(FRAME_SAMPLES_16K * 2);

    let mut push_f32 = move |samples: &[f32]| {
        let rms = resampler.process_f32(samples, &mut staged);
        level_bits.store(rms.to_bits(), Ordering::Relaxed);
        if staged.len() >= FRAME_SAMPLES_16K {
            // Swap the whole staged buffer out with zero memmove; `tinyasr::Session::push`
            // internally buffers arbitrary lengths into exact 40 ms frames.
            let chunk = std::mem::replace(&mut staged, Vec::with_capacity(FRAME_SAMPLES_16K * 2));
            let _ = tx.try_send(chunk);
        }
    };

    let stream = match sample_format {
        SampleFormat::F32 => device.build_input_stream(
            &config,
            move |data: &[f32], _| push_f32(data),
            err_fn,
            None,
        ),
        SampleFormat::I16 => {
            let mut conv = Vec::new();
            device.build_input_stream(
                &config,
                move |data: &[i16], _| {
                    conv.clear();
                    conv.extend(data.iter().copied().map(i16_to_f32));
                    push_f32(&conv);
                },
                err_fn,
                None,
            )
        }
        SampleFormat::U16 => {
            let mut conv = Vec::new();
            device.build_input_stream(
                &config,
                move |data: &[u16], _| {
                    conv.clear();
                    conv.extend(data.iter().copied().map(u16_to_f32));
                    push_f32(&conv);
                },
                err_fn,
                None,
            )
        }
        other => {
            return Err(anyhow!("unsupported microphone sample format: {other:?}"));
        }
    }
    .with_context(|| crate::i18n::t("Could not access microphone."))?;

    stream
        .play()
        .with_context(|| crate::i18n::t("Could not start microphone stream."))?;
    Ok(stream)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wp(text: &str, join: bool) -> WordPiece {
        WordPiece { text: text.to_string(), join }
    }

    #[test]
    fn resampler_converts_48k_stereo_and_44k1_mono_to_16k_without_clipping_or_nan() {
        // 1. 48 kHz stereo -> 16 kHz mono (exact 3:1 ratio)
        let mut rs_48 = Resampler16k::new(48_000, 2);
        let mut stereo = Vec::with_capacity(48_000 * 2);
        for i in 0..48_000 {
            let v = (2.0 * std::f32::consts::PI * 440.0 * (i as f32 / 48_000.0)).sin() * 0.8;
            stereo.push(v);
            stereo.push(v);
        }
        let mut out_48 = Vec::new();
        let mut last_rms = 0.0_f32;
        for chunk in stereo.chunks(960) {
            last_rms = rs_48.process_f32(chunk, &mut out_48);
        }
        assert!(
            (15_995..=16_005).contains(&out_48.len()),
            "expected ~16000 samples from 48k stereo, got {}",
            out_48.len()
        );
        assert!(out_48.iter().all(|x| x.is_finite() && (-1.0..=1.0).contains(x)));
        assert!((0.45..=0.85).contains(&last_rms), "unexpected rms {last_rms}");

        // 2. 44.1 kHz mono -> 16 kHz mono (fractional ratio across uneven chunk boundaries)
        let mut rs_44 = Resampler16k::new(44_100, 1);
        let mono_44: Vec<f32> = (0..44_100)
            .map(|i| (2.0 * std::f32::consts::PI * 440.0 * (i as f32 / 44_100.0)).sin() * 0.6)
            .collect();
        let mut out_44 = Vec::new();
        for chunk in mono_44.chunks(512) {
            rs_44.process_f32(chunk, &mut out_44);
        }
        assert!(
            (15_990..=16_010).contains(&out_44.len()),
            "expected ~16000 samples from 44.1k mono, got {}",
            out_44.len()
        );
        assert!(out_44.iter().all(|x| x.is_finite() && (-1.0..=1.0).contains(x)));

        // 3. 16 kHz mono passthrough
        let mut rs_16 = Resampler16k::new(16_000, 1);
        let mut out_16 = Vec::new();
        rs_16.process_f32(&vec![0.25_f32; 16_000], &mut out_16);
        assert_eq!(out_16.len(), 16_000);
    }

    #[test]
    fn format_transcript_handles_latin_vietnamese_cjk_join_and_trailing_period() {
        let committed = [wp("Cách", false), wp("nấu", false)];
        let open = [wp("phở", false)];
        let tail = [wp("bò.", false)];
        assert_eq!(format_word_pieces(&committed, &open, &tail, true), "Cách nấu phở bò");
        assert_eq!(format_word_pieces(&committed, &open, &tail, false), "Cách nấu phở bò.");

        // Question mark and URLs are preserved
        assert_eq!(
            format_word_pieces(&[wp("Rust", false), wp("GPUI", false), wp("là", false), wp("gì?", false)], &[], &[], true),
            "Rust GPUI là gì?"
        );
        assert_eq!(
            format_word_pieces(&[wp("youtube.com/@rustlang", false)], &[], &[], true),
            "youtube.com/@rustlang"
        );

        // CJK characters with join = true have no spaces inserted between them
        let cjk = [wp("周", true), wp("杰", true), wp("伦", true), wp("。", true)];
        assert_eq!(format_word_pieces(&cjk, &[], &[], true), "周杰伦");

        // Pure whitespace or isolated punctuation burst returns empty
        assert_eq!(format_word_pieces(&[wp("  ", false), wp(".", true)], &[], &[], true), "");
    }

    #[test]
    fn sample_conversions_map_i16_and_u16_equilibrium_to_zero() {
        assert_eq!(i16_to_f32(0), 0.0);
        assert!((i16_to_f32(i16::MAX) - 1.0).abs() < 1e-3);
        assert!((i16_to_f32(i16::MIN) + 1.0).abs() < 1e-3);
        assert_eq!(u16_to_f32(32_768), 0.0);
        assert!((u16_to_f32(u16::MAX) - 1.0).abs() < 1e-3);
        assert!((u16_to_f32(0) + 1.0).abs() < 1e-3);
    }
}
