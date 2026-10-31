//! Rectifier-style Octave-Up and Oversaturation overdrive stage.
//!
//! Replicates the Gamechanger Audio Plasma Rack OVERSATURATE mode (manual p. 10 & 24).
//! Uses a non-linear full-wave rectifier stage before the flyback transformer to generate
//! octave-up overtones and dramatically overpower the xenon discharge tube into continuous
//! arc saturation.

#[derive(Debug, Clone)]
pub struct OversaturateStage {
    sample_rate: f32,
    dc_x1: f32,
    dc_y1: f32,
    dc_coeff: f32,
}

impl Default for OversaturateStage {
    fn default() -> Self {
        Self::new(44100.0)
    }
}

impl OversaturateStage {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(1.0);
        let cutoff = 15.0; // 15 Hz DC blocker
        let dc_coeff = (-2.0 * std::f32::consts::PI * cutoff / sr).exp();
        Self {
            sample_rate: sr,
            dc_x1: 0.0,
            dc_y1: 0.0,
            dc_coeff,
        }
    }

    pub fn prepare(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate.max(1.0);
        let cutoff = 15.0;
        self.dc_coeff = (-2.0 * std::f32::consts::PI * cutoff / self.sample_rate).exp();
        self.reset();
    }

    pub fn reset(&mut self) {
        self.dc_x1 = 0.0;
        self.dc_y1 = 0.0;
    }

    /// Processes audio through the oversaturate rectifier stage.
    ///
    /// # Arguments
    /// * `input` - Input signal sample
    /// * `enabled` - Whether oversaturate mode is engaged
    /// * `voltage` - Current voltage setting (0.0 - 1.0)
    #[inline]
    pub fn process(&mut self, input: f32, enabled: bool, voltage: f32) -> f32 {
        if !enabled {
            return input;
        }

        // 1. Voltage-reactive drive multiplier:
        // At low voltage, subtle overtone coloration; at high voltage, extreme boost (p. 10)
        let boost = 1.6 + voltage * 2.8;
        let x = input * boost;

        // 2. Analog full-wave rectifier approximation with soft diode conduction threshold:
        // Octave-up effect: f(x) = sqrt(x^2 + delta^2) - delta
        let delta = 0.06;
        let rectified = (x * x + delta * delta).sqrt() - delta;

        // 3. Blend fundamental with rectified octave-up depending on voltage
        let octave_blend = 0.55 + voltage * 0.45;
        let mixed = x * (1.0 - octave_blend) + rectified * octave_blend * 1.8;

        // 4. One-pole high-pass DC blocker to prevent DC offset from pure rectification:
        // y[n] = x[n] - x[n-1] + R * y[n-1]
        let y = mixed - self.dc_x1 + self.dc_coeff * self.dc_y1;
        self.dc_x1 = mixed;
        self.dc_y1 = y;

        y.clamp(-2.5, 2.5)
    }
}
