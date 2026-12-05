//! A cheap check for a generation that went wrong: far less speech than its text needs (cut
//! short, or mostly silence), far more (babbling, often words of the cloned recording), or no end
//! of speech. A chunk that fails it is generated again, up to `COLLAPSE_RETRIES` times, and the
//! best attempt is kept.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

const FRAME_SECONDS: f64 = 0.02;
/// Frames under this level are silence: the models' pauses fall under -60 dBFS, their speech
/// mostly above -45.
const SILENCE_DBFS: f32 = -50.0;

/// What a generated chunk sounds like, measured.
#[derive(Debug, Clone, PartialEq)]
pub struct Measure {
    /// Seconds of 20 ms frames above `SILENCE_DBFS`.
    pub speech_seconds: f64,
    /// Letters and digits of the text the chunk says.
    pub letters: usize,
    /// Whether the model ended the speech itself, rather than at the length limit.
    pub ended: bool,
}

pub fn measure(text: &str, samples: &[f32], sample_rate: usize, ended: bool) -> Measure {
    let frame = ((FRAME_SECONDS * sample_rate as f64) as usize).max(1);
    let speech_frames = samples
        .chunks(frame)
        .filter(|chunk| {
            let power = chunk.iter().map(|v| v * v).sum::<f32>() / chunk.len() as f32;
            10.0 * (power + 1e-12).log10() > SILENCE_DBFS
        })
        .count();
    Measure {
        speech_seconds: speech_frames as f64 * FRAME_SECONDS,
        letters: text.chars().filter(|c| c.is_alphanumeric()).count(),
        ended,
    }
}

/// The speech a chunk of `letters` letters may have: from `letters / max_rate` to
/// `letters / min_rate + slack` seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    pub min_rate: f64,
    pub max_rate: f64,
    pub slack: f64,
}

/// Calibrated on 1,800 generations of 150 sentences (README, Collapsed generations): normal
/// speech of English and French (Kyutai) and Swahili (Africa TTS, letters of its IPA) runs at
/// 0.030–0.13 s of speech per letter, so one set of limits serves every model.
pub const LIMITS: Limits = Limits {
    min_rate: 10.0,
    max_rate: 40.0,
    slack: 0.5,
};

impl Limits {
    fn speech_range(&self, letters: usize) -> (f64, f64) {
        let letters = letters as f64;
        (
            letters / self.max_rate,
            letters / self.min_rate + self.slack,
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// Less speech than the text needs: cut short, or mostly silence.
    TooShort,
    /// More speech than the text needs: babbling or repeating.
    TooLong,
    /// The model never ended the speech.
    NoEnd,
}

/// Counts for `/health`.
#[derive(Default)]
pub struct Stats {
    pub checked: AtomicU64,
    pub retried: AtomicU64,
    pub kept_failing: AtomicU64,
}

pub struct Guard<'a> {
    pub retries: usize,
    pub limits: Limits,
    pub stats: &'a Stats,
}

impl Guard<'_> {
    pub fn check(&self, m: &Measure) -> Option<Problem> {
        let (min, max) = self.limits.speech_range(m.letters);
        if !m.ended {
            Some(Problem::NoEnd)
        } else if m.speech_seconds < min {
            Some(Problem::TooShort)
        } else if m.speech_seconds > max {
            Some(Problem::TooLong)
        } else {
            None
        }
    }

    /// How far a chunk is from the limits, 0 within them: the attempt kept when all fail.
    pub fn badness(&self, m: &Measure) -> f64 {
        let (min, max) = self.limits.speech_range(m.letters);
        let outside = (min - m.speech_seconds).max(0.0) + (m.speech_seconds - max).max(0.0);
        outside + if m.ended { 0.0 } else { 1.0 }
    }

    /// Generates a chunk until it passes the check, at most `retries` more times, and returns
    /// the best attempt; `None` once `stop` is set. `generate` returns the audio and whether the
    /// model ended it.
    pub fn best_of(
        &self,
        text: &str,
        sample_rate: usize,
        stop: &AtomicBool,
        mut generate: impl FnMut() -> anyhow::Result<(Vec<f32>, bool)>,
    ) -> anyhow::Result<Option<Vec<f32>>> {
        self.stats.checked.fetch_add(1, Ordering::Relaxed);
        let mut best: Option<(f64, Vec<f32>)> = None;
        for attempt in 0..=self.retries {
            let (audio, ended) = generate()?;
            if stop.load(Ordering::Relaxed) {
                return Ok(None);
            }
            let m = measure(text, &audio, sample_rate, ended);
            let problem = self.check(&m);
            log::debug!(
                "chunk check: letters={} speech={:.2}s ended={} attempt={attempt} problem={problem:?}",
                m.letters,
                m.speech_seconds,
                m.ended
            );
            let badness = self.badness(&m);
            if best.as_ref().is_none_or(|(b, _)| badness < *b) {
                best = Some((badness, audio));
            }
            let Some(problem) = problem else {
                break;
            };
            if attempt < self.retries {
                self.stats.retried.fetch_add(1, Ordering::Relaxed);
                log::info!(
                    "collapsed generation ({problem:?}: {:.2} s of speech for {} letters), generating it again",
                    m.speech_seconds,
                    m.letters
                );
            } else {
                self.stats.kept_failing.fetch_add(1, Ordering::Relaxed);
                log::warn!(
                    "collapsed generation ({problem:?}) after {} attempts, keeping the best one",
                    attempt + 1
                );
            }
        }
        Ok(best.map(|(_, audio)| audio))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: usize = 24_000;

    fn speech(seconds: f64) -> Vec<f32> {
        (0..(seconds * RATE as f64) as usize)
            .map(|i| (i as f32 * 0.07).sin() * 0.2)
            .collect()
    }

    fn silence(seconds: f64) -> Vec<f32> {
        vec![0.0; (seconds * RATE as f64) as usize]
    }

    fn quiet(seconds: f64) -> Vec<f32> {
        speech(seconds).iter().map(|v| v * 0.005).collect()
    }

    #[test]
    fn measures_speech_and_letters() {
        let mut samples = silence(0.5);
        samples.extend(speech(1.0));
        samples.extend(quiet(0.4));
        samples.extend(speech(1.0));
        let m = measure("Hello, world 42!", &samples, RATE, true);
        assert!((m.speech_seconds - 2.0).abs() < 0.03, "{m:?}");
        assert_eq!(m.letters, 12);
        assert_eq!(measure("ŋɔ́ma", &[], RATE, true).letters, 4);
        assert_eq!(
            measure("abc", &silence(2.0), RATE, false).speech_seconds,
            0.0
        );
    }

    fn guard(stats: &Stats, retries: usize) -> Guard<'_> {
        Guard {
            retries,
            limits: LIMITS,
            stats,
        }
    }

