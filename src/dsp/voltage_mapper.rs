//! Extracts and scales input audio signal envelope to physical high voltage (0 - 5500 V).

use super::constants::xenon::*;

/// Maps input audio signal to physical voltage across the xenon discharge tube.
#[derive(Debug, Clone)]
pub struct VoltageMapper {
    sample_rate: f32,
    envelope: f32,
    attack_coeff: f32,
    release_coeff: f32,
}

impl Default for VoltageMapper {
    fn default() -> Self {
        Self::new(44100.0)
    }
}

impl VoltageMapper {
    /// Creates a new VoltageMapper with specified sample rate.
    pub fn new(sample_rate: f32) -> Self {
        let mut mapper = Self {
            sample_rate,
            envelope: 0.0,
            attack_coeff: 0.0,
            release_coeff: 0.0,
        };
        mapper.set_times(1.0, 20.0);
        mapper
    }

    /// Prepares or updates sample rate.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate.max(1.0);
        self.set_times(1.0, 20.0);
        self.reset();
    }

    /// Resets envelope state.
    pub fn reset(&mut self) {
        self.envelope = 0.0;
    }

    /// Configures attack and release smoothing times in milliseconds.
    pub fn set_times(&mut self, attack_ms: f32, release_ms: f32) {
        let sr = self.sample_rate;
        self.attack_coeff = (-1.0 / (attack_ms * 1e-3 * sr).max(1.0)).exp();
        self.release_coeff = (-1.0 / (release_ms * 1e-3 * sr).max(1.0)).exp();
    }

    /// Extracts instantaneous tube voltage from the audio input sample.
    ///
    /// # Arguments
    /// * `input` - Raw audio sample (typically in [-1.0, 1.0])
    /// * `voltage_param` - User drive knob [0.0, 1.0]
    #[inline]
    pub fn process(&mut self, input: f32, voltage_param: f32) -> f32 {
        let abs_input = input.abs();

        if abs_input > self.envelope {
            self.envelope = abs_input + self.attack_coeff * (self.envelope - abs_input);
        } else {
            self.envelope = abs_input + self.release_coeff * (self.envelope - abs_input);
        }

        // Flush subnormal/denormal envelope to zero
        if self.envelope < 1.0e-5 {
            self.envelope = 0.0;
        }

        // Dynamic tube voltage is directly proportional to audio envelope * drive
        let drive = voltage_param.clamp(0.0, 1.0);
        let voltage = self.envelope * MAX_VOLTAGE * drive;

        voltage.clamp(0.0, MAX_VOLTAGE)
    }

    /// Current envelope value [0.0, 1.0+].
    #[inline]
    pub fn current_envelope(&self) -> f32 {
        self.envelope
    }
}
