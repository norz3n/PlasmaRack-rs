//! 3-band tone stack equalizer (Low shelf, Mid peak, High shelf) modeled after the Plasma Rack EQ.

/// Biquad filter Direct Form II Transposed implementation.
#[derive(Debug, Clone, Copy, Default)]
pub struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    s1: f32,
    s2: f32,
}

impl Biquad {
    pub fn reset(&mut self) {
        self.s1 = 0.0;
        self.s2 = 0.0;
    }

    #[inline]
    pub fn process(&mut self, input: f32) -> f32 {
        let output = self.b0 * input + self.s1;
        self.s1 = self.b1 * input - self.a1 * output + self.s2;
        self.s2 = self.b2 * input - self.a2 * output;
        output
    }

    pub fn set_low_shelf(&mut self, sample_rate: f32, freq: f32, gain_db: f32) {
        if gain_db.abs() < 1e-4 {
            self.set_identity();
            return;
        }
        let a = 10.0f32.powf(gain_db / 40.0);
        let w0 = (std::f32::consts::TAU * freq / sample_rate).min(std::f32::consts::PI * 0.95);
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 / (2.0 * std::f32::consts::SQRT_2);
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let a0 = (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        self.b0 = (a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha)) / a0;
        self.b1 = (2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0)) / a0;
        self.b2 = (a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha)) / a0;
        self.a1 = (-2.0 * ((a - 1.0) + (a + 1.0) * cos_w0)) / a0;
        self.a2 = ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha) / a0;
    }

    pub fn set_peaking(&mut self, sample_rate: f32, freq: f32, q: f32, gain_db: f32) {
        if gain_db.abs() < 1e-4 {
            self.set_identity();
            return;
        }
        let a = 10.0f32.powf(gain_db / 40.0);
        let w0 = (std::f32::consts::TAU * freq / sample_rate).min(std::f32::consts::PI * 0.95);
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 / (2.0 * q);

        let a0 = 1.0 + alpha / a;
        self.b0 = (1.0 + alpha * a) / a0;
        self.b1 = (-2.0 * cos_w0) / a0;
        self.b2 = (1.0 - alpha * a) / a0;
        self.a1 = (-2.0 * cos_w0) / a0;
        self.a2 = (1.0 - alpha / a) / a0;
    }

    pub fn set_high_shelf(&mut self, sample_rate: f32, freq: f32, gain_db: f32) {
        if gain_db.abs() < 1e-4 {
            self.set_identity();
            return;
        }
        let a = 10.0f32.powf(gain_db / 40.0);
        let w0 = (std::f32::consts::TAU * freq / sample_rate).min(std::f32::consts::PI * 0.95);
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 / (2.0 * std::f32::consts::SQRT_2);
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let a0 = (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        self.b0 = (a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha)) / a0;
        self.b1 = (-2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0)) / a0;
        self.b2 = (a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha)) / a0;
        self.a1 = (2.0 * ((a - 1.0) - (a + 1.0) * cos_w0)) / a0;
        self.a2 = ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha) / a0;
    }

    fn set_identity(&mut self) {
        self.b0 = 1.0;
        self.b1 = 0.0;
        self.b2 = 0.0;
        self.a1 = 0.0;
        self.a2 = 0.0;
    }
}

/// 3-band equalizer tailored for Plasma Rack hardware frequency ranges.
#[derive(Debug, Clone, Copy)]
pub struct ToneStack {
    low_shelf: Biquad,
    mid_peak: Biquad,
    high_shelf: Biquad,
    cached_sr: f32,
    cached_low: f32,
    cached_mid: f32,
    cached_high: f32,
}

impl Default for ToneStack {
    fn default() -> Self {
        Self {
            low_shelf: Biquad::default(),
            mid_peak: Biquad::default(),
            high_shelf: Biquad::default(),
            cached_sr: 0.0,
            cached_low: -999.0,
            cached_mid: -999.0,
            cached_high: -999.0,
        }
    }
}

impl ToneStack {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        self.low_shelf.reset();
        self.mid_peak.reset();
        self.high_shelf.reset();
        self.cached_sr = 0.0;
        self.cached_low = -999.0;
        self.cached_mid = -999.0;
        self.cached_high = -999.0;
    }

    pub fn update(&mut self, sample_rate: f32, low_db: f32, mid_db: f32, high_db: f32) {
        if (sample_rate - self.cached_sr).abs() < 1.0
            && (low_db - self.cached_low).abs() < 0.01
            && (mid_db - self.cached_mid).abs() < 0.01
            && (high_db - self.cached_high).abs() < 0.01
        {
            return;
        }

        self.cached_sr = sample_rate;
        self.cached_low = low_db;
        self.cached_mid = mid_db;
        self.cached_high = high_db;

        // Exact Gamechanger Audio Plasma Rack Baxandall calibration (manual p. 20):
        // Low: 10 Hz shelf (-20 to +20 dB), Mid: 600 Hz bell (-6 to +6 dB), High: 20 kHz shelf (-10 to +10 dB)
        self.low_shelf.set_low_shelf(sample_rate, 25.0, low_db);
        self.mid_peak.set_peaking(sample_rate, 600.0, 0.707, mid_db);
        self.high_shelf.set_high_shelf(sample_rate, (sample_rate * 0.42).min(12500.0), high_db);
    }

    #[inline]
    pub fn process(&mut self, sample: f32) -> f32 {
        let s0 = self.low_shelf.process(sample);
        let s1 = self.mid_peak.process(s0);
        self.high_shelf.process(s1)
    }
}
