//! Plugin parameters with automation and smoothing for Plasma Rack.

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
    /// Plasma Drive / Voltage intensity (0.0 to 1.0, maps to up to 5500V)
    #[id = "voltage"]
    pub voltage: FloatParam,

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

    /// Breakdown threshold / natural gas gate (0.0 to 1.0)
    #[id = "gate_threshold"]
    pub gate_threshold: FloatParam,

    /// 3-band tone stack: Bass (-12 to +12 dB)
    #[id = "eq_low"]
    pub eq_low: FloatParam,

    /// 3-band tone stack: Mid (-12 to +12 dB)
    #[id = "eq_mid"]
    pub eq_mid: FloatParam,

    /// 3-band tone stack: Treble (-12 to +12 dB)
    #[id = "eq_high"]
    pub eq_high: FloatParam,

    /// Wet / Dry balance (0% to 100%)
    #[id = "wet_dry"]
    pub wet_dry: FloatParam,

    /// Master output level (-24 dB to +24 dB)
    #[id = "output_gain"]
    pub output_gain: FloatParam,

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
            voltage: FloatParam::new(
                "Voltage / Drive",
                0.60,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" %")
            .with_value_to_string(formatters::v2s_f32_percentage(1)),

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

            gate_threshold: FloatParam::new(
                "Gate Threshold",
                0.25,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" %")
            .with_value_to_string(formatters::v2s_f32_percentage(1)),

            eq_low: FloatParam::new(
                "Bass",
                0.0,
                FloatRange::Linear {
                    min: -12.0,
                    max: 12.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),

            eq_mid: FloatParam::new(
                "Mid",
                0.0,
                FloatRange::Linear {
                    min: -12.0,
                    max: 12.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),

            eq_high: FloatParam::new(
                "Treble",
                0.0,
                FloatRange::Linear {
                    min: -12.0,
                    max: 12.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),

            wet_dry: FloatParam::new(
                "Dry / Wet",
                1.0,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" %")
            .with_value_to_string(formatters::v2s_f32_percentage(0)),

            output_gain: FloatParam::new(
                "Master Out",
                0.0,
                FloatRange::Linear {
                    min: -24.0,
                    max: 24.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),

            oversampling: EnumParam::new("Oversampling", OversamplingMode::X1),

            true_stereo: BoolParam::new("True Stereo", true),
        }
    }
}
