//! Central plasma physics engine coordinating Townsend, Streamer, Arc, and Waveshaping.

use super::arc::{ArcConductanceDynamics, ArcState};
use super::artifacts::AcousticConvectiveArtifacts;
use super::breakdown::BreakdownCalculator;
use super::constants::xenon::*;
use super::harmonics::HarmonicGenerator;
use super::lookup_tables::PhysicsLookupTables;
use super::noise::PlasmaNoiseSynthesizer;
use super::streamer::{StreamerModel, StreamerState};
use super::townsend::{TownsendSimulator, TownsendState};
use super::voltage_mapper::VoltageMapper;

/// Physical state of the xenon gas discharge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DischargeState {
    Idle = 0,
    Townsend = 1,
    Streamer = 2,
    Arc = 3,
}

/// Instantaneous diagnostic metrics of the plasma discharge for GUI visualization.
#[derive(Debug, Clone, Copy, Default)]
pub struct PlasmaDiagnostics {
    pub state: u32,
    pub voltage_kv: f32,
    pub arc_current_ma: f32,
    pub electron_density_log: f32,
    pub electron_temp_ev: f32,
    pub breakdown_prob: f32,
}

/// Dynamic physical parameters passed to the engine.
#[derive(Debug, Clone, Copy)]
pub struct EngineParams {
    pub plasma_voltage: f32,       // 0.0 - 1.0
    pub pressure_torr: f32,        // 100.0 - 300.0
    pub gap_distance_mm: f32,      // 2.0 - 8.0
    pub harmonic_emphasis_db: f32, // -12.0 - +12.0
    pub noise_amount: f32,         // 0.0 - 1.0
    pub acoustic_fx: f32,          // 0.0 - 1.0
    pub gate_threshold: f32,       // 0.0 - 1.0
}

/// Precomputed engine parameters to avoid re-evaluating math on every sub-sample.
#[derive(Debug, Clone, Copy)]
pub struct PreparedEngineParams {
    pub raw: EngineParams,
    pub gap_m: f32,
    pub inv_gap_m: f32,
    pub drive: f32,
    pub hardness: f32,
    pub asymmetry: f32,
    pub threshold_mod: f32,
}

impl EngineParams {
    #[inline]
    pub fn prepare(&self) -> PreparedEngineParams {
        let gap_m = self.gap_distance_mm * 1e-3;
        let pressure_norm = ((self.pressure_torr - 100.0) / 200.0).clamp(0.0, 1.0);
        let gap_norm = ((self.gap_distance_mm - 2.0) / 6.0).clamp(0.0, 1.0);

        PreparedEngineParams {
            raw: *self,
            gap_m,
            inv_gap_m: 1.0 / gap_m.max(1e-4),
            drive: 1.0 + self.plasma_voltage * 30.0,
            hardness: 1.0 + pressure_norm * 3.5,
            asymmetry: gap_norm * 0.45,
            threshold_mod: 0.5 + self.gate_threshold * 1.5,
        }
    }
}

/// Central physical discharge simulation engine.
pub struct PlasmaPhysicsEngine {
    sample_rate: f32,
    dt: f32,
    state: DischargeState,
    current_voltage: f32,

    voltage_mapper: VoltageMapper,
    breakdown_calc: BreakdownCalculator,
    townsend_sim: TownsendSimulator,
    streamer_model: StreamerModel,
    arc_dynamics: ArcConductanceDynamics,
    harmonic_gen: HarmonicGenerator,
    noise_synth: PlasmaNoiseSynthesizer,
    artifacts_gen: AcousticConvectiveArtifacts,

    townsend_state: TownsendState,
    streamer_state: StreamerState,
    arc_state: ArcState,

    diagnostics: PlasmaDiagnostics,
}

