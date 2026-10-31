//! High-speed Plasma Tremolo and Audio-Rate Ring Modulator.
//!
//! Replicates the Gamechanger Audio Plasma Rack TREMOLO & DYNAMIC engine (manual p. 11, 20 & 24).
//! Features:
//! - LFO rate range: 0.85 Hz to 2600.0 Hz (entering audio-rate ring modulation above ~25 Hz)
//! - Bi-polar Depth: positive depth pulsates Dry & Wet in-phase; negative depth alternates Dry & Wet out-of-phase
//! - DYNAMIC mode: envelope follower modulating tremolo depth based on transients (positive) or chord trails (negative)

#[derive(Debug, Clone)]
pub struct PlasmaTremolo {
    sample_rate: f32,
    phase: f32,
    envelope: f32,
    env_attack_coeff: f32,
    env_release_coeff: f32,
}

impl Default for PlasmaTremolo {
    fn default() -> Self {
        Self::new(44100.0)
    }
}

impl PlasmaTremolo {
    pub fn new(sample_rate: f32) -> Self {
        let mut trem = Self {
            sample_rate: sample_rate.max(1.0),
            phase: 0.0,
            envelope: 0.0,
            env_attack_coeff: 0.0,
            env_release_coeff: 0.0,
        };
        trem.update_envelope_coeffs();
        trem
    }

    pub fn prepare(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate.max(1.0);
        self.update_envelope_coeffs();
        self.reset();
    }

    pub fn reset(&mut self) {
        self.phase = 0.0;
        self.envelope = 0.0;
    }

    fn update_envelope_coeffs(&mut self) {
        let sr = self.sample_rate;
        // Fast envelope attack (~2 ms) and musical decay (~60 ms)
        self.env_attack_coeff = (-1.0 / (2.0e-3 * sr)).exp();
        self.env_release_coeff = (-1.0 / (60.0e-3 * sr)).exp();
    }

    /// Evaluates instantaneous modulation gains for Wet and Dry signal paths.
    ///
    /// # Arguments
    /// * `input_signal` - Current audio sample to track playing dynamics
    /// * `enabled` - Tremolo switch
    /// * `rate_hz` - Frequency in Hz (0.85 Hz to 2600.0 Hz)
    /// * `depth` - Bi-polar depth (-1.0 to +1.0)
    /// * `dynamic` - Dynamic mode toggle
    ///
    /// # Returns
    /// `(wet_mod, dry_mod)` multipliers to apply to Wet and Dry audio streams.
    #[inline]
    pub fn process_sample(
        &mut self,
        input_signal: f32,
        enabled: bool,
        rate_hz: f32,
        depth: f32,
        dynamic: bool,
    ) -> (f32, f32) {
        if !enabled || depth.abs() < 1e-4 {
            return (1.0, 1.0);
        }

        // 1. Advance LFO phase
        let phase_inc = (rate_hz * 2.0 * std::f32::consts::PI) / self.sample_rate;
        self.phase = (self.phase + phase_inc) % (2.0 * std::f32::consts::PI);

        // Sine waveform generator: range [-1.0, 1.0]
        let lfo_raw = self.phase.sin();

        // 2. Track dynamics envelope
        let abs_in = input_signal.abs();
        if abs_in > self.envelope {
            self.envelope = abs_in + self.env_attack_coeff * (self.envelope - abs_in);
        } else {
            self.envelope = abs_in + self.env_release_coeff * (self.envelope - abs_in);
        }
        if self.envelope < 1e-5 {
            self.envelope = 0.0;
        }

        // 3. Compute effective depth
        let abs_depth = depth.abs().clamp(0.0, 1.0);
        let effective_depth = if dynamic {
            let env_norm = self.envelope.clamp(0.0, 1.0);
            if depth >= 0.0 {
                // Forward Dynamic: triggered by loud peaks/attacks (transients)
                abs_depth * (env_norm * 2.5).min(1.0)
            } else {
                // Reversed Dynamic: rises up as signal decays on chord trails
                abs_depth * (1.0 - (env_norm * 2.5).min(1.0))
            }
        } else {
            abs_depth
        };

        // 4. Modulate Wet and Dry paths
        // When depth > 0: in-phase modulation (Dry and Wet pulsate together)
        // When depth < 0: out-of-phase modulation (Dry and Wet alternate)
        let is_in_phase = depth >= 0.0;

        let wet_mod = (1.0 - effective_depth * 0.5) + (effective_depth * 0.5) * lfo_raw;
        let dry_mod = if is_in_phase {
            wet_mod
        } else {
            // Anti-phase modulation
            (1.0 - effective_depth * 0.5) - (effective_depth * 0.5) * lfo_raw
        };

        (wet_mod.clamp(0.0, 1.0), dry_mod.clamp(0.0, 1.0))
    }
}
