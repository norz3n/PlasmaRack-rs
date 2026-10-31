//! Plasma Rack Physical VST3 / CLAP plugin implementation.
//!
//! Full physical emulation of the Gamechanger Audio Plasma Rack 1U hardware unit,
//! including xenon gas discharge simulation, optical sustain compression, oversaturate
//! rectifier octave-up, audio-rate tremolo / ring mod, clean gating, and 3-band Baxandall EQ.

use nih_plug::prelude::*;
use nih_plug_egui::EguiState;
use std::num::NonZeroU32;
use std::sync::Arc;

pub mod dsp;
pub mod editor;
pub mod params;
pub mod telemetry;

use dsp::{
    ChannelOversampler, CleanGateCircuit, DischargeState, EngineParams, OversamplingFactor,
    OversaturateStage, PhysicsLookupTables, PlasmaPhysicsEngine, PlasmaTremolo, SustainCompressor,
    ToneStack,
};
use editor::{create_editor, GUI_HEIGHT, GUI_WIDTH};
use params::{OversamplingMode, PlasmaRackParams};
use telemetry::{PlasmaTelemetry, SharedTelemetry};

pub struct PlasmaRack {
    params: Arc<PlasmaRackParams>,
    telemetry: SharedTelemetry,
    egui_state: Arc<EguiState>,
    lookup_tables: PhysicsLookupTables,

