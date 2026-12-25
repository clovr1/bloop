//! Turns the sound that is playing into seven bar heights for the equalizer. Portable (the Windows side only hands it the samples).
//! Only levels come out of here: the sound itself is never kept, stored or sent anywhere.

pub const BANDS: usize = 7;
/// Band edges in Hz: bass at the left, treble at the right.
const EDGES: [f32; BANDS + 1] = [35.0, 110.0, 240.0, 520.0, 1100.0, 2400.0, 5200.0, 12000.0];
const WIN: usize = 2048;
const HOP: usize = 1024;

pub struct Analyzer {
    rate: f32,
    ring: Vec<f32>,
    fill: usize,
    since_hop: usize,
    window: Vec<f32>,
    /// the first and last FFT bin of each band
    bins: [(usize, usize); BANDS],
    levels: [f32; BANDS],
    /// the loudest band of the last moments, in dB (what the bars are measured against: quiet and loud songs both fill the bars)
    peak_db: f32,
}

impl Analyzer {
    pub fn new(rate: u32) -> Analyzer {
        let rate = rate.max(8000) as f32;
        let window = (0..WIN).map(|i| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / (WIN - 1) as f32).cos()).collect();
        let mut bins = [(0usize, 0usize); BANDS];
        for b in 0..BANDS {
            let to_bin = |f: f32| ((f * WIN as f32 / rate).round() as usize).clamp(1, WIN / 2 - 1);
            let lo = to_bin(EDGES[b]);
            let hi = to_bin(EDGES[b + 1].min(rate / 2.0 * 0.95)).max(lo);
            bins[b] = (lo, hi);
        }
        Analyzer { rate, ring: vec![0.0; WIN], fill: 0, since_hop: 0, window, bins, levels: [0.0; BANDS], peak_db: -60.0 }
    }

    pub fn rate(&self) -> f32 {
        self.rate
    }

    /// Give it more samples (mono, -1..1). The bars are worked out once per `HOP` samples.
    pub fn push(&mut self, mono: &[f32]) {
        for &x in mono {
            self.ring[self.fill % WIN] = x;
            self.fill += 1;
            self.since_hop += 1;
            if self.fill >= WIN && self.since_hop >= HOP {
                self.since_hop = 0;
                self.step();
            }
        }
    }

    /// The seven bar heights, 0..1.
    pub fn levels(&self) -> [f32; BANDS] {
        self.levels
    }

    fn step(&mut self) {
        // the last WIN samples in order, with the window on them
        let start = self.fill % WIN;
        let mut re = vec![0.0f32; WIN];
        let mut im = vec![0.0f32; WIN];
        for i in 0..WIN {
            re[i] = self.ring[(start + i) % WIN] * self.window[i];
        }
        fft(&mut re, &mut im);
        let mut db = [-120.0f32; BANDS];
        let mut loudest = -120.0f32;
        for b in 0..BANDS {
            let (lo, hi) = self.bins[b];
            let power: f32 = (lo..=hi).map(|k| re[k] * re[k] + im[k] * im[k]).sum();
            // the band's level as the amplitude of a tone of that strength (a Hann window has half the gain), in dB; and +1.5 dB a band: music
            // has far more bass than treble
            let amp = power.sqrt() * 4.0 / WIN as f32;
            db[b] = 20.0 * (amp + 1e-9).log10() + 1.5 * b as f32;
            loudest = loudest.max(db[b]);
        }
        // the reference falls slowly (a quiet part makes the bars grow again), and rises at once with a loud one
        self.peak_db = (self.peak_db - 0.12).max(loudest).max(-62.0);
        for b in 0..BANDS {
            let v = if db[b] < -75.0 { 0.0 } else { ((db[b] - (self.peak_db - 30.0)) / 30.0).clamp(0.0, 1.0) };
            let k = if v > self.levels[b] { 0.75 } else { 0.18 };
            self.levels[b] += (v - self.levels[b]) * k;
        }
    }
}

/// In-place radix-2 FFT (the length is a power of two).
fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2.0 * std::f32::consts::PI / len as f32;
        let (wr, wi) = (ang.cos(), ang.sin());
        for start in (0..n).step_by(len) {
            let (mut cr, mut ci) = (1.0f32, 0.0f32);
            for k in 0..len / 2 {
                let (a, b) = (start + k, start + k + len / 2);
                let (tr, ti) = (re[b] * cr - im[b] * ci, re[b] * ci + im[b] * cr);
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
                let nr = cr * wr - ci * wi;
                ci = cr * wi + ci * wr;
                cr = nr;
            }
        }
        len <<= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(rate: u32, f: f32, secs: f32, amp: f32) -> Vec<f32> {
        (0..(rate as f32 * secs) as usize).map(|i| amp * (2.0 * std::f32::consts::PI * f * i as f32 / rate as f32).sin()).collect()
    }

    fn run(rate: u32, samples: &[f32]) -> [f32; BANDS] {
        let mut a = Analyzer::new(rate);
        a.push(samples);
        a.levels()
    }

    #[test]
    fn silence_gives_flat_bars() {
        let l = run(48000, &vec![0.0; 48000]);
        assert!(l.iter().all(|v| *v < 0.01), "{l:?}");
        // ... also very quiet noise (a muted player's hiss)
        let hiss: Vec<f32> = (0..48000).map(|i| ((i * 7919 % 101) as f32 / 101.0 - 0.5) * 1e-6).collect();
        assert!(run(48000, &hiss).iter().all(|v| *v < 0.05));
    }

    #[test]
    fn a_tone_lights_its_own_band_most() {
        for (f, band) in [(70.0, 0), (170.0, 1), (350.0, 2), (800.0, 3), (1700.0, 4), (3500.0, 5), (8000.0, 6), (860.0, 3), (1950.0, 4), (95.0, 0), (6100.0, 6)] {
            let l = run(48000, &tone(48000, f, 1.0, 0.5));
            let best = (0..BANDS).max_by(|a, b| l[*a].partial_cmp(&l[*b]).unwrap()).unwrap();
            assert_eq!(best, band, "{f} Hz: {l:?}");
            assert!(l[band] > 0.8, "{f} Hz is nearly full: {l:?}");
            // the far bands stay low
            let far = (0..BANDS).filter(|b| (*b as i32 - band as i32).abs() >= 3).map(|b| l[b]).fold(0.0f32, f32::max);
            assert!(far < 0.35, "{f} Hz: far bands {far} {l:?}");
        }
    }

    #[test]
    fn quiet_and_loud_fill_the_bars_alike_and_it_works_at_other_rates() {
        let quiet = run(44100, &tone(44100, 800.0, 1.0, 0.02));
        let loud = run(44100, &tone(44100, 800.0, 1.0, 0.8));
        assert!(quiet[3] > 0.8 && loud[3] > 0.8, "{quiet:?} {loud:?}");
        // a beat then silence: the bars fall again (and not all at once)
        let mut a = Analyzer::new(48000);
        a.push(&tone(48000, 170.0, 0.5, 0.5));
        let up = a.levels()[1];
        a.push(&vec![0.0; 2048]);
        let mid = a.levels()[1];
        a.push(&vec![0.0; 48000]);
        let down = a.levels()[1];
        assert!(up > 0.8 && mid < up && mid > 0.05 && down < 0.02, "{up} {mid} {down}");
    }
}
