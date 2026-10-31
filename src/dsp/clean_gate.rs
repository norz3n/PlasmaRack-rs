//! Clean Gate circuit applying plasma tube discharge gating to clean audio.
//!
//! Replicates the Gamechanger Audio Plasma Rack CLEAN GATE mode (manual p. 10 & 24).
//! Uses real-time plasma tube ionization state / photocell detector to gate the DRY signal,
//! giving clean drums, guitars, and synths the erratic stuttering and gating behavior of the
//! xenon discharge without adding the distortion.

#[derive(Debug, Clone)]
pub struct CleanGateCircuit {
    sample_rate: f32,
    envelope: f32,
    smooth_gate: f32,
    attack_coeff: f32,
    release_coeff: f32,
}

impl Default for CleanGateCircuit {
    fn default() -> Self {
        Self::new(44100.0)
    }
}

impl CleanGateCircuit {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(1.0);
        let mut gate = Self {
            sample_rate: sr,
            envelope: 0.0,
            smooth_gate: 0.0,
            attack_coeff: 0.0,
            release_coeff: 0.0,
        };
        gate.update_coefficients();
        gate
    }

    pub fn prepare(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate.max(1.0);
        self.update_coefficients();
        self.reset();
    }

    pub fn reset(&mut self) {
        self.envelope = 0.0;
        self.smooth_gate = 0.0;
    }

    fn update_coefficients(&mut self) {
        let sr = self.sample_rate;
        // Fast photocell gate attack (~0.8 ms) and sharp optical release (~8 ms)
        self.attack_coeff = (-1.0 / (0.8e-3 * sr)).exp();
        self.release_coeff = (-1.0 / (8.0e-3 * sr)).exp();
    }

    /// Processes the dry signal with the plasma discharge gating curve.
    ///
    /// # Arguments
    /// * `dry_input` - The unaffected clean signal sample
    /// * `enabled` - Clean Gate toggle
    /// * `is_plasma_active` - Whether the xenon tube is currently conducting / ionized
    /// * `arc_intensity` - Instantaneous arc current or optical detector brightness [0.0, 1.0]
    #[inline]
    pub fn process(
        &mut self,
        dry_input: f32,
        enabled: bool,
        is_plasma_active: bool,
        arc_intensity: f32,
    ) -> f32 {
        if !enabled {
            return dry_input;
        }

        // Photocell detection of xenon plasma light and current conduction
        let target_gate = if is_plasma_active {
            (0.4 + arc_intensity * 0.6).min(1.0)
        } else {
            0.0
        };

        // Smooth gate transitions to avoid harsh digital clicks
        if target_gate > self.smooth_gate {
            self.smooth_gate = target_gate + self.attack_coeff * (self.smooth_gate - target_gate);
        } else {
            self.smooth_gate = target_gate + self.release_coeff * (self.smooth_gate - target_gate);
        }

        if self.smooth_gate < 1.0e-4 {
            self.smooth_gate = 0.0;
        }

        dry_input * self.smooth_gate
    }
}