    // Dual-channel processing for true stereo
    physics_engines: [PlasmaPhysicsEngine; 2],
    oversamplers: [ChannelOversampler; 2],
    wet_tone_stacks: [ToneStack; 2],
    dry_tone_stacks: [ToneStack; 2],
    sustain_compressors: [SustainCompressor; 2],
    oversaturate_stages: [OversaturateStage; 2],
    tremolos: [PlasmaTremolo; 2],
    clean_gates: [CleanGateCircuit; 2],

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
            wet_tone_stacks: [ToneStack::new(), ToneStack::new()],
            dry_tone_stacks: [ToneStack::new(), ToneStack::new()],
            sustain_compressors: [
                SustainCompressor::new(44100.0),
                SustainCompressor::new(44100.0),
            ],
            oversaturate_stages: [
                OversaturateStage::new(44100.0),
                OversaturateStage::new(44100.0),
            ],
            tremolos: [
                PlasmaTremolo::new(44100.0),
                PlasmaTremolo::new(44100.0),
            ],
            clean_gates: [
                CleanGateCircuit::new(44100.0),
                CleanGateCircuit::new(44100.0),
            ],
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
        for comp in &mut self.sustain_compressors {
            comp.prepare(self.sample_rate);
        }
        for oversat in &mut self.oversaturate_stages {
            oversat.prepare(self.sample_rate);
        }
        for trem in &mut self.tremolos {
            trem.prepare(self.sample_rate);
        }
        for gate in &mut self.clean_gates {
            gate.prepare(self.sample_rate);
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
        for eq in &mut self.wet_tone_stacks {
            eq.reset();
        }
        for eq in &mut self.dry_tone_stacks {
            eq.reset();
        }
        for comp in &mut self.sustain_compressors {
            comp.reset();
        }
        for oversat in &mut self.oversaturate_stages {
            oversat.reset();
        }
        for trem in &mut self.tremolos {
            trem.reset();
        }
        for gate in &mut self.clean_gates {
            gate.reset();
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

        // Update Baxandall 3-Band EQs
        let eq_low = self.params.eq_low.value();
        let eq_mid = self.params.eq_mid.value();
        let eq_high = self.params.eq_high.value();
        for eq in &mut self.wet_tone_stacks {
            eq.update(self.sample_rate, eq_low, eq_mid, eq_high);
        }
        for eq in &mut self.dry_tone_stacks {
            eq.update(self.sample_rate, eq_low, eq_mid, eq_high);
        }

        // Prepare physical engine parameters
        let voltage_val = self.params.voltage.value();
        let engine_params = EngineParams {
            plasma_voltage: voltage_val,
            pressure_torr: self.params.pressure.value(),
            gap_distance_mm: self.params.gap_distance.value(),
            harmonic_emphasis_db: self.params.harmonic_emphasis.value(),
            noise_amount: self.params.noise_amount.value(),
            acoustic_fx: self.params.acoustic_fx.value(),
            gate_threshold: self.params.gate_threshold.value(),
        };
        let prep_params = engine_params.prepare();

        // Hardware features & routing
        let pad_gain = if self.params.pad.value() { 0.1 } else { 1.0 }; // -20 dB
        let input_preamp_gain =
            10.0f32.powf(self.params.input_gain.value() / 20.0) * pad_gain;
        let sustain_enabled = self.params.sustain.value();
        let oversaturate_enabled = self.params.oversaturate.value();
        let clean_gate_enabled = self.params.clean_gate.value();
        let tremolo_enabled = self.params.tremolo.value();
        let tremolo_rate = self.params.tremolo_rate.value();
        let tremolo_depth = self.params.tremolo_depth.value();
        let tremolo_dynamic = self.params.tremolo_dynamic.value();
        let clean_eq_enabled = self.params.clean_eq.value();
        let clean_dirty_blend = self.params.clean_dirty_blend.value();

        let wet_mix = self.params.wet_dry.value();
        let dry_mix = 1.0 - wet_mix;
        let master_gain = 10.0f32.powf(self.params.output_gain.value() / 20.0);
        let true_stereo = self.params.true_stereo.value();

        let mut block_peak = 0.0f32;
        let num_samples = buffer.samples();

        // Process audio channel by channel
        for ch in 0..num_channels {
            let ch_idx = if true_stereo { ch.min(1) } else { 0 };

            let engine = &mut self.physics_engines[ch_idx];
            let oversampler = &mut self.oversamplers[ch.min(1)];
            let wet_eq = &mut self.wet_tone_stacks[ch.min(1)];
            let dry_eq = &mut self.dry_tone_stacks[ch.min(1)];
            let sustain = &mut self.sustain_compressors[ch_idx];
            let oversaturate = &mut self.oversaturate_stages[ch_idx];
            let tremolo = &mut self.tremolos[ch_idx];
            let clean_gate = &mut self.clean_gates[ch_idx];
            let tables = &self.lookup_tables;

            let channel_samples = buffer.as_slice();

            for s in 0..num_samples {
                let raw_sample = channel_samples[ch][s];

                // 1. Input Gain & PAD stage
                let input_signal = raw_sample * input_preamp_gain;

                // 2. Split into Dry (Clean) and Wet (Plasma Driver) paths
                let mut dry_signal = if clean_dirty_blend {
                    // Overdrive gainstage for dirty blend mode (manual p. 16)
                    (input_signal * 2.2).tanh()
                } else {
                    input_signal
                };
                let mut wet_signal = input_signal;

                // 3. Optical Sustain compressor (manual p. 9)
                wet_signal = sustain.process(wet_signal, sustain_enabled, voltage_val);

                // 4. Tremolo & Audio-Rate Ring Modulator (manual p. 10 & 20)
                let (wet_mod, dry_mod) = tremolo.process_sample(
                    input_signal,
                    tremolo_enabled,
                    tremolo_rate,
                    tremolo_depth,
                    tremolo_dynamic,
                );
                wet_signal *= wet_mod;
                dry_signal *= dry_mod;

                // 5. Oversaturate Octave-Up Rectifier (manual p. 9 & 24)
                wet_signal = oversaturate.process(wet_signal, oversaturate_enabled, voltage_val);

                // 6. High-Voltage Physical Xenon Discharge Simulation (Oversampled)
                let wet_raw = oversampler.process_sample(wet_signal, |sub_sample| {
                    engine.process_sample(sub_sample, &prep_params, tables)
                });

                // 7. Clean Gate (manual p. 9)
                let is_plasma_active = engine.state() != DischargeState::Idle;
                let arc_intensity = (engine.diagnostics().arc_current_ma * 0.05).clamp(0.0, 1.0);
                dry_signal = clean_gate.process(
                    dry_signal,
                    clean_gate_enabled,
                    is_plasma_active,
                    arc_intensity,
                );

                // 8. 3-Band Baxandall Equalizer (manual p. 8 & 20)
                let wet_shaped = wet_eq.process(wet_raw);
                let dry_shaped = if clean_eq_enabled {
                    dry_eq.process(dry_signal)
                } else {
                    dry_signal
                };

                // 9. Blend (Dry/Wet) & Master Volume
                let out = (dry_shaped * dry_mix + wet_shaped * wet_mix) * master_gain;
                channel_samples[ch][s] = out;

                let abs_out = out.abs();
                if abs_out > block_peak {
                    block_peak = abs_out;
                }

                // Scope telemetry sample push
                if ch == 0 && (s % 4 == 0) {
                    self.telemetry.push_scope_sample(out);
                }
            }
        }

        // Update telemetry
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
