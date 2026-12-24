//! Long-form chunked decoding, shared by a live recording and a batch clip:
//! both cut the same audio at the same pauses and decode it the same way.

use std::ops::Range;
use std::time::Instant;

use log::info;
use transcribe_cpp::Transcript;

use super::{RunSetup, TranscriptionManager};
use crate::audio_toolkit::chunking::Chunker;
use crate::engine_supervisor::{CancelMark, EngineError, LoadedInfo};
use crate::language_detection::Plan;
use crate::managers::audio::create_detector;
use crate::settings::{AppSettings, VadBackend};
use crate::voicy::voice::VoiceCheck;

/// How a chunked decode's runs are set up: known up front (a whole clip), or
/// once the first chunk's audio can pick the language (a live recording).
pub(super) enum ChunkSetup {
    Ready(Box<RunSetup>),
    Pending(Box<PendingSetup>),
}

/// What a chunked decode's setup is resolved from.
pub(super) struct PendingSetup {
    pub plan: Plan,
    pub info: LoadedInfo,
    pub settings: AppSettings,
}

impl ChunkSetup {
    /// The setup, resolving a pending one with `audio`.
    fn resolve(&mut self, tm: &TranscriptionManager, audio: &[f32]) -> &RunSetup {
        if let Self::Pending(pending) = self {
            let setup = tm.setup_for(&pending.info, &pending.settings, &pending.plan, audio);
            *self = Self::Ready(Box::new(setup));
        }
        match self {
            Self::Ready(setup) => setup,
            Self::Pending(_) => unreachable!("resolved above"),
        }
    }
}

/// One decoded chunk.
struct Chunk {
    /// None when nothing in it was the user speaking.
    transcript: Option<Transcript>,
    /// Where it is in the recording, and what of it was decoded.
    range: Range<usize>,
    decoded: Vec<Range<usize>>,
    /// Kept while someone else's voice is around: the voice check may see it
    /// differently once it has heard the whole recording.
    audio: Vec<f32>,
}

/// Less of a chunk than this is a sliver left between cuts, not a word.
const MIN_DECODE: usize = 16_000 / 4;

/// Cuts audio at pauses as it arrives and decodes each chunk once its cut is
/// certain, so a recording has only its last chunk left when it stops.
pub(super) struct ChunkedDecode<'a> {
    tm: &'a TranscriptionManager,
    /// Every chunk's run stops with one cancel.
    mark: CancelMark,
    setup: ChunkSetup,
    model_id: String,
    chunker: Chunker,
    chunks: Vec<Chunk>,
    /// Cuts out other people's speech before a chunk is decoded.
    voice: Option<VoiceCheck>,
    /// The first run that failed or was cancelled; nothing more is decoded
    /// after it.
    failure: Option<EngineError>,
    /// A recording that is still going, whose finished passages can be
    /// edited ahead.
    live: bool,
}

impl<'a> ChunkedDecode<'a> {
    pub(super) fn new(
        tm: &'a TranscriptionManager,
        mark: CancelMark,
        setup: ChunkSetup,
        model_id: &str,
        backend: VadBackend,
        voice: Option<VoiceCheck>,
    ) -> Self {
        // The VAD is only loaded if the audio turns out long enough to cut.
        let app_handle = tm.app_handle.clone();
        Self {
            tm,
            mark,
            setup,
            model_id: model_id.to_string(),
            // Voicy: small chunks, so a long dictation is mostly decoded
            // while it's still being spoken.
            chunker: Chunker::dictation(Box::new(move || create_detector(backend, &app_handle))),
            chunks: Vec::new(),
            voice,
            failure: None,
            live: true,
        }
    }

    /// A whole clip's chunks, decoded in order, and the setup they ran with.
    pub(super) fn decode_clip(
        tm: &'a TranscriptionManager,
        mark: CancelMark,
        setup: ChunkSetup,
        audio: Vec<f32>,
        model_id: &str,
        backend: VadBackend,
    ) -> Result<(Vec<Transcript>, RunSetup), EngineError> {
        let mut decode = Self::new(tm, mark, setup, model_id, backend, None);
        decode.live = false;
        decode.push(audio);
        decode.finish()
    }

    /// Samples pushed so far.
    pub(super) fn samples(&self) -> usize {
        self.chunker.samples()
    }

    /// Chunks decoded so far.
    pub(super) fn decoded(&self) -> usize {
        self.chunks.len()
    }

    /// Whether a failure already ended the decode; [`finish`](Self::finish)
    /// reports it.
    pub(super) fn failed(&self) -> bool {
        self.failure.is_some()
    }

    /// Adds audio, decoding each chunk it makes certain.
    pub(super) fn push(&mut self, pcm: Vec<f32>) {
        if self.failure.is_some() {
            return;
        }
        if let Some(voice) = &mut self.voice {
            voice.push(&pcm);
        }
        let chunks = self.chunker.push(pcm);
        let before = self.chunks.len();
        self.decode(chunks);
        if self.live && self.chunks.len() > before {
            self.edit_ahead();
        }
    }

