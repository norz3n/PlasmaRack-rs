//! Multi-source plasma noise synthesizer: shot noise, flicker (1/f) noise, and micro-arc impulses.

use super::constants::xenon::*;
use fastrand::Rng;

/// Generates stochastic plasma noise artifacts in real time.
pub struct PlasmaNoiseSynthesizer {
    rng: Rng,
    // Paul Kellet's refined 3-pole pink noise filter state
    b0: f32,
    b1: f32,
    b2: f32,
}

impl Default for PlasmaNoiseSynthesizer {
    fn default() -> Self {
        Self::new(0x9a8b_7c6d)
    }
}

impl PlasmaNoiseSynthesizer {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: Rng::with_seed(seed),
            b0: 0.0,
            b1: 0.0,
            b2: 0.0,
        }
    }

    pub fn reset(&mut self, seed: u64) {
        self.rng = Rng::with_seed(seed);
        self.b0 = 0.0;
        self.b1 = 0.0;
        self.b2 = 0.0;
    }

    /// Synthesizes composite plasma noise.
    ///
    /// # Arguments
    /// * `electron_density` - Plasma electron density (1/m^3)
    /// * `temperature_ev` - Electron temperature (eV)
    /// * `noise_amount` - User noise amount knob [0.0, 1.0]
    #[inline]
    pub fn process(&mut self, electron_density: f32, temperature_ev: f32, noise_amount: f32) -> f32 {
        if noise_amount <= 1e-4 {
            return 0.0;
        }

        let white = self.rng.f32() * 2.0 - 1.0;

        // 1. Shot noise: amplitude proportional to sqrt(2 * e * n_e)
        let density = electron_density.clamp(1.0e10, 1.0e20);
        let shot_amp = (2.0 * ELEMENTARY_CHARGE_C * density).sqrt() * 0.05;
        let shot_noise = white * shot_amp;

        // 2. 1/f Flicker noise filter (Paul Kellet filter for 3dB/octave slope)
        self.b0 = 0.99765 * self.b0 + white * 0.0990460;
        self.b1 = 0.96300 * self.b1 + white * 0.2965164;
        self.b2 = 0.57000 * self.b2 + white * 1.0526913;
        let pink_raw = self.b0 + self.b1 + self.b2 + white * 0.1848;
        let temp_factor = (1.0 + temperature_ev.clamp(0.1, 20.0) * 0.1).min(3.0);
        let flicker_noise = pink_raw * 0.02 * temp_factor;

        // 3. Micro-arc discharge impulses (random sharp bursts)
        let mut impulse_noise = 0.0;
        if self.rng.f32() < 0.001 {
            impulse_noise = (self.rng.f32() * 2.0 - 1.0) * 0.3;
        }

        (shot_noise * 0.5 + flicker_noise * 0.35 + impulse_noise * 0.15) * noise_amount
    }
}
