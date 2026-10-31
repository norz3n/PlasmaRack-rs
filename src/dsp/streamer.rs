//! Streamer propagation model simulating fast self-propagating plasma channels.

use super::constants::xenon::*;

/// State of the propagating streamer head and channel.
#[derive(Debug, Clone, Copy)]
pub struct StreamerState {
    pub head_position_m: f32,
    pub head_velocity_m_s: f32,
    pub radius_m: f32,
    pub conductance_s: f32,
}

impl Default for StreamerState {
    fn default() -> Self {
        Self {
            head_position_m: 0.0,
            head_velocity_m_s: STREAMER_VELOCITY_MIN,
            radius_m: STREAMER_RADIUS_MIN,
            conductance_s: 1.0e-3,
        }
    }
}

impl StreamerState {
    pub fn reset(&mut self) {
        self.head_position_m = 0.0;
        self.head_velocity_m_s = STREAMER_VELOCITY_MIN;
        self.radius_m = STREAMER_RADIUS_MIN;
        self.conductance_s = 1.0e-3;
    }
}

/// Models streamer propagation across the electrode gap.
pub struct StreamerModel;

impl Default for StreamerModel {
    fn default() -> Self {
        Self::new()
    }
}

impl StreamerModel {
    pub fn new() -> Self {
        Self
    }

    /// Propagates the streamer head across time step dt.
    ///
    /// Returns `true` if the streamer connects to the opposing electrode (arc formation).
    #[inline]
    pub fn propagate(
        &self,
        state: &mut StreamerState,
        background_field: f32,
        gap_distance_m: f32,
        dt: f32,
    ) -> bool {
        let head_field = background_field * FIELD_ENHANCEMENT_FACTOR;

        // Check stability field threshold
        if head_field < E_STABILITY {
            state.head_velocity_m_s = 0.0;
            return false;
        }

        // Velocity depends on local head field
        let field_norm = ((head_field - E_STABILITY) / 5.0e5).clamp(0.0, 1.0);
        state.head_velocity_m_s = STREAMER_VELOCITY_MIN
            + field_norm * (STREAMER_VELOCITY_MAX - STREAMER_VELOCITY_MIN);

        // Radius scales with field
        state.radius_m =
            STREAMER_RADIUS_MIN + field_norm * (STREAMER_RADIUS_MAX - STREAMER_RADIUS_MIN);

        // Conductance: g = pi * r^2 * sigma
        let area = std::f32::consts::PI * state.radius_m * state.radius_m;
        state.conductance_s = (area * PLASMA_CONDUCTIVITY).clamp(1e-4, 1.0);

        let dx = (state.head_velocity_m_s * dt).min(gap_distance_m - state.head_position_m);
        state.head_position_m += dx;

        state.head_position_m >= gap_distance_m
    }
}