    /// Hands the text so far, as the finished recording would have it, to
    /// the formatter.
    fn edit_ahead(&self) {
        let ChunkSetup::Ready(setup) = &self.setup else {
            return;
        };
        let done: Vec<Transcript> = self
            .chunks
            .iter()
            .filter_map(|chunk| chunk.transcript.clone())
            .collect();
        let settings = crate::settings::get_settings(&self.tm.app_handle);
        let text = super::text_so_far(setup, done, &settings);
        crate::voicy::passages::ahead(&self.tm.app_handle, text);
    }

    /// Decodes what is left. Every chunk's transcript in order and the setup
    /// they ran with, or the run that failed or was cancelled.
    pub(super) fn finish(mut self) -> Result<(Vec<Transcript>, RunSetup), EngineError> {
        if self.failure.is_none() {
            if let Some(voice) = &mut self.voice {
                voice.finish();
            }
            let chunks = self.chunker.finish();
            self.decode(chunks);
            self.decode_changed();
        }
        if let Some(failure) = self.failure {
            return Err(failure);
        }
        if let Some(voice) = &self.voice {
            voice.learn();
        }
        if self.chunks.len() > 1 {
            info!(
                "Decoded {:.1}s of audio in {} chunks",
                self.samples() as f64 / 16_000.0,
                self.chunks.len()
            );
        }
        // No chunk at all (no audio) still needs a setup to finish with.
        self.setup.resolve(self.tm, &[]);
        let ChunkSetup::Ready(setup) = self.setup else {
            unreachable!("resolved above")
        };
        let transcripts = self
            .chunks
            .into_iter()
            .filter_map(|chunk| chunk.transcript)
            .collect();
        Ok((transcripts, *setup))
    }

    fn decode(&mut self, chunks: Vec<Vec<f32>>) {
        for audio in chunks {
            let start = self.chunks.last().map_or(0, |chunk| chunk.range.end);
            let range = start..start + audio.len();
            let mine = match &self.voice {
                Some(voice) => voice.mine(range.clone()),
                None => vec![range.clone()],
            };
            let doubts = self.voice.as_ref().is_some_and(|v| v.doubts(&range));
            let (transcript, audio) = if doubts {
                (self.run(select(&audio, &range, &mine)), audio)
            } else {
                (self.run(audio), Vec::new())
            };
            if self.failure.is_some() {
                return;
            }
            self.chunks.push(Chunk {
                transcript,
                range,
                decoded: mine,
                audio,
            });
        }
    }

    /// Decodes again the chunks whose cuts changed now that the voice check
    /// has heard everything. Rare: only when a recording crosses the line
    /// between "someone else talked too" and "this doesn't sound like you".
    fn decode_changed(&mut self) {
        let Some(voice) = &self.voice else { return };
        let changed: Vec<(usize, Vec<Range<usize>>)> = self
            .chunks
            .iter()
            .enumerate()
            .map(|(i, chunk)| (i, voice.mine(chunk.range.clone())))
            .filter(|(i, mine)| {
                !self.chunks[*i].audio.is_empty() && *mine != self.chunks[*i].decoded
            })
            .collect();
        for (i, mine) in changed {
            if self.failure.is_some() {
                return;
            }
            let chunk = &self.chunks[i];
            let audio = select(&chunk.audio, &chunk.range, &mine);
            let transcript = self.run(audio);
            self.chunks[i].transcript = transcript;
            self.chunks[i].decoded = mine;
        }
    }

    /// One run. None when there's too little audio, or when it failed.
    fn run(&mut self, audio: Vec<f32>) -> Option<Transcript> {
        if self.failure.is_some() || (audio.len() < MIN_DECODE && self.voice.is_some()) {
            return None;
        }
        // The first chunk picks the language for every chunk.
        let run_options = self.setup.resolve(self.tm, &audio).run_options.clone();
        let audio_secs = audio.len() as f64 / 16_000.0;
        let started = Instant::now();
        match self
            .tm
            .run_batch(self.mark, audio, &run_options, &self.model_id)
        {
            Ok(transcript) => {
                // Real-time factor: audio seconds decoded per second of
                // wall clock. Floored so a near-instant decode reports a
                // large factor instead of infinity.
                let elapsed_secs = started.elapsed().as_secs_f64().max(1e-6);
                info!(
                    "Decoded long-form chunk {} ({:.1}s of audio) in {:.2}s ({:.0}x real time)",
                    self.chunks.len() + 1,
                    audio_secs,
                    elapsed_secs,
                    audio_secs / elapsed_secs
                );
                Some(transcript)
            }
            Err(e) => {
                info!("Chunk decoding stopped: {}", e);
                self.failure = Some(e);
                None
            }
        }
    }
}

/// The parts `mine` of a chunk's `audio`, which is `range` of the recording.
fn select(audio: &[f32], range: &Range<usize>, mine: &[Range<usize>]) -> Vec<f32> {
    mine.iter()
        .flat_map(|r| audio[r.start - range.start..r.end - range.start].iter())
        .copied()
        .collect()
}
