//! # PlasmaRack-rs
//! Open-Source Physical Emulation VST3 Plugin of the Gamechanger Audio Plasma Rack / Pedal.
//!
//! Simulates high-voltage xenon gas electrical discharge physics:
//! - Townsend avalanche ionization
//! - Raether-Meek streamer propagation
//! - Hybrid Mayr-Cassie arc column dynamics
//! - Kinetic ionization/excitation harmonic synthesis
//! - Multi-source plasma noise (shot noise, 1/f flicker noise, micro-arcs)
//! - Acoustic & convective tube instabilities
//! - Multi-factor anti-aliasing oversampling (up to 8x)
//! - 1U Rackmount GUI with live procedural plasma arc discharge visualization

pub mod dsp;
pub mod editor;
pub mod params;
pub mod telemetry;

use nih_plug::prelude::*;
use nih_plug_egui::EguiState;
use std::sync::Arc;

use dsp::{
    ChannelOversampler, EngineParams, OversamplingFactor, PhysicsLookupTables, PlasmaPhysicsEngine,
    ToneStack,
};
use editor::{create_editor, GUI_HEIGHT, GUI_WIDTH};
use params::{OversamplingMode, PlasmaRackParams};
use telemetry::{PlasmaTelemetry, SharedTelemetry};

pub struct PlasmaRack {
    params: Arc<PlasmaRackParams>,
    telemetry: SharedTelemetry,
    egui_state: Arc<EguiState>,

    // Pre-computed xenon discharge lookup tables
    lookup_tables: PhysicsLookupTables,

    // Dual-channel DSP engines for True-Stereo processing
    physics_engines: [PlasmaPhysicsEngine; 2],
    oversamplers: [ChannelOversampler; 2],
    tone_stacks: [ToneStack; 2],

    sample_rate: f32,
    current_latency: u32,
}

impl Default for PlasmaRack {
    fn default() -> Self {
        let params = Arc::new(PlasmaRackParams::default());
        let telemetry = Arc::new(PlasmaTelemetry::new());
        let egui_state = EguiState::from_size(GUI_WIDTH, GUI_HEIGHT);

        Self {
            params,
            telemetry,
            egui_state,
            lookup_tables: PhysicsLookupTables::new(),
            physics_engines: [
                PlasmaPhysicsEngine::new(44100.0, 0x1111_2222),
                PlasmaPhysicsEngine::new(44100.0, 0x3333_4444),
            ],
            oversamplers: [
                ChannelOversampler::new(OversamplingFactor::X1),
                ChannelOversampler::new(OversamplingFactor::X1),
            ],
            tone_stacks: [ToneStack::new(), ToneStack::new()],
            sample_rate: 44100.0,
            current_latency: 0,
        }
    }
}

