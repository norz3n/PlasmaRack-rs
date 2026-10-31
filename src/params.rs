//! Plugin parameters with automation and smoothing for Plasma Rack.
//!
//! Fully incorporates all front panel controls and switches from the official
//! Gamechanger Audio Plasma Rack User Manual (p. 5-11, 20).

use nih_plug::prelude::*;

#[derive(Enum, PartialEq, Eq, Clone, Copy, Debug)]
pub enum OversamplingMode {
    #[name = "1x (Off)"]
    X1,
    #[name = "2x"]
    X2,
    #[name = "4x"]
    X4,
    #[name = "8x (Ultra)"]
    X8,
}

#[derive(Params)]
pub struct PlasmaRackParams {
    // =========================================================================
    // 1. INPUT GAIN & ATTENUATION
    // =========================================================================
    /// Input Preamp Gain (-26.0 dB to +12.0 dB, manual p. 7 & 20)
    #[id = "input_gain"]
    pub input_gain: FloatParam,

    /// Input PAD (-20 dB attenuation for balanced / hot line levels, manual p. 5 & 20)
    #[id = "pad"]
    pub pad: BoolParam,

    // =========================================================================
    // 2. PRIMARY PLASMA DISCHARGE CONTROLS
    // =========================================================================
    /// Plasma Drive / Voltage intensity (0.0 to 1.0, maps to up to 5500V, manual p. 7)
    #[id = "voltage"]
    pub voltage: FloatParam,

    /// Optical Sustain compressor circuit (manual p. 9)
    #[id = "sustain"]
    pub sustain: BoolParam,

    /// Oversaturate rectifier-style octave-up / overtone mode (manual p. 9)
    #[id = "oversaturate"]
    pub oversaturate: BoolParam,

    /// Clean Gate circuit applying plasma discharge gating to clean signal (manual p. 9)
    #[id = "clean_gate"]
    pub clean_gate: BoolParam,

    /// Breakdown threshold / natural gas gate (0.0 to 1.0)
    #[id = "gate_threshold"]
    pub gate_threshold: FloatParam,

    // =========================================================================
    // 3. TREMOLO & AUDIO-RATE RING MODULATOR (0.85 Hz - 2600 Hz)
    // =========================================================================
    /// Plasma Tremolo activation switch (manual p. 10 & 20)
    #[id = "tremolo"]
    pub tremolo: BoolParam,

    /// Tremolo Rate (0.85 Hz to 2600.0 Hz, ring mod above ~25 Hz, manual p. 10 & 20)
    #[id = "tremolo_rate"]
    pub tremolo_rate: FloatParam,

    /// Tremolo Depth (-100% to +100%, negative is out-of-phase dry/wet, manual p. 10)
    #[id = "tremolo_depth"]
    pub tremolo_depth: FloatParam,

    /// Dynamic envelope-follower response for tremolo (manual p. 10)
    #[id = "tremolo_dynamic"]
    pub tremolo_dynamic: BoolParam,

    // =========================================================================
    // 4. BAXANDALL 3-BAND EQUALIZER & ROUTING
    // =========================================================================
    /// Enable EQ for Dry clean signal in addition to Wet (manual p. 8)
    #[id = "clean_eq"]
    pub clean_eq: BoolParam,

    /// Low frequency Baxandall shelf: 10 Hz, -20 dB to +20 dB (manual p. 20)
    #[id = "eq_low"]
    pub eq_low: FloatParam,

    /// Mid frequency peaking bell: 600 Hz, -6 dB to +6 dB (manual p. 20)
    #[id = "eq_mid"]
    pub eq_mid: FloatParam,

    /// High frequency Baxandall shelf: 20 kHz, -10 dB to +10 dB (manual p. 20)
    #[id = "eq_high"]
    pub eq_high: FloatParam,

    // =========================================================================
    // 5. MASTER CONTROLS & ROUTING
    // =========================================================================
    /// Blend between DRY and WET channels (0% to 100%, manual p. 7)
    #[id = "wet_dry"]
    pub wet_dry: FloatParam,

    /// Master output volume (-80.0 dB to +12.0 dB, manual p. 8 & 20)
    #[id = "output_gain"]
    pub output_gain: FloatParam,

    /// Clean / Dirty blend toggle (uses overdrive gainstage for dry, manual p. 16)
    #[id = "clean_dirty_blend"]
    pub clean_dirty_blend: BoolParam,

    // =========================================================================
    // 6. PHYSICAL LABORATORY & DIGITAL ENGINE CONTROLS
    // =========================================================================
    /// Xenon gas pressure (100 to 300 Torr)
    #[id = "pressure"]
    pub pressure: FloatParam,

    /// Electrode gap distance (2.0 to 8.0 mm)
    #[id = "gap_distance"]
    pub gap_distance: FloatParam,

