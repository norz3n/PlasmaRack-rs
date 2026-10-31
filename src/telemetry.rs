//! Lock-free real-time telemetry from audio processing thread to GUI renderer.

use atomic_float::AtomicF32;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

pub const SCOPE_SAMPLES: usize = 128;

/// Lock-free telemetry state queried by egui at 60 FPS.
pub struct PlasmaTelemetry {
    pub voltage_kv: AtomicF32,
    pub arc_current_ma: AtomicF32,
    pub discharge_state: AtomicU32,
    pub audio_peak: AtomicF32,
    pub breakdown_prob: AtomicF32,
    // Circular buffer for real-time oscilloscope
    scope_data: [AtomicF32; SCOPE_SAMPLES],
    scope_write_idx: AtomicU32,
}

impl Default for PlasmaTelemetry {
    fn default() -> Self {
        Self::new()
    }
}

impl PlasmaTelemetry {
    pub fn new() -> Self {
        // Initialize scope buffer array
        let scope_data = std::array::from_fn(|_| AtomicF32::new(0.0));
        Self {
            voltage_kv: AtomicF32::new(0.0),
            arc_current_ma: AtomicF32::new(0.0),
            discharge_state: AtomicU32::new(0),
            audio_peak: AtomicF32::new(0.0),
            breakdown_prob: AtomicF32::new(0.0),
            scope_data,
            scope_write_idx: AtomicU32::new(0),
        }
    }

    /// Audio thread: updates telemetry metrics with relaxed/release ordering.
    #[inline]
    pub fn update_audio(
        &self,
        voltage_kv: f32,
        current_ma: f32,
        state: u32,
        peak: f32,
        breakdown_prob: f32,
    ) {
        self.voltage_kv.store(voltage_kv, Ordering::Relaxed);
        self.arc_current_ma.store(current_ma, Ordering::Relaxed);
        self.discharge_state.store(state, Ordering::Relaxed);
        self.audio_peak.store(peak, Ordering::Relaxed);
        self.breakdown_prob.store(breakdown_prob, Ordering::Relaxed);
    }

    /// Audio thread: pushes samples to the scope circular buffer.
    #[inline]
    pub fn push_scope_sample(&self, sample: f32) {
        let idx = (self.scope_write_idx.fetch_add(1, Ordering::Relaxed) as usize) % SCOPE_SAMPLES;
        self.scope_data[idx].store(sample, Ordering::Relaxed);
    }

    /// GUI thread: reads a snapshot of the oscilloscope buffer.
    pub fn read_scope(&self, out: &mut [f32; SCOPE_SAMPLES]) {
        let write_head = (self.scope_write_idx.load(Ordering::Relaxed) as usize) % SCOPE_SAMPLES;
        for i in 0..SCOPE_SAMPLES {
            let src_idx = (write_head + i) % SCOPE_SAMPLES;
            out[i] = self.scope_data[src_idx].load(Ordering::Relaxed);
        }
    }
}

pub type SharedTelemetry = Arc<PlasmaTelemetry>;
