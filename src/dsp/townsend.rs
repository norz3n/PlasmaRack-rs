//! Townsend avalanche ionization simulator with Raether-Meek criterion check.

use super::constants::xenon::*;
use super::lookup_tables::PhysicsLookupTables;

/// State variables for an active Townsend avalanche.
#[derive(Debug, Clone, Copy)]
pub struct TownsendState {
    pub electron_density: f32,
    pub critical_integral: f32,
    pub position_m: f32,
}

impl Default for TownsendState {
    fn default() -> Self {
        Self {
            electron_density: 1.0e8, // initial background seeding electrons
            critical_integral: 0.0,
            position_m: 0.0,
        }
    }
}

impl TownsendState {
    pub fn reset(&mut self) {
        self.electron_density = 1.0e8;
        self.critical_integral = 0.0;
        self.position_m = 0.0;
    }
}

/// Simulates electron multiplication through gas collision ionization.
pub struct TownsendSimulator {
    drift_velocity: f32,
}

impl Default for TownsendSimulator {
    fn default() -> Self {
        Self::new()
    }
}

impl TownsendSimulator {
    pub fn new() -> Self {
        Self {
            drift_velocity: ELECTRON_DRIFT_VELOCITY,
        }
    }

    /// Simulates avalanche advance over time step dt.
    ///
    /// Returns `true` if Raether-Meek criterion is met (transition to streamer).
    #[inline]
    pub fn simulate(
        &self,
        state: &mut TownsendState,
        electric_field: f32,
        pressure_torr: f32,
        gap_distance_m: f32,
        dt: f32,
        tables: &PhysicsLookupTables,
    ) -> bool {
        if state.position_m >= gap_distance_m {
            return false;
        }

        let alpha = tables.get_townsend_alpha(electric_field, pressure_torr);
        let dx = (self.drift_velocity * dt).min(gap_distance_m - state.position_m);

        if dx <= 0.0 {
            return false;
        }

        let alpha_dx = (alpha * dx).clamp(0.0, 50.0);
        state.electron_density = (state.electron_density * alpha_dx.exp()).min(1.0e22);
        state.critical_integral += alpha_dx;
        state.position_m += dx;

        state.critical_integral >= RAETHER_MEEK_THRESHOLD
    }
}