    /// Kinetic harmonic emphasis / spectral tilt (-12 dB to +12 dB)
    #[id = "harmonic_emphasis"]
    pub harmonic_emphasis: FloatParam,

    /// Plasma stochastic noise amount (0.0 to 1.0)
    #[id = "noise_amount"]
    pub noise_amount: FloatParam,

    /// Acoustic and convective tube artifacts (0.0 to 1.0)
    #[id = "acoustic_fx"]
    pub acoustic_fx: FloatParam,

    /// Oversampling mode (1x, 2x, 4x, 8x)
    #[id = "oversampling"]
    pub oversampling: EnumParam<OversamplingMode>,

    /// True stereo independent discharge channels vs linked mono discharge
    #[id = "true_stereo"]
    pub true_stereo: BoolParam,
}

impl Default for PlasmaRackParams {
    fn default() -> Self {
        Self {
            input_gain: FloatParam::new(
                "Input Gain",
                0.0,
                FloatRange::Linear {
                    min: -26.0,
                    max: 12.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),

            pad: BoolParam::new("PAD -20dB", false),

            voltage: FloatParam::new(
                "Voltage / Drive",
                0.60,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" %")
            .with_value_to_string(formatters::v2s_f32_percentage(1)),

            sustain: BoolParam::new("Sustain Mode", false),

            oversaturate: BoolParam::new("Oversaturate", false),

            clean_gate: BoolParam::new("Clean Gate", false),

            gate_threshold: FloatParam::new(
                "Threshold",
                0.25,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" %")
            .with_value_to_string(formatters::v2s_f32_percentage(1)),

            tremolo: BoolParam::new("Tremolo Mode", false),

            tremolo_rate: FloatParam::new(
                "Tremolo Rate",
                4.0,
                FloatRange::Skewed {
                    min: 0.85,
                    max: 2600.0,
                    factor: 0.25,
                },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_value_to_string(std::sync::Arc::new(|val| {
                if val < 10.0 {
                    format!("{:.2} Hz", val)
                } else if val < 100.0 {
                    format!("{:.1} Hz", val)
                } else if val < 1000.0 {
                    format!("{:.0} Hz", val)
                } else {
                    format!("{:.2} kHz", val * 1e-3)
                }
            })),

            tremolo_depth: FloatParam::new(
                "Tremolo Depth",
                0.70,
                FloatRange::Linear {
                    min: -1.0,
                    max: 1.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_value_to_string(std::sync::Arc::new(|val| {
                if val >= 0.0 {
                    format!("{:.0} %", val * 100.0)
                } else {
                    format!("{:.0} % (Inv)", val.abs() * 100.0)
                }
            })),

            tremolo_dynamic: BoolParam::new("Dynamic Mode", false),

            clean_eq: BoolParam::new("Clean EQ", false),

            eq_low: FloatParam::new(
                "Bass 10Hz",
                0.0,
                FloatRange::Linear {
                    min: -20.0,
                    max: 20.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),

            eq_mid: FloatParam::new(
                "Mid 600Hz",
                0.0,
                FloatRange::Linear {
                    min: -6.0,
                    max: 6.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),

            eq_high: FloatParam::new(
                "Treble 20kHz",
                0.0,
                FloatRange::Linear {
                    min: -10.0,
                    max: 10.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),

            wet_dry: FloatParam::new(
                "Blend",
                1.0,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" %")
            .with_value_to_string(formatters::v2s_f32_percentage(0)),

            output_gain: FloatParam::new(
                "Volume",
                0.0,
                FloatRange::Linear {
                    min: -80.0,
                    max: 12.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),

            clean_dirty_blend: BoolParam::new("Clean/Dirty Blend", false),

            pressure: FloatParam::new(
                "Gas Pressure",
                180.0,
                FloatRange::Linear {
                    min: 100.0,
                    max: 300.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" Torr")
            .with_value_to_string(formatters::v2s_f32_rounded(0)),

            gap_distance: FloatParam::new(
                "Gap Distance",
                4.0,
                FloatRange::Linear { min: 2.0, max: 8.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" mm")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),

            harmonic_emphasis: FloatParam::new(
                "Harmonic Tilt",
                0.0,
                FloatRange::Linear {
                    min: -12.0,
                    max: 12.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),

            noise_amount: FloatParam::new(
                "Plasma Noise",
                0.15,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" %")
            .with_value_to_string(formatters::v2s_f32_percentage(1)),

            acoustic_fx: FloatParam::new(
                "Acoustic FX",
                0.20,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" %")
            .with_value_to_string(formatters::v2s_f32_percentage(1)),

            oversampling: EnumParam::new("Oversampling", OversamplingMode::X1),

            true_stereo: BoolParam::new("True Stereo", true),
        }
    }
}