impl PlasmaPhysicsEngine {
    pub fn new(sample_rate: f32, seed: u64) -> Self {
        let sr = sample_rate.max(1.0);
        Self {
            sample_rate: sr,
            dt: 1.0 / sr,
            state: DischargeState::Idle,
            current_voltage: 0.0,

            voltage_mapper: VoltageMapper::new(sr),
            breakdown_calc: BreakdownCalculator::new(seed),
            townsend_sim: TownsendSimulator::new(),
            streamer_model: StreamerModel::new(),
            arc_dynamics: ArcConductanceDynamics::new(),
            harmonic_gen: HarmonicGenerator::new(),
            noise_synth: PlasmaNoiseSynthesizer::new(seed.wrapping_add(1)),
            artifacts_gen: AcousticConvectiveArtifacts::new(sr, seed.wrapping_add(2)),

            townsend_state: TownsendState::default(),
            streamer_state: StreamerState::default(),
            arc_state: ArcState::default(),

            diagnostics: PlasmaDiagnostics::default(),
        }
    }

    pub fn prepare(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate.max(1.0);
        self.dt = 1.0 / self.sample_rate;
        self.voltage_mapper.prepare(sample_rate);
        self.artifacts_gen.prepare(sample_rate);
        self.reset();
    }

    pub fn reset(&mut self) {
        self.state = DischargeState::Idle;
        self.current_voltage = 0.0;
        self.voltage_mapper.reset();
        self.breakdown_calc.reset(0x1337_babe);
        self.townsend_state.reset();
        self.streamer_state.reset();
        self.arc_state.reset();
        self.harmonic_gen.reset();
        self.noise_synth.reset(0x9a8b_7c6d);
        self.artifacts_gen.reset();
        self.diagnostics = PlasmaDiagnostics::default();
    }

    /// Processes a single oversampled audio sample through the physical discharge simulation.
    #[inline]
    pub fn process_sample(
        &mut self,
        input: f32,
        prep: &PreparedEngineParams,
        tables: &PhysicsLookupTables,
    ) -> f32 {
        let dt = self.dt;
        let gap_m = prep.gap_m;

        // 1. Fast voltage mapping with audio envelope
        self.current_voltage = self.voltage_mapper.process(input, prep.raw.plasma_voltage);
        let electric_field = (self.current_voltage * prep.inv_gap_m).clamp(0.0, 1.0e8);

        // 2. Physical discharge state transitions
        let sustain_voltage = (MIN_SUSTAIN_VOLTAGE * 2.5 * prep.threshold_mod).max(100.0);

        match self.state {
            DischargeState::Idle => {
                if self
                    .breakdown_calc
                    .check_breakdown(self.current_voltage, prep.threshold_mod, dt)
                {
                    self.state = DischargeState::Townsend;
                    self.townsend_state.reset();
                }
            }
            DischargeState::Townsend => {
                let transitioned = self.townsend_sim.simulate(
                    &mut self.townsend_state,
                    electric_field,
                    prep.raw.pressure_torr,
                    gap_m,
                    dt,
                    tables,
                );
                if transitioned {
                    self.state = DischargeState::Streamer;
                    self.streamer_state.reset();
                    self.streamer_state.head_position_m = self.townsend_state.position_m.min(gap_m * 0.5);
                } else if self.townsend_state.position_m >= gap_m {
                    self.townsend_state.reset();
                    if self.current_voltage < V_BREAKDOWN_THRESHOLD * prep.threshold_mod {
                        self.state = DischargeState::Idle;
                    }
                } else if self.current_voltage < sustain_voltage {
                    self.state = DischargeState::Idle;
                    self.townsend_state.reset();
                }
            }
            DischargeState::Streamer => {
                let bridged =
                    self.streamer_model
                        .propagate(&mut self.streamer_state, electric_field, gap_m, dt);
                if bridged {
                    self.state = DischargeState::Arc;
                    self.arc_dynamics
                        .initialize_arc(&mut self.arc_state, self.streamer_state.conductance_s);
                } else if self.current_voltage < sustain_voltage {
                    self.state = DischargeState::Idle;
                    self.streamer_state.reset();
                }
            }
            DischargeState::Arc => {
                let _arc_current =
                    self.arc_dynamics
                        .update(&mut self.arc_state, self.current_voltage, dt);
                if !self.arc_dynamics.is_active(&self.arc_state) || self.current_voltage < sustain_voltage {
                    self.state = DischargeState::Idle;
                    self.arc_state.reset();
                }
            }
        }

        // 3. Physical Waveshaping (using precomputed drive/hardness/asymmetry)
        let distorted = self.apply_plasma_waveshaping_fast(input, prep);

        // 4. Kinetic Harmonics Generation
        let electron_temp = self.estimate_electron_temp();
        let (harmonic_intensity, density) = match self.state {
            DischargeState::Idle => (0.20, 1.0e10),
            DischargeState::Townsend => (0.45, self.townsend_state.electron_density),
            DischargeState::Streamer => (0.70, 1.0e15),
            DischargeState::Arc => (1.0, 1.0e18),
        };

        let harmonics = self.harmonic_gen.generate(
            distorted,
            electron_temp,
            prep.raw.harmonic_emphasis_db,
            harmonic_intensity,
            tables,
        );

        // 5. Plasma Noise Synthesis (guarded)
        let noise = if prep.raw.noise_amount > 0.001 {
            self.noise_synth
                .process(density, electron_temp, prep.raw.noise_amount)
        } else {
            0.0
        };

        // 6. Blend components
        let mut mixed = distorted * 1.35 + harmonics * 0.75 + noise * 0.25;

        // 7. Acoustic / Convective tube artifacts (guarded)
        if prep.raw.acoustic_fx > 0.001 {
            mixed = self
                .artifacts_gen
                .process(mixed, self.arc_state.current, prep.raw.acoustic_fx);
        }

        // 8. Soft saturation limiter
        let output = (mixed * 0.9).tanh();

        // 9. Update diagnostics
        self.diagnostics = PlasmaDiagnostics {
            state: self.state as u32,
            voltage_kv: self.current_voltage * 1e-3,
            arc_current_ma: self.arc_state.current * 1e3,
            electron_density_log: density.log10(),
            electron_temp_ev: electron_temp,
            breakdown_prob: self.breakdown_calc.last_probability(),
        };

        output
    }

