//! Voice focus: when someone else talks near the mic while you dictate, their
//! speech is cut out before the final transcript.
//!
//! Voicy learns your voice from your own dictations (no setup): a small
//! speaker-recognition model (CAM++, 3D-Speaker, Apache-2.0, ~30 MB, CPU)
//! turns 2 s of speech into a voiceprint, and your profile is the average of
//! the voiceprints of your first dictations, kept up to date afterwards.
//!
//! Every 2 s window (1 s apart) is compared with the
//! profile. A stretch is cut only when every window covering it sounds like
//! someone else and it lasts at least a second, so audio where you might be
//! speaking is always kept. Measured on real dictations: your own windows
//! score 0.29-0.67, other voices -0.08-0.20, and you with another voice just
//! as loud on top 0.10-0.43 (so overlapping speech is kept, and the speech
//! model follows the louder, nearer voice).
//!
//! The check runs while you talk, ahead of transcription, so nothing has to be
//! transcribed twice and stopping waits for one window at most.

use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use log::{debug, info, warn};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

pub const MODEL_URL: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/speaker-recongition-models/3dspeaker_speech_campplus_sv_en_voxceleb_16k.onnx";
pub const MODEL_SHA256: &str = "98daf9bcf1c8abf3db374fec4c27a5eda7c58705bb3f180d057b085a72a88bb5";
const MODEL_FILE: &str = "voice-campplus-en.onnx";
const PROFILE_FILE: &str = "voice-profile.json";

const RATE: usize = 16_000;
const WINDOW: usize = 2 * RATE;
const HOP: usize = RATE;
/// Decisions are made per quarter second.
const BLOCK: usize = RATE / 4;
/// A window scoring below this sounds like someone else.
const OTHER: f32 = 0.22;
/// A window scoring above this is surely you: used to keep the profile fresh.
const SURE: f32 = 0.40;
/// A cut must be at least this long (in blocks), so it's never choppy.
const MIN_CUT_BLOCKS: usize = 4;
/// Dictations to learn from before anything is cut.
const LEARN_FIRST: u32 = 5;
/// The profile follows your voice slowly: newer dictations weigh as much as
/// this many old ones together.
const MEMORY: u32 = 50;

pub fn model_path(app: &AppHandle) -> Option<PathBuf> {
    Some(
        app.path()
            .app_data_dir()
            .ok()?
            .join("models")
            .join(MODEL_FILE),
    )
}

/// Off while a test replays a recording: it was learned from already.
static LEARNING: AtomicBool = AtomicBool::new(true);

/// Leaves the voice profile as it is until the program ends.
pub fn stop_learning() {
    LEARNING.store(false, Ordering::Relaxed);
}

fn profile_path(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().app_data_dir().ok()?.join(PROFILE_FILE))
}

/// The speaker model, loaded on first use.
struct Engine {
    session: ort::session::Session,
    _env: ort::environment::Environment,
}

static ENGINE: Mutex<Option<Engine>> = Mutex::new(None);

fn load(path: &Path) -> Result<Engine, String> {
    let env = ort::init()
        .with_name("voicy-voice")
        .build()
        .map_err(|e| e.to_string())?;
    let session = ort::session::Session::builder(&env)
        .map_err(|e| e.to_string())?
        .with_intra_threads(2)
        .map_err(|e| e.to_string())?
        .commit_from_file(path)
        .map_err(|e| e.to_string())?;
    Ok(Engine { session, _env: env })
}

/// A unit-length voiceprint of `samples` (16 kHz mono, -1..1).
fn embed(engine: &mut Engine, samples: &[f32]) -> Result<Vec<f32>, String> {
    // 80 log-mel bins, mean-normalized over time: what CAM++ was trained on.
    let data = fbank(samples);
    let frames = data.len() / MEL_BINS;
    if frames == 0 {
        return Err("too short".into());
    }
    let input = ort::value::Tensor::from_array(([1usize, frames, MEL_BINS], data))
        .map_err(|e| e.to_string())?;
    let outputs = engine
        .session
        .run(ort::inputs!["x" => input])
        .map_err(|e| e.to_string())?;
    let (_, emb) = outputs["embedding"]
        .try_extract_tensor::<f32>()
        .map_err(|e| e.to_string())?;
    Ok(unit(emb.to_vec()))
}