impl Plugin for PlasmaRack {
    const NAME: &'static str = "Plasma Rack Physical";
    const VENDOR: &'static str = "OpenPlasma";
    const URL: &'static str = "https://github.com/PlasmaRack-rs/PlasmaRack-rs";
    const EMAIL: &'static str = "info@plasmarack.rs";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
            main_output_channels: NonZeroU32::new(1),
            ..AudioIOLayout::const_default()
        },
    ];

    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        create_editor(
            self.params.clone(),
            self.telemetry.clone(),
            self.egui_state.clone(),
        )
    }

    fn initialize(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        context: &mut impl InitContext<Self>,
    ) -> bool {
        self.sample_rate = buffer_config.sample_rate;

        let os_factor = match self.params.oversampling.value() {
            OversamplingMode::X1 => OversamplingFactor::X1,
            OversamplingMode::X2 => OversamplingFactor::X2,
            OversamplingMode::X4 => OversamplingFactor::X4,
            OversamplingMode::X8 => OversamplingFactor::X8,
        };

        for oversampler in &mut self.oversamplers {
            oversampler.set_factor(os_factor);
        }

        let effective_rate = self.sample_rate * (os_factor.to_multiplier() as f32);
        for engine in &mut self.physics_engines {
            engine.prepare(effective_rate);
        }

        self.current_latency = self.oversamplers[0].latency_samples();
        context.set_latency_samples(self.current_latency);

        true
    }

    fn reset(&mut self) {
        for engine in &mut self.physics_engines {
            engine.reset();
        }
        for oversampler in &mut self.oversamplers {
            oversampler.reset();
        }
        for eq in &mut self.tone_stacks {
            eq.reset();
        }
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let num_channels = buffer.channels();
        if num_channels == 0 {
            return ProcessStatus::Normal;
        }

        // Check if oversampling factor changed
        let os_factor = match self.params.oversampling.value() {
            OversamplingMode::X1 => OversamplingFactor::X1,
            OversamplingMode::X2 => OversamplingFactor::X2,
            OversamplingMode::X4 => OversamplingFactor::X4,
            OversamplingMode::X8 => OversamplingFactor::X8,
        };

        if self.oversamplers[0].factor() != os_factor {
            for oversampler in &mut self.oversamplers {
                oversampler.set_factor(os_factor);
            }
            let effective_rate = self.sample_rate * (os_factor.to_multiplier() as f32);
            for engine in &mut self.physics_engines {
                engine.prepare(effective_rate);
            }
            self.current_latency = self.oversamplers[0].latency_samples();
            context.set_latency_samples(self.current_latency);
        }

        // Update Tone Stack equalizers
        let eq_low = self.params.eq_low.value();
        let eq_mid = self.params.eq_mid.value();
        let eq_high = self.params.eq_high.value();
        for eq in &mut self.tone_stacks {
            eq.update(self.sample_rate, eq_low, eq_mid, eq_high);
        }

        let engine_params = EngineParams {
            plasma_voltage: self.params.voltage.value(),
            pressure_torr: self.params.pressure.value(),
            gap_distance_mm: self.params.gap_distance.value(),
            harmonic_emphasis_db: self.params.harmonic_emphasis.value(),
            noise_amount: self.params.noise_amount.value(),
            acoustic_fx: self.params.acoustic_fx.value(),
            gate_threshold: self.params.gate_threshold.value(),
        };
        let prep_params = engine_params.prepare();

        let wet_mix = self.params.wet_dry.value();
        let dry_mix = 1.0 - wet_mix;
        let master_gain = 10.0f32.powf(self.params.output_gain.value() / 20.0);
        let true_stereo = self.params.true_stereo.value();

        let mut block_peak = 0.0f32;

        let num_samples = buffer.samples();

        // Process audio channel by channel
        for ch in 0..num_channels {
            let engine_idx = if true_stereo { ch.min(1) } else { 0 };

            // We need split references to engine, oversampler and eq
            let engine = &mut self.physics_engines[engine_idx];
            let oversampler = &mut self.oversamplers[ch.min(1)];
            let eq = &mut self.tone_stacks[ch.min(1)];
            let tables = &self.lookup_tables;

            let channel_samples = buffer.as_slice();

            for s in 0..num_samples {
                let dry_in = channel_samples[ch][s];

                // Oversampled non-linear physical processing
                let wet_raw = oversampler.process_sample(dry_in, |sub_sample| {
                    engine.process_sample(sub_sample, &prep_params, tables)
                });

                // Post-distortion 3-band tone stack
                let wet_eq = eq.process(wet_raw);

                // Mix & Master Gain
                let out = (dry_in * dry_mix + wet_eq * wet_mix) * master_gain;
                channel_samples[ch][s] = out;

                let abs_out = out.abs();
                if abs_out > block_peak {
                    block_peak = abs_out;
                }

                // Push primary channel to scope circular buffer
                if ch == 0 && (s % 4 == 0) {
                    self.telemetry.push_scope_sample(out);
                }
            }
        }

        // Update UI telemetry from primary physics engine
        let diag = self.physics_engines[0].diagnostics();
        self.telemetry.update_audio(
            diag.voltage_kv,
            diag.arc_current_ma,
            diag.state,
            block_peak,
            diag.breakdown_prob,
        );

        ProcessStatus::Normal
    }
}

impl Vst3Plugin for PlasmaRack {
    const VST3_CLASS_ID: [u8; 16] = *b"PlasmaRackPhysic";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Fx,
        Vst3SubCategory::Distortion,
    ];
}

impl ClapPlugin for PlasmaRack {
    const CLAP_ID: &'static str = "rs.plasmarack.plasma-rack-physical";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("High-Voltage Xenon Gas Discharge Physical Emulation VST3");
    const CLAP_MANUAL_URL: Option<&'static str> =
        Some("https://github.com/PlasmaRack-rs/PlasmaRack-rs");
    const CLAP_SUPPORT_URL: Option<&'static str> =
        Some("https://github.com/PlasmaRack-rs/PlasmaRack-rs/issues");
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Distortion,
        ClapFeature::Stereo,
    ];
}

nih_export_vst3!(PlasmaRack);
nih_export_clap!(PlasmaRack);
