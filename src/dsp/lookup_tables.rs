//! Pre-computed lookup tables and rate approximations for xenon physical discharge kinetics.

use super::constants::xenon::*;

pub const TABLE_SIZE: usize = 1024;
pub const TE_MIN: f32 = 0.5;
pub const TE_MAX: f32 = 25.0;
pub const EP_MIN: f32 = 1.0;
pub const EP_MAX: f32 = 1000.0;

/// Lookup tables for ionization, excitation, and Townsend coefficient.
pub struct PhysicsLookupTables {
    ionization_rate: [f32; TABLE_SIZE],
    excitation_rate: [f32; TABLE_SIZE],
    townsend_alpha_over_p: [f32; TABLE_SIZE],
}

impl Default for PhysicsLookupTables {
    fn default() -> Self {
        Self::new()
    }
}

impl PhysicsLookupTables {
    /// Constructs and pre-calculates the lookup tables.
    pub fn new() -> Self {
        let mut ionization_rate = [0.0; TABLE_SIZE];
        let mut excitation_rate = [0.0; TABLE_SIZE];
        let mut townsend_alpha_over_p = [0.0; TABLE_SIZE];

        for i in 0..TABLE_SIZE {
            let t = i as f32 / (TABLE_SIZE - 1) as f32;

            // Electron temperature Te in eV
            let te = TE_MIN + t * (TE_MAX - TE_MIN);
            ionization_rate[i] = Self::calc_ionization_rate(te);
            excitation_rate[i] = Self::calc_excitation_rate(te);

            // Reduced electric field E/p in V / (cm * Torr)
            let ep = EP_MIN + t * (EP_MAX - EP_MIN);
            townsend_alpha_over_p[i] = Self::calc_townsend_alpha_over_p(ep);
        }

        Self {
            ionization_rate,
            excitation_rate,
            townsend_alpha_over_p,
        }
    }

    /// Evaluates the ionization rate coefficient for electron temperature Te (eV).
    #[inline]
    pub fn get_ionization_rate(&self, electron_temp_ev: f32) -> f32 {
        let clamped = electron_temp_ev.clamp(TE_MIN, TE_MAX);
        let norm = (clamped - TE_MIN) / (TE_MAX - TE_MIN);
        let index_f = norm * (TABLE_SIZE - 1) as f32;
        let index = index_f as usize;
        let frac = index_f - index as f32;

        if index >= TABLE_SIZE - 1 {
            self.ionization_rate[TABLE_SIZE - 1]
        } else {
            self.ionization_rate[index] * (1.0 - frac) + self.ionization_rate[index + 1] * frac
        }
    }

    /// Evaluates the excitation rate coefficient for electron temperature Te (eV).
    #[inline]
    pub fn get_excitation_rate(&self, electron_temp_ev: f32) -> f32 {
        let clamped = electron_temp_ev.clamp(TE_MIN, TE_MAX);
        let norm = (clamped - TE_MIN) / (TE_MAX - TE_MIN);
        let index_f = norm * (TABLE_SIZE - 1) as f32;
        let index = index_f as usize;
        let frac = index_f - index as f32;

        if index >= TABLE_SIZE - 1 {
            self.excitation_rate[TABLE_SIZE - 1]
        } else {
            self.excitation_rate[index] * (1.0 - frac) + self.excitation_rate[index + 1] * frac
        }
    }

    /// Evaluates alpha / p for reduced field E / p in V / (cm * Torr).
    #[inline]
    pub fn get_townsend_alpha(&self, electric_field_v_per_m: f32, pressure_torr: f32) -> f32 {
        if pressure_torr <= 0.0 {
            return 0.0;
        }

        // Convert V/m to V/cm
        let e_field_v_per_cm = electric_field_v_per_m * 0.01;
        let ep = (e_field_v_per_cm / pressure_torr).clamp(EP_MIN, EP_MAX);

        let norm = (ep - EP_MIN) / (EP_MAX - EP_MIN);
        let index_f = norm * (TABLE_SIZE - 1) as f32;
        let index = index_f as usize;
        let frac = index_f - index as f32;

        let alpha_over_p = if index >= TABLE_SIZE - 1 {
            self.townsend_alpha_over_p[TABLE_SIZE - 1]
        } else {
            self.townsend_alpha_over_p[index] * (1.0 - frac)
                + self.townsend_alpha_over_p[index + 1] * frac
        };

        // alpha in 1/m: alpha_cm = (alpha/p) * p -> alpha_m = alpha_cm * 100.0
        alpha_over_p * pressure_torr * 100.0
    }

    fn calc_ionization_rate(te: f32) -> f32 {
        if te < IONIZATION_ENERGY_EV {
            return 0.0;
        }
        let delta_e = te - IONIZATION_ENERGY_EV;
        const A: f32 = 2.5e-14;
        const B: f32 = 0.7;
        const C: f32 = 5.0;
        A * delta_e.powf(B) * (-C / te).exp()
    }

    fn calc_excitation_rate(te: f32) -> f32 {
        if te < EXCITATION_ENERGY_EV {
            return 0.0;
        }
        let delta_e = te - EXCITATION_ENERGY_EV;
        const A: f32 = 5.0e-14;
        const B: f32 = 0.65;
        const C: f32 = 4.2;
        A * delta_e.powf(B) * (-C / te).exp()
    }

    fn calc_townsend_alpha_over_p(ep: f32) -> f32 {
        if ep < 1.0 {
            0.0
        } else {
            TOWNSEND_A * (-TOWNSEND_B / ep).exp()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lookup_tables() {
        let tables = PhysicsLookupTables::new();
        assert_eq!(tables.get_ionization_rate(5.0), 0.0);
        assert!(tables.get_ionization_rate(15.0) > 0.0);
        assert!(tables.get_excitation_rate(10.0) > 0.0);
        assert!(tables.get_townsend_alpha(1.0e6, 200.0) > 0.0);
    }
}
