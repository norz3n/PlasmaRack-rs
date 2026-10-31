//! Hybrid Mayr-Cassie arc column conductance dynamics simulator.

use super::constants::xenon::*;

/// Dynamic state of the high-voltage xenon electric arc column.
#[derive(Debug, Clone, Copy)]
pub struct ArcState {
    pub conductance_mayr: f32,
    pub conductance_cassie: f32,
    pub current: f32,
    pub voltage: f32,
}

impl Default for ArcState {
    fn default() -> Self {
        Self {
            conductance_mayr: 0.0,
            conductance_cassie: 0.0,
            current: 0.0,
            voltage: 0.0,
        }
    }
}

impl ArcState {
    pub fn reset(&mut self) {
        self.conductance_mayr = 0.0;
        self.conductance_cassie = 0.0;
        self.current = 0.0;
        self.voltage = 0.0;
    }
}

/// Dynamic hybrid Mayr-Cassie arc conductance solver.
pub struct ArcConductanceDynamics;

impl Default for ArcConductanceDynamics {
    fn default() -> Self {
        Self::new()
    }
}

impl ArcConductanceDynamics {
    pub fn new() -> Self {
        Self
    }

    /// Initializes arc state from streamer channel bridging conductance.
    pub fn initialize_arc(&self, state: &mut ArcState, initial_conductance: f32) {
        let cond = initial_conductance.max(1e-3);
        state.conductance_mayr = cond;
        state.conductance_cassie = cond;
        state.current = 0.0;
        state.voltage = 0.0;
    }

    /// Updates arc dynamics over time step dt with applied input voltage.
    ///
    /// Returns the instantaneous arc current in Amperes (0 if quenched).
    #[inline]
    pub fn update(&self, state: &mut ArcState, input_voltage: f32, dt: f32) -> f32 {
        if state.conductance_mayr <= 0.0 && state.conductance_cassie <= 0.0 {
            state.reset();
            return 0.0;
        }

        // Arc voltage drops minimum sheath voltage (cathode + anode fall)
        let v_sign = if input_voltage >= 0.0 { 1.0 } else { -1.0 };
        let abs_v = input_voltage.abs();

        if abs_v < ARC_SHEATH_FALL_VOLTAGE {
            state.reset();
            return 0.0;
        }

        let effective_v = (abs_v - ARC_SHEATH_FALL_VOLTAGE).max(0.0) * v_sign;
        state.voltage = effective_v;

        // Power dissipation P = u * i
        let power = (effective_v * state.current).abs();
        let norm_power = power / P0_MAYR;

        // Mayr model ODE: dg_M / dt = (norm_power - g_M) / tau_M
        let dg_mayr = (norm_power - state.conductance_mayr) / TAU_MAYR;
        state.conductance_mayr = (state.conductance_mayr + dg_mayr * dt).max(1e-5);

        // Cassie model ODE: d(g_C^2) / dt = ((u / U0)^2 - g_C^2) / tau_C
        let u_over_u0 = effective_v / U0_CASSIE;
        let target_g_sq = u_over_u0 * u_over_u0;
        let current_g_sq = state.conductance_cassie * state.conductance_cassie;
        let dg_cassie_sq = (target_g_sq - current_g_sq) / TAU_CASSIE;
        let new_g_sq = (current_g_sq + dg_cassie_sq * dt).max(1e-10);
        state.conductance_cassie = new_g_sq.sqrt().max(1e-5);

        // Hybrid weight transition (Mayr at low current, Cassie at high current)
        let i_abs = state.current.abs();
        const I0_TRANSITION: f32 = 0.5; // Amperes
        let weight = (i_abs * i_abs) / (i_abs * i_abs + I0_TRANSITION * I0_TRANSITION);

        let g_hybrid = (1.0 - weight) * state.conductance_mayr + weight * state.conductance_cassie;

        // Current i = g * u
        let new_current = g_hybrid * effective_v;

        // Extinction check
        if new_current.abs() < ARC_EXTINCTION_CURRENT {
            state.reset();
            return 0.0;
        }

        state.current = new_current.clamp(-50.0, 50.0);
        state.current
    }

    #[inline]
    pub fn is_active(&self, state: &ArcState) -> bool {
        state.current.abs() >= ARC_EXTINCTION_CURRENT
    }
}