const MEL_BINS: usize = 80;
const FRAME: usize = 400; // 25 ms
const SHIFT: usize = 160; // 10 ms
const FFT: usize = 512;

/// Kaldi-style log-mel filterbank features (kaldi-native-fbank defaults:
/// no dither, DC removed, pre-emphasis 0.97, Povey window, power spectrum,
/// 80 bins from 20 Hz to 8 kHz, edges snipped), minus their mean over time.
/// Row-major: frames x 80.
fn fbank(samples: &[f32]) -> Vec<f32> {
    use rustfft::{num_complex::Complex32, FftPlanner};
    use std::sync::OnceLock;

    if samples.len() < FRAME {
        return Vec::new();
    }
    /// The Povey window, and per mel bin its (FFT bin, weight) pairs.
    type Tables = (Vec<f32>, Vec<Vec<(usize, f32)>>);
    static TABLES: OnceLock<Tables> = OnceLock::new();
    let (window, banks) = TABLES.get_or_init(|| {
        let window = (0..FRAME)
            .map(|i| {
                let a = 2.0 * std::f64::consts::PI * i as f64 / (FRAME - 1) as f64;
                (0.5 - 0.5 * a.cos()).powf(0.85) as f32
            })
            .collect();
        let mel = |f: f64| 1127.0 * (1.0 + f / 700.0).ln();
        let (lo, hi) = (mel(20.0), mel(RATE as f64 / 2.0));
        let delta = (hi - lo) / (MEL_BINS + 1) as f64;
        let bin_hz = RATE as f64 / FFT as f64;
        let banks = (0..MEL_BINS)
            .map(|m| {
                let (left, center, right) = (
                    lo + m as f64 * delta,
                    lo + (m + 1) as f64 * delta,
                    lo + (m + 2) as f64 * delta,
                );
                (0..FFT / 2)
                    .filter_map(|i| {
                        let f = mel(bin_hz * i as f64);
                        if f <= left || f >= right {
                            return None;
                        }
                        let w = if f <= center {
                            (f - left) / (center - left)
                        } else {
                            (right - f) / (right - center)
                        };
                        Some((i, w as f32))
                    })
                    .collect()
            })
            .collect();
        (window, banks)
    });

    let fft = FftPlanner::<f32>::new().plan_fft_forward(FFT);
    let frames = 1 + (samples.len() - FRAME) / SHIFT;
    let mut out = Vec::with_capacity(frames * MEL_BINS);
    let mut buf = vec![Complex32::new(0.0, 0.0); FFT];
    let mut frame = [0f32; FRAME];
    let mut power = vec![0f32; FFT / 2];
    for f in 0..frames {
        frame.copy_from_slice(&samples[f * SHIFT..f * SHIFT + FRAME]);
        let mean = frame.iter().sum::<f32>() / FRAME as f32;
        frame.iter_mut().for_each(|x| *x -= mean);
        for i in (1..FRAME).rev() {
            frame[i] -= 0.97 * frame[i - 1];
        }
        frame[0] -= 0.97 * frame[0];
        for (i, c) in buf.iter_mut().enumerate() {
            *c = Complex32::new(if i < FRAME { frame[i] * window[i] } else { 0.0 }, 0.0);
        }
        fft.process(&mut buf);
        for (p, c) in power.iter_mut().zip(&buf) {
            *p = c.norm_sqr();
        }
        for bank in banks {
            let e: f32 = bank.iter().map(|&(i, w)| power[i] * w).sum();
            out.push(e.max(f32::EPSILON).ln());
        }
    }
    let mut mean = [0f32; MEL_BINS];
    for row in out.chunks(MEL_BINS) {
        mean.iter_mut().zip(row).for_each(|(m, v)| *m += v);
    }
    mean.iter_mut().for_each(|m| *m /= frames as f32);
    for row in out.chunks_mut(MEL_BINS) {
        row.iter_mut().zip(&mean).for_each(|(v, m)| *v -= m);
    }
    out
}

fn unit(mut v: Vec<f32>) -> Vec<f32> {
    let n = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-9);
    v.iter_mut().for_each(|x| *x /= n);
    v
}

fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