    #[inline]
    fn apply_plasma_waveshaping_fast(&self, input: f32, prep: &PreparedEngineParams) -> f32 {
        let signal = input * prep.drive;

        // Fast tube saturation
        let tube_sat = (signal * 2.8).tanh();

        // Polynomial arc saturation
        let s2 = signal * signal;
        let poly_sat = (signal * (1.0 + s2 * (0.35 + 0.12 * s2))).tanh();

        // Hard spark clipping
        let hard_clip = (signal * 0.8).clamp(-1.0, 1.0);

        let base_distortion = if prep.hardness < 2.0 {
            tube_sat * 0.75 + poly_sat * 0.25
        } else if prep.hardness < 3.5 {
            let blend = (prep.hardness - 2.0) * (1.0 / 1.5);
            tube_sat * (1.0 - blend) + poly_sat * blend
        } else {
            let blend = prep.hardness - 3.5;
            poly_sat * (1.0 - blend) + hard_clip * blend
        };

        // Asymmetric 2nd order component from gap distortion
        let asym_component = prep.asymmetry * (signal * 0.5) * (signal * 0.5);

        // State dynamic modulation
        let state_mod = match self.state {
            DischargeState::Idle => 0.95,
            DischargeState::Townsend => {
                1.0 + (self.townsend_state.electron_density.log10() - 8.0).max(0.0) * 0.03
            }
            DischargeState::Streamer => 1.0 + self.streamer_state.conductance_s * 0.08,
            DischargeState::Arc => 1.0 + (self.arc_state.current.abs() * 0.05).min(0.5),
        };

        ((base_distortion + asym_component) * state_mod).tanh()
    }

    #[inline]
    fn estimate_electron_temp(&self) -> f32 {
        match self.state {
            DischargeState::Idle => 1.0,
            DischargeState::Townsend => 2.5,
            DischargeState::Streamer => 5.5,
            DischargeState::Arc => {
                let i_abs = self.arc_state.current.abs();
                if i_abs < 0.01 {
                    2.0
                } else {
                    let log_factor = (i_abs / 0.01).ln() / (10.0 / 0.01f32).ln();
                    2.0 + 8.0 * log_factor.clamp(0.0, 1.0)
                }
            }
        }
    }

    #[inline]
    pub fn diagnostics(&self) -> PlasmaDiagnostics {
        self.diagnostics
    }

    #[inline]
    pub fn state(&self) -> DischargeState {
        self.state
    }
}
