//! OpenAI's `speed`: a streaming WSOLA time stretch, which changes the tempo and keeps the pitch.
//! Each 40 ms Hann-windowed frame is taken near its nominal input position, shifted by up to
//! 10 ms to line up with the natural continuation of the previous frame, and overlap-added at a
//! fixed output hop.

pub struct Stretcher {
    speed: f64,
    frame: usize,
    hop: usize,
    tolerance: usize,
    window: Vec<f32>,
    input: Vec<f32>,
    /// Absolute index of `input[0]`.
    input_start: usize,
    input_total: usize,
    /// Output samples overlapped by the next frame.
    overlap: Vec<f32>,
    next_frame: usize,
    previous_position: Option<usize>,
    returned: usize,
    /// Leading output still to drop, which covers the zeros put before the input.
    skip: usize,
}

impl Stretcher {
    pub fn new(speed: f64, sample_rate: usize) -> Self {
        let frame = (sample_rate / 25).max(16) & !1;
        let hop = frame / 2;
        let window = (0..frame)
            .map(|n| (0.5 - 0.5 * (std::f64::consts::TAU * n as f64 / frame as f64).cos()) as f32)
            .collect();
        Self {
            speed,
            frame,
            hop,
            tolerance: sample_rate / 100,
            window,
            input: vec![0.0; hop],
            input_start: 0,
            input_total: hop,
            overlap: vec![0.0; frame],
            next_frame: 0,
            previous_position: None,
            returned: 0,
            skip: hop,
        }
    }

    pub fn is_identity(&self) -> bool {
        (self.speed - 1.0).abs() < 1e-6
    }

    pub fn push(&mut self, pcm: &[f32]) -> Vec<f32> {
        if self.is_identity() {
            return pcm.to_vec();
        }
        self.input.extend_from_slice(pcm);
        self.input_total += pcm.len();
        let out = self.process(false);
        self.returned += out.len();
        out
    }

    pub fn finish(&mut self) -> Vec<f32> {
        if self.is_identity() {
            return Vec::new();
        }
        let real_input = self.input_total - self.hop;
        let target = (real_input as f64 / self.speed).round() as usize;
        let padding = self.frame * 2 + self.tolerance * 2 + (self.hop as f64 * self.speed) as usize;
        self.input.extend(std::iter::repeat_n(0.0, padding));
        self.input_total += padding;
        let mut out = self.process(true);
        let wanted = target.saturating_sub(self.returned);
        if out.len() < wanted {
            out.extend(self.overlap.iter().take(wanted - out.len()));
        }
        out.resize(wanted, 0.0);
        self.returned += out.len();
        out
    }

    fn nominal(&self, k: usize) -> usize {
        (k as f64 * self.hop as f64 * self.speed).round() as usize
    }

    fn process(&mut self, finishing: bool) -> Vec<f32> {
        let mut out = Vec::new();
        loop {
            let nominal = self.nominal(self.next_frame);
            if finishing
                && nominal + self.hop
                    >= self.input_total.saturating_sub(self.frame + self.tolerance)
            {
                break;
            }
            let needed = nominal + self.tolerance + self.frame;
            let natural = self.previous_position.map(|p| p + self.hop);
            let needed = needed.max(natural.map_or(0, |n| n + self.frame));
            if needed > self.input_total {
                break;
            }
            let position = match natural {
                None => nominal,
                Some(natural) => self.best_position(nominal, natural),
            };
            let start = position - self.input_start;
            for i in 0..self.frame {
                self.overlap[i] += self.window[i] * self.input[start + i];
            }
            let done: Vec<f32> = self.overlap.drain(..self.hop).collect();
            self.overlap.extend(std::iter::repeat_n(0.0, self.hop));
            let drop = self.skip.min(done.len());
            self.skip -= drop;
            out.extend_from_slice(&done[drop..]);
            self.previous_position = Some(position);
            self.next_frame += 1;
            self.trim_input();
        }
        out
    }

    /// The position within the tolerance of `nominal` whose frame best matches the one at
    /// `natural`, by cross-correlation.
    fn best_position(&self, nominal: usize, natural: usize) -> usize {
        let lowest = nominal.saturating_sub(self.tolerance).max(self.input_start);
        let highest = nominal + self.tolerance;
        let reference =
            &self.input[natural - self.input_start..natural - self.input_start + self.frame];
        let mut best = (f32::NEG_INFINITY, nominal.max(lowest));
        let mut candidate = lowest;
        while candidate <= highest {
            let start = candidate - self.input_start;
            let segment = &self.input[start..start + self.frame];
            let score: f32 = segment
                .iter()
                .zip(reference)
                .step_by(2)
                .map(|(a, b)| a * b)
                .sum();
            if score > best.0 {
                best = (score, candidate);
            }
            candidate += 2;
        }
        best.1
    }

    fn trim_input(&mut self) {
        let keep_from = self
            .nominal(self.next_frame)
            .saturating_sub(self.tolerance)
            .min(self.previous_position.map_or(usize::MAX, |p| p + self.hop));
        if keep_from > self.input_start + 8192 {
            let drop = keep_from - self.input_start;
            self.input.drain(..drop);
            self.input_start = keep_from;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(seconds: f64, freq: f64) -> Vec<f32> {
        (0..(seconds * 24000.0) as usize)
            .map(|i| (i as f64 * freq * std::f64::consts::TAU / 24000.0).sin() as f32 * 0.5)
            .collect()
    }

    fn stretch(speed: f64, pcm: &[f32]) -> Vec<f32> {
        let mut s = Stretcher::new(speed, 24000);
        let mut out = Vec::new();
        for chunk in pcm.chunks(1000) {
            out.extend(s.push(chunk));
        }
        out.extend(s.finish());
        out
    }

    fn zero_crossings_per_second(pcm: &[f32]) -> f64 {
        let crossings = pcm
            .windows(2)
            .filter(|w| (w[0] < 0.0) != (w[1] < 0.0))
            .count();
        crossings as f64 / (pcm.len() as f64 / 24000.0)
    }

    #[test]
    fn speed_one_passes_audio_through() {
        let pcm = tone(0.5, 200.0);
        assert_eq!(stretch(1.0, &pcm), pcm);
    }

    #[test]
    fn duration_scales_and_pitch_stays() {
        let pcm = tone(3.0, 220.0);
        let base = zero_crossings_per_second(&pcm);
        for speed in [0.25, 0.5, 0.8, 1.25, 2.0, 4.0] {
            let out = stretch(speed, &pcm);
            let expected = pcm.len() as f64 / speed;
            assert!(
                (out.len() as f64 - expected).abs() <= 2.0,
                "speed {speed}: {} vs {expected}",
                out.len()
            );
            let middle = &out[out.len() / 4..out.len() * 3 / 4];
            let pitch = zero_crossings_per_second(middle);
            assert!(
                (pitch / base - 1.0).abs() < 0.05,
                "speed {speed}: pitch ratio {}",
                pitch / base
            );
            let energy = middle.iter().map(|s| s * s).sum::<f32>() / middle.len() as f32;
            assert!(
                (energy - 0.125).abs() < 0.03,
                "speed {speed}: energy {energy}"
            );
        }
    }

    #[test]
    fn short_and_empty_inputs_are_handled() {
        assert!(stretch(2.0, &[]).is_empty());
        assert_eq!(stretch(2.0, &[0.1; 100]).len(), 50);
        assert_eq!(stretch(0.5, &[0.1; 100]).len(), 200);
    }
}