#[derive(Serialize, Deserialize, Default)]
struct Profile {
    /// Sum of the voiceprints learned so far (direction = your voice).
    sum: Vec<f32>,
    count: u32,
}

impl Profile {
    fn load(path: &Path) -> Self {
        std::fs::read(path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    fn save(&self, path: &Path) {
        if let Ok(json) = serde_json::to_vec(self) {
            let _ = std::fs::write(path, json);
        }
    }

    fn voice(&self) -> Vec<f32> {
        unit(self.sum.clone())
    }

    fn learn(&mut self, print: &[f32]) {
        if self.sum.len() != print.len() {
            self.sum = vec![0.0; print.len()];
            self.count = 0;
        }
        if self.count >= MEMORY {
            let keep = (MEMORY - 1) as f32 / MEMORY as f32;
            self.sum.iter_mut().for_each(|x| *x *= keep);
        } else {
            self.count += 1;
        }
        self.sum.iter_mut().zip(print).for_each(|(s, p)| *s += p);
    }
}

/// Window start offsets covering all of `len` samples.
#[cfg(test)]
fn window_starts(len: usize) -> Vec<usize> {
    if len < WINDOW {
        return Vec::new();
    }
    let mut starts: Vec<usize> = (0..=len - WINDOW).step_by(HOP).collect();
    if starts.last() != Some(&(len - WINDOW)) {
        starts.push(len - WINDOW);
    }
    starts
}

/// Which quarter-second blocks are someone else: every window over the block
/// scored below `OTHER`, in a run of at least `MIN_CUT_BLOCKS`.
fn foreign_blocks(len: usize, starts: &[usize], scores: &[f32]) -> Vec<bool> {
    let blocks = len.div_ceil(BLOCK);
    let mut best = vec![f32::MIN; blocks];
    for (&start, &score) in starts.iter().zip(scores) {
        let first = start / BLOCK;
        let last = ((start + WINDOW).div_ceil(BLOCK)).min(blocks);
        for b in &mut best[first..last] {
            *b = b.max(score);
        }
    }
    // Audio no window has reached yet isn't anyone's.
    let mut cut: Vec<bool> = best.iter().map(|&s| s > f32::MIN && s < OTHER).collect();
    // Drop runs too short to be a whole phrase.
    let mut i = 0;
    while i < blocks {
        if !cut[i] {
            i += 1;
            continue;
        }
        let run_end = (i..blocks).find(|&j| !cut[j]).unwrap_or(blocks);
        if run_end - i < MIN_CUT_BLOCKS {
            cut[i..run_end].iter_mut().for_each(|c| *c = false);
        }
        i = run_end;
    }
    cut
}

/// The voice check of one recording. Audio is checked as it arrives, so by the
/// time you stop there is at most one window left to look at, and each chunk
/// is transcribed without other people's speech the first time.
pub struct VoiceCheck {
    /// Your voiceprint; None while Voicy is still learning your voice.
    voice: Option<Vec<f32>>,
    profile_path: PathBuf,
    /// Audio from `from` on: what the next windows still need.
    tail: Vec<f32>,
    from: usize,
    len: usize,
    starts: Vec<usize>,
    prints: Vec<Vec<f32>>,
    scores: Vec<f32>,
    /// A window failed: nothing is cut from here on.
    broken: bool,
}

impl VoiceCheck {
    /// None when voice focus is off or its model isn't downloaded yet.
    pub fn begin(app: &AppHandle) -> Option<Self> {
        if !super::config::get(app).voice_focus {
            return None;
        }
        let (model, profile_path) = (model_path(app)?, profile_path(app)?);
        if !model.exists() {
            return None;
        }
        let mut engine = ENGINE.lock().ok()?;
        if engine.is_none() {
            match load(&model) {
                Ok(loaded) => *engine = Some(loaded),
                Err(e) => {
                    warn!("Voice focus: couldn't load the voice model: {e}");
                    return None;
                }
            }
        }
        let profile = Profile::load(&profile_path);
        let voice = (profile.count >= LEARN_FIRST).then(|| profile.voice());
        Some(Self::with(voice, profile_path))
    }

    fn with(voice: Option<Vec<f32>>, profile_path: PathBuf) -> Self {
        Self {
            voice,
            profile_path,
            tail: Vec::new(),
            from: 0,
            len: 0,
            starts: Vec::new(),
            prints: Vec::new(),
            scores: Vec::new(),
            broken: false,
        }
    }

    /// Adds audio and checks every window it completes.
    pub fn push(&mut self, pcm: &[f32]) {
        self.tail.extend_from_slice(pcm);
        self.len += pcm.len();
        loop {
            let start = self.starts.last().map_or(0, |s| s + HOP);
            if start + WINDOW > self.len || self.broken {
                break;
            }
            self.check(start);
            // Keep a whole window behind: the last one ends at the very end.
            let keep_from = (start + HOP).min(self.len.saturating_sub(WINDOW));
            if keep_from > self.from {
                self.tail.drain(..keep_from - self.from);
                self.from = keep_from;
            }
        }
    }

    /// Checks the window ending at the last sample. Call once, at the end.
    pub fn finish(&mut self) {
        if self.len >= WINDOW && !self.broken {
            let start = self.len - WINDOW;
            if self.starts.last() != Some(&start) {
                self.check(start);
            }
        }
    }

    fn check(&mut self, start: usize) {
        let at = start - self.from;
        let print = ENGINE
            .lock()
            .map_err(|e| e.to_string())
            .and_then(|mut engine| {
                let engine = engine.as_mut().ok_or("the voice model isn't loaded")?;
                embed(engine, &self.tail[at..at + WINDOW])
            });
        match print {
            Ok(print) => self.record(start, print),
            Err(e) => {
                warn!("Voice focus: {e}");
                self.broken = true;
            }
        }
    }

    fn record(&mut self, start: usize, print: Vec<f32>) {
        if let Some(voice) = &self.voice {
            self.scores.push(dot(&print, voice));
        }
        self.starts.push(start);
        self.prints.push(print);
    }

    /// Which quarter-second blocks of the audio so far are someone else.
    /// Nothing is, while the profile can't be trusted for this recording:
    /// mostly "someone else" usually means a new mic or a cold, not a crowd.
    fn foreign(&self) -> Vec<bool> {
        let blocks = self.len.div_ceil(BLOCK);
        if self.broken || self.scores.is_empty() {
            return vec![false; blocks];
        }
        let cut = foreign_blocks(self.len, &self.starts, &self.scores);
        if cut.iter().filter(|&&c| c).count() * 10 > cut.len() * 7 {
            return vec![false; blocks];
        }
        cut
    }

    /// Whether anything in `range` sounded like someone else, trusted or not.
    pub fn doubts(&self, range: &Range<usize>) -> bool {
        !self.broken
            && !self.scores.is_empty()
            && foreign_blocks(self.len, &self.starts, &self.scores)
                .iter()
                .enumerate()
                .any(|(b, cut)| *cut && b * BLOCK < range.end && (b + 1) * BLOCK > range.start)
    }

    /// The stretches of `range` (in samples of the recording) that are you.
    /// Only final for a range that ends a whole window before the audio does,
    /// or after [`finish`](Self::finish).
    pub fn mine(&self, range: Range<usize>) -> Vec<Range<usize>> {
        let cut = self.foreign();
        let mut kept: Vec<Range<usize>> = Vec::new();
        for (b, cut) in cut.iter().enumerate().skip(range.start / BLOCK) {
            let start = (b * BLOCK).max(range.start);
            let end = ((b + 1) * BLOCK).min(range.end);
            if start >= range.end {
                break;
            }
            if *cut {
                continue;
            }
            match kept.last_mut() {
                Some(last) if last.end == start => last.end = end,
                _ => kept.push(start..end),
            }
        }
        kept
    }

    /// Learns from this recording: your voice at first, then only from
    /// windows that are surely you. Call after [`finish`](Self::finish).
    pub fn learn(&self) {
        if self.prints.is_empty() || self.broken || !LEARNING.load(Ordering::Relaxed) {
            return;
        }
        let mean = |prints: &[&Vec<f32>]| {
            let sum = prints
                .iter()
                .fold(vec![0.0; prints[0].len()], |acc: Vec<f32>, p| {
                    acc.iter().zip(p.iter()).map(|(a, b)| a + b).collect()
                });
            unit(sum)
        };
        let mut profile = Profile::load(&self.profile_path);
        if self.voice.is_none() {
            profile.learn(&mean(&self.prints.iter().collect::<Vec<_>>()));
            profile.save(&self.profile_path);
            info!(
                "Voice focus: learning your voice ({}/{LEARN_FIRST} dictations)",
                profile.count
            );
            return;
        }
        debug!(
            "Voice focus: scores {:?}",
            self.scores
                .iter()
                .map(|s| (s * 100.0).round() / 100.0)
                .collect::<Vec<_>>()
        );
        let sure: Vec<&Vec<f32>> = self
            .prints
            .iter()
            .zip(&self.scores)
            .filter(|(_, s)| **s >= SURE)
            .map(|(p, _)| p)
            .collect();
        if sure.len() * 2 >= self.prints.len() && !sure.is_empty() {
            profile.learn(&mean(&sure));
            profile.save(&self.profile_path);
        }
        let cut = self.foreign().iter().filter(|&&c| c).count();
        if cut > 0 {
            info!(
                "Voice focus: cut {:.1}s of someone else's speech",
                (cut * BLOCK) as f32 / RATE as f32
            );
        }
    }
}

/// Your part of a whole recording, or None when all of it is kept.
pub fn keep_my_voice(app: &AppHandle, samples: &[f32]) -> Option<Vec<f32>> {
    let mut check = VoiceCheck::begin(app)?;
    check.push(samples);
    check.finish();
    check.learn();
    let mine = check.mine(0..samples.len());
    let kept: usize = mine.iter().map(ExactSizeIterator::len).sum();
    (kept < samples.len()).then(|| {
        mine.into_iter()
            .flat_map(|r| samples[r].iter().copied())
            .collect()
    })
}

/// Forget the learned voice (Style page); Voicy learns it again from the next
/// dictations.
pub fn reset_profile(app: &AppHandle) {
    if let Some(p) = profile_path(app) {
        let _ = std::fs::remove_file(p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_cover_the_whole_recording() {
        assert!(window_starts(WINDOW - 1).is_empty());
        assert_eq!(window_starts(WINDOW), vec![0]);
        let s = window_starts(5 * RATE + RATE / 2);
        assert_eq!(s.first(), Some(&0));
        assert_eq!(s.last(), Some(&(5 * RATE + RATE / 2 - WINDOW)));
    }

    #[test]
    fn only_long_stretches_where_every_window_is_someone_else_are_cut() {
        let len = 8 * RATE;
        let starts = window_starts(len);
        // You, then 3 s of someone else, then you.
        let scores: Vec<f32> = starts
            .iter()
            .map(|&s| {
                if (2 * RATE..5 * RATE).contains(&s) {
                    0.05
                } else {
                    0.5
                }
            })
            .collect();
        let cut = foreign_blocks(len, &starts, &scores);
        let secs = cut.iter().filter(|&&c| c).count() as f32 / 4.0;
        assert!(secs >= 1.0 && secs <= 3.0, "{secs}");
        // Your speech at either end is kept.
        assert!(!cut[0] && !cut[cut.len() - 1]);

        // One doubtful window (overlapping speech) alone never cuts.
        let mut one = vec![0.5; starts.len()];
        one[3] = 0.1;
        assert!(!foreign_blocks(len, &starts, &one).iter().any(|&c| c));
    }

    /// A check whose windows score `score(start)`, without the model.
    fn scored(len: usize, score: impl Fn(usize) -> f32) -> VoiceCheck {
        let mut check = VoiceCheck::with(Some(vec![1.0]), PathBuf::new());
        check.len = len;
        for start in window_starts(len) {
            check.record(start, vec![score(start)]);
        }
        check
    }

    #[test]
    fn a_chunk_keeps_only_your_stretches() {
        // You, someone else from 4 s to 12 s, you again.
        let other = |s: usize| (4 * RATE..=10 * RATE).contains(&s);
        let check = scored(20 * RATE, |s| if other(s) { 0.05 } else { 0.5 });
        let kept = check.mine(0..20 * RATE);
        assert_eq!(kept.len(), 2, "{kept:?}");
        assert_eq!((kept[0].start, kept[1].end), (0, 20 * RATE));
        assert!(kept[0].end >= 4 * RATE && kept[1].start <= 12 * RATE);
        // The same stretches come back chunk by chunk, at any cut.
        let cut = 7 * RATE + 123;
        let mut parts = check.mine(0..cut);
        parts.extend(check.mine(cut..20 * RATE));
        assert_eq!(parts, kept);
    }

    #[test]
    fn a_recording_that_sounds_nothing_like_you_is_kept() {
        let check = scored(10 * RATE, |_| 0.05);
        assert_eq!(check.mine(0..10 * RATE), vec![0..10 * RATE]);
    }

    #[test]
    fn profile_follows_the_voice_slowly() {
        let mut p = Profile::default();
        for _ in 0..(MEMORY + 10) {
            p.learn(&[1.0, 0.0]);
        }
        assert_eq!(p.count, MEMORY);
        p.learn(&[0.0, 1.0]);
        let v = p.voice();
        assert!(v[0] > 0.9 && v[1] > 0.0);
    }
}

#[cfg(test)]
mod live {
    use super::*;

    fn read(path: &str) -> Vec<f32> {
        let mut r = hound::WavReader::open(path).unwrap();
        match r.spec().sample_format {
            hound::SampleFormat::Float => r.samples::<f32>().map(Result::unwrap).collect(),
            hound::SampleFormat::Int => r
                .samples::<i16>()
                .map(|s| s.unwrap() as f32 / 32768.0)
                .collect(),
        }
    }

    /// Same audio as the Python prototype (voicy-train scratch parity.py):
    /// VOICY_VOICE_MODEL=... VOICY_VOICE_ME=a.wav VOICY_VOICE_ME2=b.wav
    /// VOICY_VOICE_OTHER=c.wav cargo test --release --lib voice_live -- --ignored --nocapture
    #[test]
    #[ignore]
    fn voice_live() {
        let var = |k: &str| std::env::var(k).unwrap();
        let me = read(&var("VOICY_VOICE_ME"));
        let feats = fbank(&me[..WINDOW]);
        println!(
            "rs frames ({}, 80) f[0][:4] {:?} f[50][40:44] {:?}",
            feats.len() / 80,
            &feats[..4],
            &feats[50 * 80 + 40..50 * 80 + 44]
        );
        let mut engine = load(Path::new(&var("VOICY_VOICE_MODEL"))).unwrap();
        let e = embed(&mut engine, &me[..WINDOW]).unwrap();
        println!("rs emb[:5] {:?}", &e[..5]);
        let me2 = read(&var("VOICY_VOICE_ME2"));
        let other = read(&var("VOICY_VOICE_OTHER"));
        let t = std::time::Instant::now();
        let e2 = embed(&mut engine, &me2[..WINDOW]).unwrap();
        println!("one window: {:?}", t.elapsed());
        let eo = embed(&mut engine, &other[..WINDOW]).unwrap();
        println!(
            "me vs me {:.2}, me vs other {:.2}",
            dot(&e, &e2),
            dot(&e, &eo)
        );

        // Profile from other recordings, then: you, 3 s of someone else, you.
        let mut profile = Profile::default();
        for p in var("VOICY_VOICE_ENROLL").split(';') {
            let x = read(p);
            if x.len() >= WINDOW {
                profile.learn(&embed(&mut engine, &x[..WINDOW]).unwrap());
            }
        }
        let mut rec = me[..4 * RATE].to_vec();
        let other_at = rec.len();
        rec.extend_from_slice(&other[..3 * RATE]);
        rec.extend_from_slice(&me2[..4 * RATE]);
        let starts = window_starts(rec.len());
        let voice = profile.voice();
        let scores: Vec<f32> = starts
            .iter()
            .map(|&s| dot(&embed(&mut engine, &rec[s..s + WINDOW]).unwrap(), &voice))
            .collect();
        let cut = foreign_blocks(rec.len(), &starts, &scores);
        let shown: String = cut.iter().map(|&c| if c { 'X' } else { '.' }).collect();
        println!("scores {scores:.2?}");
        println!(
            "cut (quarter seconds; other voice at {}..{}): {shown}",
            other_at / BLOCK,
            (other_at + 3 * RATE) / BLOCK
        );
        assert!(cut.iter().any(|&c| c), "nothing cut");
        assert!(
            !cut[..other_at / BLOCK].iter().any(|&c| c),
            "cut your speech"
        );
    }
}
