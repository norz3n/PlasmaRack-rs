//! Kinetic ionization/excitation harmonic generation using Chebyshev polynomial recurrence.

use super::lookup_tables::PhysicsLookupTables;

pub const MAX_HARMONICS: usize = 12;

/// Harmonic synthesizer driven by xenon electron impact ionization vs excitation rates.
pub struct HarmonicGenerator {
    chebyshev_buffer: [f32; MAX_HARMONICS + 1],
}

impl Default for HarmonicGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl HarmonicGenerator {
    pub fn new() -> Self {
        Self {
            chebyshev_buffer: [0.0; MAX_HARMONICS + 1],
        }
    }

    pub fn reset(&mut self) {
        self.chebyshev_buffer.fill(0.0);
    }

    /// Generates physical ionization-driven harmonic overtones from an input sample.
    ///
    /// # Arguments
    /// * `input` - Drive-shaped input sample in [-1.0, 1.0]
    /// * `electron_temp_ev` - Instantaneous electron temperature (eV)
    /// * `harmonic_emphasis_db` - User emphasis knob [-12.0 dB, +12.0 dB]
    /// * `intensity` - Plasma state intensity factor [0.0, 1.0]
    /// * `tables` - Physics lookup tables
    #[inline]
    pub fn generate(
        &mut self,
        input: f32,
        electron_temp_ev: f32,
        harmonic_emphasis_db: f32,
        intensity: f32,
        tables: &PhysicsLookupTables,
    ) -> f32 {
        if intensity <= 1e-4 {
            return 0.0;
        }

        let ion_rate = tables.get_ionization_rate(electron_temp_ev);
        let exc_rate = tables.get_excitation_rate(electron_temp_ev);
        let total_rate = ion_rate + exc_rate;

        let (ion_ratio, exc_ratio) = if total_rate > 1e-12 {
            let r = (ion_rate / total_rate).clamp(0.1, 0.9);
            (r, 1.0 - r)
        } else {
            (0.6, 0.4)
        };

        // Harmonic emphasis tilt gain
        let emphasis_gain = 10.0f32.powf(harmonic_emphasis_db / 20.0);

        // Clamp input to [-1.0, 1.0] for stable Chebyshev recurrence
        let x = input.clamp(-1.0, 1.0);

        // Compute Chebyshev polynomials of the first kind:
        // T_0(x) = 1.0
        // T_1(x) = x
        // T_n(x) = 2*x*T_{n-1}(x) - T_{n-2}(x)
        self.chebyshev_buffer[0] = 1.0;
        self.chebyshev_buffer[1] = x;
        for n in 2..=MAX_HARMONICS {
            self.chebyshev_buffer[n] =
                2.0 * x * self.chebyshev_buffer[n - 1] - self.chebyshev_buffer[n - 2];
        }

        let mut harmonic_sum = 0.0;
        let base_amp = input.abs().min(1.0) * intensity;

        for n in 2..=MAX_HARMONICS {
            let is_odd = (n % 2) != 0;
            let n_f = n as f32;

            // Decay: odd harmonics decay slower (1.3 exponent) than even (1.8 exponent)
            let amp = if is_odd {
                base_amp * ion_ratio / n_f.powf(1.3)
            } else {
                base_amp * exc_ratio / n_f.powf(1.8)
            };

            // Spectral tilt: higher harmonics are boosted / cut by emphasis
            let tilt = emphasis_gain.powf((n_f - 2.0) / (MAX_HARMONICS as f32 - 2.0));
            harmonic_sum += self.chebyshev_buffer[n] * amp * tilt;
        }

        harmonic_sum * 0.7
    }
}
