//! Stochastic electrical breakdown probability and statistical lag calculator.

use super::constants::xenon::*;
use fastrand::Rng;

/// Simulates statistical lag and probability of gaseous breakdown under high voltage.
#[derive(Debug)]
pub struct BreakdownCalculator {
    rng: Rng,
    last_probability: f32,
    base_rate: f32,
}

impl Default for BreakdownCalculator {
    fn default() -> Self {
        Self::new(0x1337_cafe)
    }
}

impl BreakdownCalculator {
    /// Creates a breakdown calculator with a deterministic seed.
    pub fn new(seed: u64) -> Self {
        Self {
            rng: Rng::with_seed(seed),
            last_probability: 0.0,
            base_rate: 1.0e4, // base ionization event rate (1/s)
        }
    }

    /// Resets the calculator and PRNG state.
    pub fn reset(&mut self, seed: u64) {
        self.rng = Rng::with_seed(seed);
        self.last_probability = 0.0;
    }

    /// Calculates stochastic breakdown event occurrence in time interval dt.
    ///
    /// # Arguments
    /// * `voltage` - Applied instantaneous voltage across the gap (V)
    /// * `threshold_mod` - Modifier from the Gate / Threshold knob [0.5, 2.0]
    /// * `dt` - Discrete time step (1 / sample_rate)
    #[inline]
    pub fn check_breakdown(&mut self, voltage: f32, threshold_mod: f32, dt: f32) -> bool {
        let v_threshold = V_BREAKDOWN_THRESHOLD * threshold_mod.clamp(0.5, 2.0);

        if voltage < v_threshold {
            self.last_probability = 0.0;
            return false;
        }

        let excess = (voltage - v_threshold) / V_CHARACTERISTIC;
        let rate = self.base_rate * (BREAKDOWN_BETA * excess).exp();

        // P(breakdown in dt) = 1 - exp(-rate * dt)
        let lambda_dt = (rate * dt).min(50.0);
        let prob = (1.0 - (-lambda_dt).exp()).clamp(0.0, 1.0);
        self.last_probability = prob;

        self.rng.f32() < prob
    }

    /// Returns the most recent evaluated breakdown probability.
    #[inline]
    pub fn last_probability(&self) -> f32 {
        self.last_probability
    }
}
