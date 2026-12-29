//! Real-time streaming voice recognition session and utterance turn detector.
use super::audio::{WordPiece, format_word_pieces};
use std::time::Duration;

/// Max wait when the user opens the mic without saying anything.
pub const INITIAL_SILENCE_TIMEOUT: Duration = Duration::from_secs(10);
/// Grace window after `Commit` or high end-of-turn probability so short mid-sentence pauses
/// naturally continue into the same query instead of cutting off half-spoken searches.
pub const COMMIT_GRACE_PERIOD: Duration = Duration::from_millis(850);
/// Fallback quiet window after the last text change when no EOU/Commit signal fires.
pub const FALLBACK_QUIET_COMMIT: Duration = Duration::from_millis(1600);
pub const EOU_PROB_THRESHOLD: f32 = 0.72;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VoiceDraft {
    /// Full combined text (`confirmed` + `tentative`), ready for the search input.
    pub full: String,
    /// Stable committed + full-context open words (rendered at full contrast).
    pub confirmed: String,
    /// Newest streaming tail words not yet re-decoded (rendered subtly muted).
    pub tentative: String,
}

#[derive(Clone, Debug)]
pub enum AsrUpdate {
    Partial { open: Vec<WordPiece>, tail: Vec<WordPiece> },
    Commit(Vec<WordPiece>),
    Replace(Vec<WordPiece>),
    Eou { p: f32 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TurnStep {
    Continue,
    Partial(VoiceDraft),
    NeedFinishAndSubmit,
    Submit(String),
    SilenceTimeout,
}

/// Smooths raw per-frame microphone RMS levels with an exponential moving average (EMA)
/// so visual waveforms animate fluidly instead of jittering.
pub struct LevelSmoother {
    value: f32,
}

impl LevelSmoother {
    pub fn new() -> Self {
        Self { value: 0.0 }
    }

    pub fn update(&mut self, rms: f32) -> f32 {
        let target = (rms.max(0.0) * 4.8).clamp(0.0, 1.0);
        // Slightly faster attack (0.35) than decay (0.22) for responsive yet smooth meters.
        let alpha = if target > self.value { 0.35 } else { 0.22 };
        self.value = (self.value * (1.0 - alpha) + target * alpha).clamp(0.0, 1.0);
        self.value
    }
}

#[derive(Default)]
pub struct TurnTracker {
    committed: Vec<WordPiece>,
    open: Vec<WordPiece>,
    tail: Vec<WordPiece>,
    last_emitted_full: String,
    has_speech: bool,
    last_text_change_at: Option<Duration>,
    /// Set when TinyASR emits a `Commit` or high `Eou` after speech; cleared if the speaker
    /// continues adding words before `COMMIT_GRACE_PERIOD` elapses.
    end_hint_at: Option<Duration>,
    has_uncommitted_words: bool,
}

impl TurnTracker {
    pub fn new() -> Self {
        Self::default()
    }

    fn build_draft(&self) -> VoiceDraft {
        let full = format_word_pieces(&self.committed, &self.open, &self.tail, false);
        let confirmed = format_word_pieces(&self.committed, &self.open, &[], false);
        let tentative = format_word_pieces(&[], &[], &self.tail, false);
        VoiceDraft { full, confirmed, tentative }
    }

    /// Periodic clock tick driven independently of microphone noise floor so noisy fans or
    /// quiet microphones never cause premature cutoffs or infinite waits.
    pub fn tick(&mut self, elapsed: Duration) -> TurnStep {
        if !self.has_speech {
            if elapsed >= INITIAL_SILENCE_TIMEOUT {
                return TurnStep::SilenceTimeout;
            }
            return TurnStep::Continue;
        }

        let Some(last_change) = self.last_text_change_at else {
            return TurnStep::Continue;
        };

        // 1. After an explicit Commit or high EOU probability, wait a short grace period
        //    so brief mid-sentence pauses don't chop the query in half.
        if let Some(hint_at) = self.end_hint_at {
            let anchor = hint_at.max(last_change);
            if elapsed.saturating_sub(anchor) >= COMMIT_GRACE_PERIOD {
                if self.has_uncommitted_words {
                    return TurnStep::NeedFinishAndSubmit;
                }
                let final_text = format_word_pieces(&self.committed, &[], &[], true);
                if !final_text.is_empty() {
                    return TurnStep::Submit(final_text);
                }
            }
        }

        // 2. Fallback: if recognized text has stopped changing for 1.6s, finalize cleanly.
        if elapsed.saturating_sub(last_change) >= FALLBACK_QUIET_COMMIT {
            if self.has_uncommitted_words {
                return TurnStep::NeedFinishAndSubmit;
            }
            let final_text = format_word_pieces(&self.committed, &[], &[], true);
            if !final_text.is_empty() {
                return TurnStep::Submit(final_text);
            }
        }

        TurnStep::Continue
    }

    pub fn apply_update(&mut self, elapsed: Duration, update: AsrUpdate) -> TurnStep {
        match update {
            AsrUpdate::Partial { open, tail } => {
                self.has_uncommitted_words = !open.is_empty() || !tail.is_empty();
                self.open = open;
                self.tail = tail;
                let draft = self.build_draft();
                if !draft.full.is_empty() {
                    self.has_speech = true;
                    if draft.full != self.last_emitted_full {
                        self.last_emitted_full = draft.full.clone();
                        self.last_text_change_at = Some(elapsed);
                        // Speaker added/changed words -> cancel any pending end-of-turn countdown.
                        self.end_hint_at = None;
                        return TurnStep::Partial(draft);
                    }
                }
                TurnStep::Continue
            }
            AsrUpdate::Commit(words) => {
                self.committed.extend(words);
                self.open.clear();
                self.tail.clear();
                self.has_uncommitted_words = false;
                let draft = self.build_draft();
                if !draft.full.is_empty() {
                    self.has_speech = true;
                    self.end_hint_at = Some(elapsed);
                    if draft.full != self.last_emitted_full {
                        self.last_emitted_full = draft.full.clone();
                        self.last_text_change_at = Some(elapsed);
                        return TurnStep::Partial(draft);
                    }
                    if self.last_text_change_at.is_none() {
                        self.last_text_change_at = Some(elapsed);
                    }
                }
                TurnStep::Continue
            }
            AsrUpdate::Replace(words) => {
                self.committed = words;
                self.open.clear();
                self.tail.clear();
                self.has_uncommitted_words = false;
                let final_text = format_word_pieces(&self.committed, &[], &[], true);
                if !final_text.is_empty() {
                    self.has_speech = true;
                    self.last_emitted_full = final_text.clone();
                    return TurnStep::Submit(final_text);
                }
                TurnStep::Continue
            }
            AsrUpdate::Eou { p } => {
                if p >= EOU_PROB_THRESHOLD && self.has_speech {
                    self.end_hint_at = Some(elapsed);
                }
                TurnStep::Continue
            }
        }
    }

    pub fn finalize_after_finish(&mut self, updates: impl IntoIterator<Item = AsrUpdate>) -> Option<String> {
        for upd in updates {
            match upd {
                AsrUpdate::Commit(words) => {
                    self.committed.extend(words);
                    self.open.clear();
                    self.tail.clear();
                }
                AsrUpdate::Replace(words) => {
                    self.committed = words;
                    self.open.clear();
                    self.tail.clear();
                }
                AsrUpdate::Partial { open, tail } => {
                    self.open = open;
                    self.tail = tail;
                }
                AsrUpdate::Eou { .. } => {}
            }
        }
        let text = format_word_pieces(&self.committed, &self.open, &self.tail, true);
        (!text.is_empty()).then_some(text)
    }
}

#[derive(Clone, Debug)]
pub enum WorkerMessage {
    Downloading { pack_id: &'static str, progress: f32 },
    Loading,
    MicStarted,
    Level(f32),
    Partial(VoiceDraft),
    Processing,
    Final(String),
    Cancelled,
    Error(String),
}

#[cfg(feature = "voice-search")]
fn map_tinyasr_event(ev: tinyasr::Event) -> Option<AsrUpdate> {
    match ev {
        tinyasr::Event::Partial { open, tail } => Some(AsrUpdate::Partial {
            open: open.iter().map(WordPiece::from).collect(),
            tail: tail.iter().map(WordPiece::from).collect(),
        }),
        tinyasr::Event::Commit(words) => Some(AsrUpdate::Commit(words.iter().map(WordPiece::from).collect())),
        tinyasr::Event::Replace(words) => Some(AsrUpdate::Replace(words.iter().map(WordPiece::from).collect())),
        tinyasr::Event::Eou { p, .. } => Some(AsrUpdate::Eou { p }),
        tinyasr::Event::Language(_) => None,
    }
}

#[cfg(feature = "voice-search")]
struct WorkerTerminalGuard {
    tx: futures::channel::mpsc::UnboundedSender<WorkerMessage>,
    sent_terminal: bool,
}

#[cfg(feature = "voice-search")]
impl WorkerTerminalGuard {
    fn finish(mut self, msg: WorkerMessage) {
        self.sent_terminal = true;
        let _ = self.tx.unbounded_send(msg);
    }
}

#[cfg(feature = "voice-search")]
impl Drop for WorkerTerminalGuard {
    fn drop(&mut self) {
        if !self.sent_terminal {
            let _ = self.tx.unbounded_send(WorkerMessage::Cancelled);
        }
    }
}

/// Spawns the dedicated audio/ASR worker thread for one live voice-search turn.
#[cfg(feature = "voice-search")]
pub fn spawn_voice_session(
    pack_id: &'static str,
    asr_lang: &'static str,
    cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
    manual_stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    tx: futures::channel::mpsc::UnboundedSender<WorkerMessage>,
) {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::Instant;

    let _ = std::thread::Builder::new()
        .name("voice-search".into())
        .spawn(move || {
            let guard = WorkerTerminalGuard { tx: tx.clone(), sent_terminal: false };

            // 1. Download missing VAD or language pack on demand (before muting video or opening mic)
            if !super::models::is_pack_ready(pack_id) {
                let _ = tx.unbounded_send(WorkerMessage::Downloading { pack_id, progress: 0.0 });
                let mut last_pct = -1.0_f32;
                let tx_prog = tx.clone();
                if let Err(err) = super::models::ensure_downloaded(pack_id, &cancel, move |p| {
                    if (p - last_pct).abs() >= 0.01 || p >= 1.0 {
                        last_pct = p;
                        let _ = tx_prog.unbounded_send(WorkerMessage::Downloading { pack_id, progress: p });
                    }
                }) {
                    if cancel.load(Ordering::Relaxed) {
                        guard.finish(WorkerMessage::Cancelled);
                    } else {
                        guard.finish(WorkerMessage::Error(err.to_string()));
                    }
                    return;
                }
            }

            if cancel.load(Ordering::Relaxed) {
                guard.finish(WorkerMessage::Cancelled);
                return;
            }

            // 2. Load TinyASR models into RAM (fast no-op if already cached)
            let _ = tx.unbounded_send(WorkerMessage::Loading);
            let models = match super::models::get_or_load_models(pack_id) {
                Ok(m) => m,
                Err(err) => {
                    guard.finish(WorkerMessage::Error(format!(
                        "{}: {err}",
                        crate::i18n::t("Could not load voice model")
                    )));
                    return;
                }
            };

            if cancel.load(Ordering::Relaxed) {
                guard.finish(WorkerMessage::Cancelled);
                return;
            }

            // 3. Open microphone capture stream
            let (pcm_tx, pcm_rx) = std::sync::mpsc::sync_channel::<Vec<f32>>(128);
            let level_bits = Arc::new(AtomicU32::new(0.0_f32.to_bits()));
            let stream = match super::audio::start_mic_capture(pcm_tx, Arc::clone(&level_bits)) {
                Ok(s) => s,
                Err(err) => {
                    guard.finish(WorkerMessage::Error(err.to_string()));
                    return;
                }
            };

            let _ = tx.unbounded_send(WorkerMessage::MicStarted);

            // 4. Stream batched PCM chunks into TinyASR Session tuned for low-latency search queries
            let options = tinyasr::Options {
                beam: 2,
                low_cpu: true,
                ..Default::default()
            };
            let mut session = tinyasr::Session::new(&models, &[asr_lang], options);
            let mut tracker = TurnTracker::new();
            let mut smoother = LevelSmoother::new();
            let started = Instant::now();
            let mut last_level_sent_at = Instant::now() - Duration::from_millis(100);
            let mut last_level_sent_val = -1.0_f32;
            let mut last_partial_sent_at = Instant::now() - Duration::from_millis(100);
            let mut pending_partial: Option<VoiceDraft> = None;
            let mut batch_buf: Vec<f32> = Vec::with_capacity(super::audio::FRAME_SAMPLES_16K * 8);

            loop {
                if cancel.load(Ordering::Relaxed) {
                    drop(stream);
                    guard.finish(WorkerMessage::Cancelled);
                    return;
                }

                if manual_stop.load(Ordering::Relaxed) {
                    drop(stream);
                    let _ = tx.unbounded_send(WorkerMessage::Processing);
                    let final_updates = session.finish().into_iter().filter_map(map_tinyasr_event);
                    match tracker.finalize_after_finish(final_updates) {
                        Some(query) => guard.finish(WorkerMessage::Final(query)),
                        None => guard.finish(WorkerMessage::Cancelled),
                    }
                    return;
                }

                match pcm_rx.recv_timeout(Duration::from_millis(35)) {
                    Ok(first_chunk) => {
                        // Drain all queued microphone chunks into a single contiguous batch so
                        // TinyASR only performs one full-context re-decode at the latest edge.
                        batch_buf.clear();
                        batch_buf.extend_from_slice(&first_chunk);
                        while let Ok(more) = pcm_rx.try_recv() {
                            batch_buf.extend_from_slice(&more);
                        }
                        let elapsed = started.elapsed();
                        for ev in session.push(&batch_buf) {
                            if let Some(upd) = map_tinyasr_event(ev) {
                                match tracker.apply_update(elapsed, upd) {
                                    TurnStep::Partial(draft) => {
                                        if last_partial_sent_at.elapsed() >= Duration::from_millis(60) {
                                            last_partial_sent_at = Instant::now();
                                            pending_partial = None;
                                            let _ = tx.unbounded_send(WorkerMessage::Partial(draft));
                                        } else {
                                            pending_partial = Some(draft);
                                        }
                                    }
                                    TurnStep::Submit(query) => {
                                        drop(stream);
                                        guard.finish(WorkerMessage::Final(query));
                                        return;
                                    }
                                    TurnStep::Continue | TurnStep::NeedFinishAndSubmit | TurnStep::SilenceTimeout => {}
                                }
                            }
                        }
                    }
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                        drop(stream);
                        guard.finish(WorkerMessage::Error(
                            crate::i18n::t("Microphone stream stopped unexpectedly.").to_string(),
                        ));
                        return;
                    }
                }

                if let Some(draft) = pending_partial
                    .take()
                    .filter(|_| last_partial_sent_at.elapsed() >= Duration::from_millis(60))
                {
                    last_partial_sent_at = Instant::now();
                    let _ = tx.unbounded_send(WorkerMessage::Partial(draft));
                }

                let raw_rms = f32::from_bits(level_bits.load(Ordering::Relaxed));
                let smooth_level = smoother.update(raw_rms);
                if last_level_sent_at.elapsed() >= Duration::from_millis(45)
                    && (smooth_level - last_level_sent_val).abs() >= 0.02
                {
                    last_level_sent_at = Instant::now();
                    last_level_sent_val = smooth_level;
                    let _ = tx.unbounded_send(WorkerMessage::Level(smooth_level));
                }

                match tracker.tick(started.elapsed()) {
                    TurnStep::Submit(query) => {
                        drop(stream);
                        guard.finish(WorkerMessage::Final(query));
                        return;
                    }
                    TurnStep::NeedFinishAndSubmit => {
                        drop(stream);
                        let _ = tx.unbounded_send(WorkerMessage::Processing);
                        let final_updates = session.finish().into_iter().filter_map(map_tinyasr_event);
                        match tracker.finalize_after_finish(final_updates) {
                            Some(query) => guard.finish(WorkerMessage::Final(query)),
                            None => guard.finish(WorkerMessage::Cancelled),
                        }
                        return;
                    }
                    TurnStep::SilenceTimeout => {
                        drop(stream);
                        guard.finish(WorkerMessage::Error(
                            crate::i18n::t("No speech detected. Try speaking closer to your microphone.").to_string(),
                        ));
                        return;
                    }
                    TurnStep::Continue | TurnStep::Partial(_) => {}
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wp(text: &str, join: bool) -> WordPiece {
        WordPiece { text: text.to_string(), join }
    }

    #[test]
    fn voice_search_session_grace_window_allows_mid_sentence_pause_then_submits() {
        let mut tracker = TurnTracker::new();
        assert_eq!(
            tracker.apply_update(
                Duration::from_millis(400),
                AsrUpdate::Partial { open: vec![wp("cách", false)], tail: vec![wp("nấu", false)] }
            ),
            TurnStep::Partial(VoiceDraft {
                full: "cách nấu".into(),
                confirmed: "cách".into(),
                tentative: "nấu".into(),
            })
        );
        // Duplicate partial text does not emit redundant UI update
        assert_eq!(
            tracker.apply_update(
                Duration::from_millis(500),
                AsrUpdate::Partial { open: vec![wp("cách", false)], tail: vec![wp("nấu", false)] }
            ),
            TurnStep::Continue
        );
        // Early Commit on brief mid-sentence pause updates draft without immediately cutting off
        assert_eq!(
            tracker.apply_update(
                Duration::from_millis(900),
                AsrUpdate::Commit(vec![wp("Cách", false), wp("nấu", false)])
            ),
            TurnStep::Partial(VoiceDraft {
                full: "Cách nấu".into(),
                confirmed: "Cách nấu".into(),
                tentative: String::new(),
            })
        );
        assert_eq!(tracker.tick(Duration::from_millis(1250)), TurnStep::Continue);

        // User continues speaking within 850ms grace window -> seamlessly joins into same query
        assert_eq!(
            tracker.apply_update(
                Duration::from_millis(1300),
                AsrUpdate::Commit(vec![wp("phở", false), wp("bò.", false)])
            ),
            TurnStep::Partial(VoiceDraft {
                full: "Cách nấu phở bò.".into(),
                confirmed: "Cách nấu phở bò.".into(),
                tentative: String::new(),
            })
        );
        // After 850ms of quiet following the final Commit, submits cleaned query
        assert_eq!(tracker.tick(Duration::from_millis(2200)), TurnStep::Submit("Cách nấu phở bò".into()));
    }

    #[test]
    fn voice_search_session_triggers_finish_after_text_stability_or_high_eou() {
        // Case 1: High EOU probability + 850ms grace period triggers finish
        let mut t1 = TurnTracker::new();
        assert!(matches!(
            t1.apply_update(
                Duration::from_millis(900),
                AsrUpdate::Partial { open: vec![wp("lofi", false), wp("hip", false), wp("hop", false)], tail: vec![] }
            ),
            TurnStep::Partial(_)
        ));
        assert_eq!(t1.apply_update(Duration::from_millis(1100), AsrUpdate::Eou { p: 0.86 }), TurnStep::Continue);
        assert_eq!(t1.tick(Duration::from_millis(1600)), TurnStep::Continue);
        assert_eq!(t1.tick(Duration::from_millis(2000)), TurnStep::NeedFinishAndSubmit);

        // Case 2: Without EOU/Commit, 1.6s of unchanged text triggers fallback finish regardless of background fan noise
        let mut t2 = TurnTracker::new();
        assert!(matches!(
            t2.apply_update(
                Duration::from_millis(1000),
                AsrUpdate::Partial { open: vec![wp("rust", false), wp("gpui", false)], tail: vec![] }
            ),
            TurnStep::Partial(_)
        ));
        assert_eq!(t2.tick(Duration::from_millis(2400)), TurnStep::Continue);
        assert_eq!(t2.tick(Duration::from_millis(2650)), TurnStep::NeedFinishAndSubmit);
    }

    #[test]
    fn voice_search_session_times_out_after_10s_of_initial_silence_and_ignores_noise_only_commits() {
        let mut tracker = TurnTracker::new();
        // Punctuation-only noise burst must never submit an empty query
        assert_eq!(
            tracker.apply_update(Duration::from_secs(2), AsrUpdate::Commit(vec![wp(".", true)])),
            TurnStep::Continue
        );
        assert_eq!(tracker.tick(Duration::from_secs(9)), TurnStep::Continue);
        assert_eq!(tracker.tick(Duration::from_millis(10_100)), TurnStep::SilenceTimeout);
    }

    #[test]
    fn voice_search_session_manual_finish_flushes_open_words_or_cancels_if_empty() {
        let mut t_with_words = TurnTracker::new();
        let _ = t_with_words.apply_update(
            Duration::from_millis(500),
            AsrUpdate::Partial { open: vec![wp("nhạc", false)], tail: vec![wp("trẻ", false)] },
        );
        assert_eq!(
            t_with_words.finalize_after_finish([AsrUpdate::Commit(vec![wp("Nhạc", false), wp("trẻ.", false)])]),
            Some("Nhạc trẻ".into())
        );

        let mut t_empty = TurnTracker::new();
        assert_eq!(t_empty.finalize_after_finish([]), None);
    }

    #[test]
    fn level_smoother_rises_and_decays_monotonically_within_unit_bounds() {
        let mut s = LevelSmoother::new();
        let a = s.update(0.15);
        let b = s.update(0.15);
        assert!(a > 0.0 && b > a && b <= 1.0);
        let c = s.update(0.0);
        let d = s.update(0.0);
        assert!(c < b && d < c && d >= 0.0);
    }
}
