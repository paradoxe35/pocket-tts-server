//! The recording a voice is cloned from, prepared before the model hears it: silence trimmed at
//! both ends, at most `MAX_SECONDS` long and cut in a pause, and brought to `TARGET_LUFS`
//! (ITU-R BS.1770-4 integrated loudness) without clipping.

/// Frames quieter than the loudest one by this much are silence, as in `end_on_pause`.
const SILENCE_DB: f32 = 35.0;
/// Kept around the speech when trimming, so that onsets and the last consonant stay whole.
const MARGIN_SECONDS: f64 = 0.1;
pub const MAX_SECONDS: f64 = 10.0;
/// How far before `MAX_SECONDS` a pause to cut in is looked for.
const CUT_WINDOW_SECONDS: f64 = 3.0;
/// A pause between words: 100 ms (5 frames) this far under the loudest frame.
const PAUSE_FRAMES: usize = 5;
const PAUSE_DB: f32 = 25.0;
pub const TARGET_LUFS: f64 = -27.0;
/// The highest sample once the gain is applied.
const PEAK_DBFS: f64 = -1.0;
const FRAME_SECONDS: f64 = 0.02;

pub fn prepare(samples: &[f32], sample_rate: u32) -> Vec<f32> {
    let trimmed = trim_silence(samples, sample_rate);
    let capped = cap_length(trimmed, sample_rate);
    normalize_loudness(capped, sample_rate)
}

fn frame_len(sample_rate: u32) -> usize {
    ((FRAME_SECONDS * sample_rate as f64) as usize).max(1)
}

/// The level of each 20 ms frame, in dB.
fn frame_levels(samples: &[f32], frame: usize) -> Vec<f32> {
    samples
        .chunks(frame)
        .map(|chunk| {
            let power = chunk.iter().map(|v| v * v).sum::<f32>() / chunk.len() as f32;
            10.0 * (power + 1e-12).log10()
        })
        .collect()
}

fn trim_silence(samples: &[f32], sample_rate: u32) -> &[f32] {
    let frame = frame_len(sample_rate);
    let levels = frame_levels(samples, frame);
    let loudest = levels.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let loud = |db: &f32| *db > loudest - SILENCE_DB;
    let (Some(first), Some(last)) = (levels.iter().position(loud), levels.iter().rposition(loud))
    else {
        return samples;
    };
    let margin = (MARGIN_SECONDS * sample_rate as f64) as usize;
    let start = (first * frame).saturating_sub(margin);
    let end = ((last + 1) * frame + margin).min(samples.len());
    &samples[start..end]
}

/// Cuts a recording longer than `MAX_SECONDS` in its last pause within 3 s of the limit, or
/// where it is quietest there.
fn cap_length(samples: &[f32], sample_rate: u32) -> &[f32] {
    let max = (MAX_SECONDS * sample_rate as f64) as usize;
    if samples.len() <= max {
        return samples;
    }
    let frame = frame_len(sample_rate);
    let levels = frame_levels(&samples[..max], frame);
    let loudest = levels.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let from = levels
        .len()
        .saturating_sub((CUT_WINDOW_SECONDS / FRAME_SECONDS) as usize);
    let windows: Vec<(usize, &[f32])> = (from..=levels.len().saturating_sub(PAUSE_FRAMES))
        .map(|i| (i, &levels[i..i + PAUSE_FRAMES]))
        .collect();
    let pause = windows
        .iter()
        .rev()
        .find(|(_, w)| w.iter().all(|&db| db < loudest - PAUSE_DB))
        .map(|(i, _)| *i);
    let quietest = || {
        windows
            .iter()
            .map(|(i, w)| (*i, w.iter().sum::<f32>()))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    };
    match pause.or_else(quietest) {
        Some(i) => &samples[..(i + PAUSE_FRAMES / 2 + 1) * frame],
        None => &samples[..max],
    }
}

fn normalize_loudness(samples: &[f32], sample_rate: u32) -> Vec<f32> {
    let Some(lufs) = loudness(samples, sample_rate) else {
        return samples.to_vec();
    };
    let peak = samples.iter().fold(0f32, |m, v| m.max(v.abs()));
    if peak == 0.0 {
        return samples.to_vec();
    }
    let peak_db = 20.0 * (peak as f64).log10();
    let gain_db = (TARGET_LUFS - lufs).min(PEAK_DBFS - peak_db);
    let gain = 10f64.powf(gain_db / 20.0) as f32;
    samples.iter().map(|v| v * gain).collect()
}

/// A biquad in direct form I.
struct Biquad {
    b: [f64; 3],
    a: [f64; 3],
}

