//! Acoustic and convective gas dynamic artifacts (slow rotation, turbulence, cavity resonance).

use super::constants::xenon::*;
use fastrand::Rng;

/// Simulates hydrodynamic convection and acoustic resonances in the discharge tube.
pub struct AcousticConvectiveArtifacts {
    sample_rate: f32,
    rng: Rng,
    toroid_phase: f32,
    toroid_inc: f32,
    convect_phase: f32,
    convect_inc: f32,
    convect_target_freq: f32,
    convect_current_freq: f32,
    acoustic_phase: f32,
    acoustic_inc: f32,
    sample_counter: usize,
    update_interval_samples: usize,
}

impl Default for AcousticConvectiveArtifacts {
    fn default() -> Self {
        Self::new(44100.0, 0x5432_10fe)
    }
}

impl AcousticConvectiveArtifacts {
    pub fn new(sample_rate: f32, seed: u64) -> Self {
        let mut artifacts = Self {
            sample_rate: sample_rate.max(1.0),
            rng: Rng::with_seed(seed),
            toroid_phase: 0.0,
            toroid_inc: 0.0,
            convect_phase: 0.0,
            convect_inc: 0.0,
            convect_target_freq: 35.0,
            convect_current_freq: 35.0,
            acoustic_phase: 0.0,
            acoustic_inc: 0.0,
            sample_counter: 0,
            update_interval_samples: sample_rate as usize,
        };
        artifacts.update_increments();
        artifacts
    }

    pub fn prepare(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate.max(1.0);
        self.update_interval_samples = (sample_rate * 0.5) as usize; // re-randomize every 0.5s
        self.update_increments();
        self.reset();
    }

    pub fn reset(&mut self) {
        self.toroid_phase = 0.0;
        self.convect_phase = 0.0;
        self.acoustic_phase = 0.0;
        self.sample_counter = 0;
    }

    fn update_increments(&mut self) {
        let two_pi = std::f32::consts::TAU;
        self.toroid_inc = two_pi * TOROIDAL_FREQUENCY_HZ / self.sample_rate;
        self.convect_inc = two_pi * self.convect_current_freq / self.sample_rate;
        self.acoustic_inc = two_pi * 48_000.0 / self.sample_rate;
    }

    /// Modulates signal with physical convective and acoustic tube artifacts.
    #[inline]
    pub fn process(&mut self, signal: f32, arc_current: f32, acoustic_amount: f32) -> f32 {
        if acoustic_amount <= 1e-4 {
            return signal;
        }

        self.sample_counter += 1;
        if self.sample_counter >= self.update_interval_samples {
            self.sample_counter = 0;
            // Drift convective frequency
            let rand_freq = CONVECTION_FREQ_MIN
                + self.rng.f32() * (CONVECTION_FREQ_MAX - CONVECTION_FREQ_MIN);
            self.convect_target_freq = rand_freq;
        }

        // Smooth convective frequency drift
        self.convect_current_freq += (self.convect_target_freq - self.convect_current_freq) * 0.001;
        self.convect_inc = std::f32::consts::TAU * self.convect_current_freq / self.sample_rate;

        // Advance phases
        self.toroid_phase = (self.toroid_phase + self.toroid_inc) % std::f32::consts::TAU;
        self.convect_phase = (self.convect_phase + self.convect_inc) % std::f32::consts::TAU;
        self.acoustic_phase = (self.acoustic_phase + self.acoustic_inc) % std::f32::consts::TAU;

        // Toroidal rotation: subtle +/- 10% amplitude modulation
        let toroid_mod = self.toroid_phase.sin() * 0.10;

        // Convective turbulence: +/- 15% amplitude modulation
        let convect_mod = self.convect_phase.sin() * 0.15;

        // Acoustic resonance: high-frequency ringing proportional to arc current
        let acoustic_rf = self.acoustic_phase.sin() * (arc_current.abs().min(2.0) * 0.03);

        let modulated = signal * (1.0 + (toroid_mod + convect_mod) * acoustic_amount);
        modulated + acoustic_rf * acoustic_amount
    }
}
