//! Optical sustain compression circuit for the high-voltage flyback driver.
//!
//! Replicates the Gamechanger Audio Plasma Rack optical compressor located before
//! the plasma driver. Prolongs note sustain at the edge of physical discharge breakup
//! by gently lifting decaying tails above the xenon breakdown threshold.

#[derive(Debug, Clone)]
pub struct SustainCompressor {
    sample_rate: f32,
    envelope: f32,
    gain: f32,
    attack_coeff: f32,
    release_coeff_fast: f32,
    release_coeff_slow: f32,
}

impl Default for SustainCompressor {
    fn default() -> Self {
        Self::new(44100.0)
    }
}

impl SustainCompressor {
    pub fn new(sample_rate: f32) -> Self {
        let mut comp = Self {
            sample_rate: sample_rate.max(1.0),
            envelope: 0.0,
            gain: 1.0,
            attack_coeff: 0.0,
            release_coeff_fast: 0.0,
            release_coeff_slow: 0.0,
        };
        comp.update_coefficients();
        comp
    }

    pub fn prepare(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate.max(1.0);
        self.update_coefficients();
        self.reset();
    }

    pub fn reset(&mut self) {
        self.envelope = 0.0;
        self.gain = 1.0;
    }

    fn update_coefficients(&mut self) {
        let sr = self.sample_rate;
        // Optical photo-resistor attack (~2.5 ms)
        self.attack_coeff = (-1.0 / (2.5e-3 * sr)).exp();
        // Dual-stage optical decay: fast stage (~30 ms) and slow tail (~250 ms)
        self.release_coeff_fast = (-1.0 / (30.0e-3 * sr)).exp();
        self.release_coeff_slow = (-1.0 / (250.0e-3 * sr)).exp();
    }

    /// Processes an audio sample through the optical sustain compressor.
    ///
    /// # Arguments
    /// * `input` - Input signal sample
    /// * `enabled` - Whether sustain mode is active
    /// * `voltage_drive` - Plasma voltage setting (at higher voltage sustain acts as subtle compression)
    #[inline]
    pub fn process(&mut self, input: f32, enabled: bool, voltage_drive: f32) -> f32 {
        if !enabled {
            self.envelope = 0.0;
            self.gain = 1.0;
            return input;
        }

        let abs_in = input.abs();

        // Optical detector envelope tracking
        if abs_in > self.envelope {
            self.envelope = abs_in + self.attack_coeff * (self.envelope - abs_in);
        } else {
            // Dual-stage optical photo-cell release
            let coeff = if self.envelope > 0.3 {
                self.release_coeff_fast
            } else {
                self.release_coeff_slow
            };
            self.envelope = abs_in + coeff * (self.envelope - abs_in);
        }

        // Flush subnormal
        if self.envelope < 1.0e-5 {
            self.envelope = 0.0;
        }

        // Optical soft-knee compression curve
        // Compresses loud peaks while providing clean make-up gain for quiet decaying tails
        let threshold = 0.12;
        let target_gain = if self.envelope < threshold {
            // Progressive lift on low levels to keep discharge lit
            let boost = (threshold - self.envelope) / threshold;
            let max_boost = 1.0 + boost * (2.8 - voltage_drive * 1.2);
            max_boost.min(3.5)
        } else {
            // Soft-knee limiting on high levels to prevent transformer overload
            let ratio = 3.5;
            let excess = self.envelope - threshold;
            let compressed = threshold + excess / ratio;
            (compressed / self.envelope.max(1e-4)).clamp(0.4, 1.0)
        };

        // Smooth gain transition to avoid zipper noise / clicks
        self.gain += (target_gain - self.gain) * 0.015;

        input * self.gain
    }
}