impl Biquad {
    fn apply(&self, input: &[f64]) -> Vec<f64> {
        let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
        input
            .iter()
            .map(|&x| {
                let y = self.b[0] * x + self.b[1] * x1 + self.b[2] * x2
                    - self.a[1] * y1
                    - self.a[2] * y2;
                (x2, x1, y2, y1) = (x1, x, y1, y);
                y
            })
            .collect()
    }
}

/// BS.1770's K-weighting, a high shelf then a high-pass, for any sample rate (the analog
/// prototypes of libebur128, through the bilinear transform).
fn k_weighting(sample_rate: u32) -> [Biquad; 2] {
    let rate = sample_rate as f64;
    let (f0, gain_db, q) = (1681.974450955533, 3.999843853973347, 0.7071752369554196);
    let k = (std::f64::consts::PI * f0 / rate).tan();
    let vh = 10f64.powf(gain_db / 20.0);
    let vb = vh.powf(0.4996667741545416);
    let a0 = 1.0 + k / q + k * k;
    let shelf = Biquad {
        b: [
            (vh + vb * k / q + k * k) / a0,
            2.0 * (k * k - vh) / a0,
            (vh - vb * k / q + k * k) / a0,
        ],
        a: [1.0, 2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
    };
    let (f0, q) = (38.13547087602444, 0.5003270373238773);
    let k = (std::f64::consts::PI * f0 / rate).tan();
    let a0 = 1.0 + k / q + k * k;
    let high_pass = Biquad {
        b: [1.0, -2.0, 1.0],
        a: [1.0, 2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
    };
    [shelf, high_pass]
}

/// The integrated loudness of a mono signal in LUFS (ITU-R BS.1770-4: K-weighting, 400 ms
/// blocks overlapping by 75 %, the absolute gate at -70 LUFS and the relative one 10 LU under
/// the gated mean). `None` when no block passes the gates or the signal is under 400 ms.
pub fn loudness(samples: &[f32], sample_rate: u32) -> Option<f64> {
    let [shelf, high_pass] = k_weighting(sample_rate);
    let input: Vec<f64> = samples.iter().map(|&v| v as f64).collect();
    let weighted = high_pass.apply(&shelf.apply(&input));
    let block = (0.4 * sample_rate as f64) as usize;
    let step = (0.1 * sample_rate as f64) as usize;
    if block == 0 || step == 0 || weighted.len() < block {
        return None;
    }
    let powers: Vec<f64> = (0..=(weighted.len() - block) / step)
        .map(|i| {
            let window = &weighted[i * step..i * step + block];
            window.iter().map(|v| v * v).sum::<f64>() / block as f64
        })
        .collect();
    let lufs = |power: f64| -0.691 + 10.0 * power.log10();
    let mean = |powers: &[f64]| powers.iter().sum::<f64>() / powers.len() as f64;
    let absolute: Vec<f64> = powers.into_iter().filter(|&p| lufs(p) > -70.0).collect();
    if absolute.is_empty() {
        return None;
    }
    let relative_gate = lufs(mean(&absolute)) - 10.0;
    let gated: Vec<f64> = absolute
        .into_iter()
        .filter(|&p| lufs(p) > relative_gate)
        .collect();
    Some(lufs(mean(&gated)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 24_000;

    fn sine(seconds: f64, amplitude: f32, hz: f32) -> Vec<f32> {
        (0..(seconds * RATE as f64) as usize)
            .map(|i| amplitude * (2.0 * std::f32::consts::PI * hz * i as f32 / RATE as f32).sin())
            .collect()
    }

    fn silence(seconds: f64) -> Vec<f32> {
        vec![0.0; (seconds * RATE as f64) as usize]
    }

    fn peak(samples: &[f32]) -> f32 {
        samples.iter().fold(0f32, |m, v| m.max(v.abs()))
    }

    #[test]
    fn a_full_scale_997_hz_sine_reads_minus_3_lufs() {
        for rate in [24_000, 48_000] {
            let tone: Vec<f32> = (0..rate as usize * 2)
                .map(|i| (2.0 * std::f64::consts::PI * 997.0 * i as f64 / rate as f64).sin() as f32)
                .collect();
            let lufs = loudness(&tone, rate).unwrap();
            assert!((lufs + 3.01).abs() < 0.05, "{rate}: {lufs}");
            let quieter: Vec<f32> = tone.iter().map(|v| v * 0.1).collect();
            assert!((loudness(&quieter, rate).unwrap() + 23.01).abs() < 0.05);
        }
    }

    #[test]
    fn gates_ignore_silence_and_short_signals() {
        assert_eq!(loudness(&silence(2.0), RATE), None);
        assert_eq!(loudness(&sine(0.3, 0.5, 997.0), RATE), None);
        let tone = sine(2.0, 0.1, 997.0);
        let mut with_pauses = silence(3.0);
        with_pauses.extend(&tone);
        with_pauses.extend(silence(3.0));
        let (a, b) = (
            loudness(&tone, RATE).unwrap(),
            loudness(&with_pauses, RATE).unwrap(),
        );
        // Without the gates, 6 s of silence around 2 s of tone would read 6 LU lower.
        assert!((a - b).abs() < 1.0, "{a} {b}");
    }

    #[test]
    fn the_k_weighting_lifts_highs_and_cuts_lows() {
        let mid = loudness(&sine(2.0, 0.1, 997.0), RATE).unwrap();
        assert!(loudness(&sine(2.0, 0.1, 6000.0), RATE).unwrap() > mid + 3.0);
        assert!(loudness(&sine(2.0, 0.1, 30.0), RATE).unwrap() < mid - 1.0);
    }

    #[test]
    fn silence_is_trimmed_with_a_margin() {
        let mut audio = silence(1.5);
        audio.extend(sine(3.0, 0.3, 220.0));
        audio.extend(silence(2.0));
        let out = prepare(&audio, RATE);
        let seconds = out.len() as f64 / RATE as f64;
        assert!((seconds - 3.2).abs() < 0.03, "{seconds}");
        assert!(
            out[..(0.08 * RATE as f64) as usize]
                .iter()
                .all(|&v| v == 0.0)
        );
        assert!(
            out[(0.12 * RATE as f64) as usize..][..100]
                .iter()
                .any(|&v| v != 0.0)
        );
    }

    #[test]
    fn long_recordings_are_cut_in_a_pause() {
        // Words of 0.9 s between pauses of 0.3 s, the last pause before 10 s at 9.3–9.6 s.
        let mut audio = Vec::new();
        while audio.len() < 14 * RATE as usize {
            audio.extend(sine(0.9, 0.3, 220.0));
            audio.extend(silence(0.3));
        }
        let out = cap_length(&audio, RATE);
        let seconds = out.len() as f64 / RATE as f64;
        assert!((9.3..=9.6).contains(&seconds), "{seconds}");
        assert_eq!(
            cap_length(&audio[..RATE as usize * 8], RATE).len(),
            RATE as usize * 8
        );
        // A deep pause at 7.5 s, a shallower one at 9.4 s: the later one, as long as it is a
        // pause; in speech without pauses, the quietest moment.
        let mut audio = sine(7.5, 0.3, 220.0);
        audio.extend(silence(0.3));
        audio.extend(sine(1.6, 0.3, 220.0));
        audio.extend(sine(0.3, 0.003, 220.0));
        audio.extend(sine(4.0, 0.3, 220.0));
        let seconds = cap_length(&audio, RATE).len() as f64 / RATE as f64;
        assert!((9.4..=9.7).contains(&seconds), "{seconds}");
        let mut audio = sine(8.0, 0.3, 220.0);
        audio.extend(sine(0.3, 0.1, 220.0));
        audio.extend(sine(6.0, 0.3, 220.0));
        let seconds = cap_length(&audio, RATE).len() as f64 / RATE as f64;
        assert!((8.0..=8.3).contains(&seconds), "{seconds}");
        let speech = sine(14.0, 0.3, 220.0);
        assert!(cap_length(&speech, RATE).len() <= RATE as usize * 10);
    }

    #[test]
    fn loudness_reaches_the_target_without_clipping() {
        for amplitude in [0.003, 0.05, 0.9] {
            let out = prepare(&sine(4.0, amplitude, 440.0), RATE);
            let lufs = loudness(&out, RATE).unwrap();
            assert!((lufs - TARGET_LUFS).abs() < 0.1, "{amplitude}: {lufs}");
        }
        // Clicks over a quiet hum: the target would push the clicks past full scale.
        let mut spiky = sine(4.0, 0.001, 440.0);
        for i in (0..spiky.len()).step_by(RATE as usize / 4) {
            spiky[i] = 0.5;
        }
        let out = prepare(&spiky, RATE);
        assert!(peak(&out) <= 10f32.powf(PEAK_DBFS as f32 / 20.0) + 1e-4);
        assert!(loudness(&out, RATE).unwrap() < TARGET_LUFS);
    }

    #[test]
    fn silence_and_empty_input_pass_through() {
        assert!(prepare(&[], RATE).is_empty());
        assert_eq!(prepare(&silence(1.0), RATE), silence(1.0));
    }
}