    fn letters(n: usize) -> String {
        "a".repeat(n)
    }

    #[test]
    fn speech_out_of_proportion_with_the_text_fails() {
        let stats = Stats::default();
        let g = guard(&stats, 2);
        let check = |n: usize, audio: Vec<f32>, ended: bool| {
            g.check(&measure(&letters(n), &audio, RATE, ended))
        };
        assert_eq!(check(30, speech(2.0), true), None);
        assert_eq!(check(100, speech(2.6), true), None);
        assert_eq!(check(100, speech(10.4), true), None);
        assert_eq!(check(5, speech(0.28), true), None);
        assert_eq!(check(6, speech(1.0), true), None);
        assert_eq!(check(30, silence(2.0), true), Some(Problem::TooShort));
        assert_eq!(check(30, quiet(2.0), true), Some(Problem::TooShort));
        assert_eq!(check(100, speech(2.4), true), Some(Problem::TooShort));
        assert_eq!(check(6, speech(1.2), true), Some(Problem::TooLong));
        assert_eq!(check(100, speech(10.6), true), Some(Problem::TooLong));
        assert_eq!(check(30, speech(2.0), false), Some(Problem::NoEnd));
        let badness =
            |audio: Vec<f32>, ended: bool| g.badness(&measure(&letters(30), &audio, RATE, ended));
        assert_eq!(badness(speech(2.0), true), 0.0);
        assert!(0.0 < badness(speech(0.6), true));
        assert!(badness(speech(0.6), true) < badness(silence(2.0), true));
        assert!(badness(speech(2.0), true) < badness(speech(2.0), false));
    }

    fn run(
        guard: &Guard,
        attempts: Vec<(Vec<f32>, bool)>,
        stop: &AtomicBool,
    ) -> (Option<Vec<f32>>, usize) {
        let mut attempts = attempts.into_iter();
        let mut made = 0;
        let best = guard
            .best_of(&letters(30), RATE, stop, || {
                made += 1;
                Ok(attempts.next().unwrap())
            })
            .unwrap();
        (best, made)
    }

    #[test]
    fn a_collapsed_chunk_is_generated_again_and_the_best_attempt_kept() {
        let stop = AtomicBool::new(false);
        let stats = Stats::default();
        let good = speech(2.0);
        let (best, made) = run(&guard(&stats, 2), vec![(good.clone(), true)], &stop);
        assert_eq!((best.as_ref(), made), (Some(&good), 1));

        let attempts = vec![(silence(2.0), true), (good.clone(), true)];
        let (best, made) = run(&guard(&stats, 2), attempts, &stop);
        assert_eq!((best.as_ref(), made), (Some(&good), 2));

        let short = speech(0.6);
        let attempts = vec![
            (silence(2.0), true),
            (short.clone(), true),
            (speech(9.0), false),
        ];
        let (best, made) = run(&guard(&stats, 2), attempts, &stop);
        assert_eq!((best.as_ref(), made), (Some(&short), 3));

        let (best, made) = run(&guard(&stats, 0), vec![(silence(2.0), true)], &stop);
        assert_eq!((best.map(|b| b.len()), made), (Some(2 * RATE), 1));

        assert_eq!(stats.checked.load(Ordering::Relaxed), 4);
        assert_eq!(stats.retried.load(Ordering::Relaxed), 3);
        assert_eq!(stats.kept_failing.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn a_stopped_generation_sends_nothing() {
        let stop = AtomicBool::new(true);
        let stats = Stats::default();
        let (best, made) = run(&guard(&stats, 2), vec![(silence(2.0), true)], &stop);
        assert_eq!((best, made), (None, 1));
    }

    #[test]
    fn errors_end_the_generation() {
        let stats = Stats::default();
        let result = guard(&stats, 2).best_of(&letters(30), RATE, &AtomicBool::new(false), || {
            anyhow::bail!("the client went away")
        });
        assert!(result.is_err());
    }
}
