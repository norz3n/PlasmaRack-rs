//! Multi-factor oversampling engine (1x, 2x, 4x, 8x) for anti-aliasing non-linear plasma dynamics.

/// 2x Half-Band polyphase allpass IIR filter stage for ultra-low CPU overhead and sharp cutoff.
#[derive(Debug, Clone, Copy)]
struct Halfband2x {
    // Coefficients for 7th order polyphase allpass pairs
    a0: f32,
    a1: f32,
    s0_0: f32,
    s0_1: f32,
    s1_0: f32,
    s1_1: f32,
    prev_down: f32,
}

impl Default for Halfband2x {
    fn default() -> Self {
        Self {
            // Optimized Butterworth-derived polyphase allpass coefficients
            a0: 0.165728,
            a1: 0.680872,
            s0_0: 0.0,
            s0_1: 0.0,
            s1_0: 0.0,
            s1_1: 0.0,
            prev_down: 0.0,
        }
    }
}

impl Halfband2x {
    pub fn reset(&mut self) {
        self.s0_0 = 0.0;
        self.s0_1 = 0.0;
        self.s1_0 = 0.0;
        self.s1_1 = 0.0;
        self.prev_down = 0.0;
    }

    /// Upsamples 1 input sample into 2 oversampled output samples.
    #[inline]
    pub fn upsample_step(&mut self, input: f32) -> (f32, f32) {
        // Path 0: allpass with a0
        let in0 = input;
        let y0 = self.a0 * (in0 - self.s0_1) + self.s0_0;
        self.s0_0 = in0;
        self.s0_1 = y0;

        // Path 1: allpass with a1
        let y1 = self.a1 * (in0 - self.s1_1) + self.s1_0;
        self.s1_0 = in0;
        self.s1_1 = y1;

        (0.5 * (y0 + self.prev_down), 0.5 * (y1 + y0))
    }

    /// Downsamples 2 oversampled input samples into 1 output sample.
    #[inline]
    pub fn downsample_step(&mut self, s0: f32, s1: f32) -> f32 {
        let y0 = self.a0 * (s0 - self.s0_1) + self.s0_0;
        self.s0_0 = s0;
        self.s0_1 = y0;

        let y1 = self.a1 * (s1 - self.s1_1) + self.s1_0;
        self.s1_0 = s1;
        self.s1_1 = y1;

        0.5 * (y0 + y1)
    }
}

/// Oversampling factor selection enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OversamplingFactor {
    X1 = 1,
    X2 = 2,
    X4 = 4,
    X8 = 8,
}

impl OversamplingFactor {
    pub fn from_index(index: usize) -> Self {
        match index {
            1 => Self::X2,
            2 => Self::X4,
            3 => Self::X8,
            _ => Self::X1,
        }
    }

    pub fn to_multiplier(self) -> usize {
        self as usize
    }
}

/// Multi-stage oversampling pipeline for one audio channel.
#[derive(Debug, Clone)]
pub struct ChannelOversampler {
    factor: OversamplingFactor,
    stage1: Halfband2x,
    stage2: Halfband2x,
    stage3: Halfband2x,
    down_buf1: [f32; 4],
    down_buf2: [f32; 2],
}

impl Default for ChannelOversampler {
    fn default() -> Self {
        Self::new(OversamplingFactor::X4)
    }
}

impl ChannelOversampler {
    pub fn new(factor: OversamplingFactor) -> Self {
        Self {
            factor,
            stage1: Halfband2x::default(),
            stage2: Halfband2x::default(),
            stage3: Halfband2x::default(),
            down_buf1: [0.0; 4],
            down_buf2: [0.0; 2],
        }
    }

    pub fn set_factor(&mut self, factor: OversamplingFactor) {
        if self.factor != factor {
            self.factor = factor;
            self.reset();
        }
    }

    pub fn factor(&self) -> OversamplingFactor {
        self.factor
    }

    pub fn reset(&mut self) {
        self.stage1.reset();
        self.stage2.reset();
        self.stage3.reset();
        self.down_buf1.fill(0.0);
        self.down_buf2.fill(0.0);
    }

    /// Latency in base rate samples.
    pub fn latency_samples(&self) -> u32 {
        match self.factor {
            OversamplingFactor::X1 => 0,
            OversamplingFactor::X2 => 4,
            OversamplingFactor::X4 => 8,
            OversamplingFactor::X8 => 16,
        }
    }

    /// Runs a DSP processing closure `f` over the oversampled samples for a single base sample.
    #[inline]
    pub fn process_sample<F>(&mut self, sample: f32, mut process_subsample: F) -> f32
    where
        F: FnMut(f32) -> f32,
    {
        match self.factor {
            OversamplingFactor::X1 => process_subsample(sample),

            OversamplingFactor::X2 => {
                let (s0, s1) = self.stage1.upsample_step(sample);
                let o0 = process_subsample(s0);
                let o1 = process_subsample(s1);
                self.stage1.downsample_step(o0, o1)
            }

            OversamplingFactor::X4 => {
                let (u0, u1) = self.stage1.upsample_step(sample);
                let (s0, s1) = self.stage2.upsample_step(u0);
                let (s2, s3) = self.stage2.upsample_step(u1);

                let o0 = process_subsample(s0);
                let o1 = process_subsample(s1);
                let o2 = process_subsample(s2);
                let o3 = process_subsample(s3);

                let d0 = self.stage2.downsample_step(o0, o1);
                let d1 = self.stage2.downsample_step(o2, o3);
                self.stage1.downsample_step(d0, d1)
            }

            OversamplingFactor::X8 => {
                let (u0, u1) = self.stage1.upsample_step(sample);
                let (u00, u01) = self.stage2.upsample_step(u0);
                let (u10, u11) = self.stage2.upsample_step(u1);

                let (s0, s1) = self.stage3.upsample_step(u00);
                let (s2, s3) = self.stage3.upsample_step(u01);
                let (s4, s5) = self.stage3.upsample_step(u10);
                let (s6, s7) = self.stage3.upsample_step(u11);

                let o0 = process_subsample(s0);
                let o1 = process_subsample(s1);
                let o2 = process_subsample(s2);
                let o3 = process_subsample(s3);
                let o4 = process_subsample(s4);
                let o5 = process_subsample(s5);
                let o6 = process_subsample(s6);
                let o7 = process_subsample(s7);

                let d0 = self.stage3.downsample_step(o0, o1);
                let d1 = self.stage3.downsample_step(o2, o3);
                let d2 = self.stage3.downsample_step(o4, o5);
                let d3 = self.stage3.downsample_step(o6, o7);

                let dd0 = self.stage2.downsample_step(d0, d1);
                let dd1 = self.stage2.downsample_step(d2, d3);
                self.stage1.downsample_step(dd0, dd1)
            }
        }
    }
}
