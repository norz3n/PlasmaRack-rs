# Plasma Rack Physical (Rust VST3 / CLAP)

[![Rust CI](https://img.shields.io/badge/Language-Rust-orange.svg)](https://www.rust-lang.org/)
[![Format](https://img.shields.io/badge/Format-VST3%20%7C%20CLAP-blue.svg)](https://github.com/robbert-vdh/nih-plug)
[![DSP Engine](https://img.shields.io/badge/Physics-Mayr--Cassie%20Plasma-purple.svg)]()
[![License](https://img.shields.io/badge/License-MIT%20%2F%20Apache--2.0-green.svg)](LICENSE)

An open-source, physically-modeled high-voltage xenon gas electrical discharge audio processor (Windows VST3 / CLAP), faithfully recreating the sound, circuitry, and front-panel ergonomics of the **Gamechanger Audio Plasma Rack** 1U hardware unit.

Instead of utilizing conventional diode-clipping, transistor saturation, or waveshaping polynomials, **Plasma Rack Physical** simulates the electro-dynamic physics of high-voltage breakdown across a pressurized xenon tube (up to 5.5 kV). Audio signals drive a flyback transformer model, transforming input waveforms into electrical arcs where sound is shaped by electron avalanches, streamer propagation, thermal arc conductance, and photonic photocell gating.

---

## ⚡ Electro-Dynamic Plasma Physics

```
                                [ Audio Input Signal ]
                                          │
                  ┌───────────────────────┴───────────────────────┐
                  ▼                                               ▼
         [ Preamp / PAD -20dB ]                           [ Dry Signal Path ]
                  │                                               │
         [ Optical Sustain ]                                      │
                  │                                               │
         [ Oversaturate Octave-Up ]                               │
                  │                                               │
                  ▼                                               │
         [ Flyback Voltage Driver ]                               │
         (1000 V — 5500 V Potential)                              │
                  │                                               │
   ┌──────────────┴──────────────┐                                │
   ▼                             ▼                                │
[ Statistical Lag ]    [ Townsend Avalanche ]                     │
                         α/p = A exp(-Bp/E)                       │
                                 │                                │
                                 ▼                                │
                      [ Streamer Propagation ]                    │
                         ∫α dx ≥ 18.0 (Meek)                      │
                                 │                                │
                                 ▼                                │
                   [ Mayr-Cassie Arc Conductance ]                │
                   g_arc = (1 - w)·g_M + w·g_C                    │
                                 │                                │
        ┌────────────────────────┼────────────────────────┐       │
        ▼                        ▼                        ▼       ▼
[ Xe Harmonics ]         [ Plasma Noise ]        [ Optical Clean Gate ]
 (Chebyshev EEDF)         (Shot + Flicker)       (Photocell Modulation)
        │                        │                        │       │
        └────────────────────────┬────────────────────────┘       │
                                 ▼                                ▼
                       [ 0.85 - 2600 Hz Tremolo / Ring Mod ]
                                 │
                       [ 3-Band Baxandall Tone Stack ]
                         (Low 10Hz / Mid 600Hz / High 20kHz)
                                 │
                       [ Clean / Dirty Blend & Master Volume ]
                                 │
                       [ Polyphase IIR Oversampling ]
```

### 1. Townsend Electron Avalanche
At electric field strengths below catastrophic breakdown, free electrons accelerate under high electric potential, colliding with neutral xenon atoms and creating an exponential cascade:
$$n_e(x + dx) = n_e(x) \cdot e^{\alpha dx}$$

The first Townsend ionization coefficient is computed using pure Xenon gas constants ($A = 12.0\text{ cm}^{-1}\cdot\text{Torr}^{-1}$, $B = 180.0\text{ V}\cdot\text{cm}^{-1}\cdot\text{Torr}^{-1}$):
$$\frac{\alpha}{p} = A \exp\left(-\frac{B \cdot p}{E}\right)$$

### 2. Raether-Meek Streamer Criterion
When the space-charge accumulation within the electron avalanche reaches the critical threshold $\int_0^d \alpha(x)\,dx \ge 18.0$ (approximately $10^8$ charge carriers), the internal space-charge field equals the applied external field. The discharge undergoes an ultra-fast transition into a self-propagating streamer channel propagating toward the cathode at speeds between $10^5\text{ m/s}$ and $10^7\text{ m/s}$ with localized field tip enhancements exceeding $3.5\times$.

### 3. Hybrid Mayr-Cassie Dynamic Arc Solver
Once the conductive plasma bridge spans the inter-electrode gap, dynamic arc conductance $g(t)$ is governed by coupled nonlinear differential equations:
- **Mayr Model** (dominates at low currents and near zero-crossings; models thermal conduction loss and radial deionization):
  $$\tau_M \frac{d g_M}{dt} = \frac{u \cdot i}{P_0} - g_M, \quad \tau_M = 1.0\text{ ms}$$
- **Cassie Model** (dominates at high currents during stable arc column formation; models convective cross-sectional cooling):
  $$\tau_C \frac{d (g_C^2)}{dt} = \left(\frac{u}{U_0}\right)^2 - g_C^2, \quad \tau_C = 0.5\text{ ms}$$
- **Dynamic Transition Weighting:**
  $$w(I) = \frac{I^2}{I^2 + I_0^2}, \quad g(t) = \big(1 - w(I)\big) \cdot g_M(t) + w(I) \cdot g_C(t)$$

When the arc current drops below the critical quenching threshold ($I < 10\text{ mA}$), the arc rapidly quenches, providing the signature physical noise gate behavior unique to gas discharge tubes.

### 4. Non-Linear Xenon Harmonics (EEDF Kinetics)
The ratio between xenon ionization and excitation collision cross-sections $\frac{k_{\text{ion}}(T_e)}{k_{\text{exc}}(T_e)}$ changes dynamically with instantaneous field strength. Odd harmonics are produced by the sharp avalanche ignition front, while inter-electrode asymmetry generates even harmonics. These are generated without polynomial truncation artifacts via first-kind Chebyshev expansions.

### 5. Multi-Source Physical Plasma Noise
The discharge generates continuous multi-layered physical noise:
- **Electron Shot Noise:** Proportional to carrier density: $\sigma_{\text{shot}} \propto \sqrt{2 e n_e}$.
- **1/f Pink Flicker Noise:** Thermal flux generated through a 3-pole $-3\text{ dB/octave}$ pinking network.
- **Stochastic Micro-Sparks:** Sub-millisecond micro-discharges occurring near the threshold boundary.

### 6. Acoustic and Convective Instabilities
The gas discharge chamber incorporates low-frequency convective gas density modulations:
- Slow toroidal plasma column rotation ($\approx 2\text{ Hz}$).
- Convective turbulence ($10 - 100\text{ Hz}$).
- High-frequency ultrasonic chamber resonance ($40 - 60\text{ kHz}$).

---

## 🎛️ Analog Hardware Channel Strip

Plasma Rack Physical incorporates all front-panel modules and signal routing from the official *Gamechanger Audio Plasma Rack User Manual* (pages 5–24):

### Input Preamp & Switchable -20 dB PAD
- High-headroom input preamplifier with $-26\text{ dB}$ to $+12\text{ dB}$ gain range.
- Switchable hardware **PAD** attenuates input level by $-20\text{ dB}$ for line-level studio hardware, hot synthesizer signals, or active instrument pickups.

### Optical Sustain Compressor
- Placed immediately before the high-voltage flyback driver.
- Emulates a vintage optical photo-resistor compressor circuit that prolongs low-level note tails, enabling singing, infinite sustain even at low tube voltage settings.

### Oversaturate Octave-Up Circuit
- A dedicated full-wave rectifier and harmonic over-driver.
- Radially doubles signal frequencies before the discharge stage, overloading the xenon tube with dense upper-register overtones, aggressive fuzz, and frequency-doubled octave-up screaming.

### Photocell Clean Gate
- Hardware-inspired optical circuit that extracts the real-time photonic flicker from the xenon discharge tube and applies it as a dynamic gating envelope directly to the **Dry** audio signal.
- Imparts a sputtering, crushing gate to clean instruments, removes cymbal tails, or eliminates hum from vintage analog pedals.

### 3-Band Baxandall Tone Stack
- Precision analog-style Baxandall shelving and bell network calibrated to official hardware corner frequencies:
  - **LOW:** $10\text{ Hz}$ Low-pass shelving ($\pm 20\text{ dB}$)
  - **MID:** $600\text{ Hz}$ Bell filter ($\pm 6\text{ dB}$)
  - **HIGH:** $20\text{ kHz}$ High-pass shelving ($\pm 10\text{ dB}$)
- **CLEAN EQ Switch:** When OFF, EQ filters only the distorted WET signal (perfect for adding high-frequency sizzle over an untouched, punchy low-end). When ON, EQ processes both WET and DRY paths.

### 0.85 Hz — 2600 Hz Tremolo & Ring Modulator
- **Bi-polar DEPTH:** Positive range ($0\text{ to } +100\%$) produces synchronous in-phase amplitude modulation. Negative range ($-100\%\text{ to } 0$) alternates DRY and WET signals in anti-phase.
- **Audio-Rate Modulation:** Modulation frequency spans from $0.85\text{ Hz}$ up to $2600\text{ Hz}$, transforming the effect from subtle tremolo into metallic analog ring modulation.
- **DYNAMIC Envelope Follower:** Makes tremolo depth dynamically responsive to playing attack. In positive settings, loud transients trigger intense ring modulation before decaying into pure fuzz; in negative settings, modulation blooms only as the note trails off.

### Polyphase IIR Oversampling (1x / 2x / 4x / 8x Ultra)
- High-order Butterworth halfband polyphase IIR allpass filters provide extreme out-of-band attenuation ($> 100\text{ dB}$) with fractional delay compensation.
- Completely prevents digital aliasing foldback even when generating harmonics beyond $40\text{ kHz}$.

### True Stereo Dual-Tube Processing
- Realizes two independent, unsynchronized xenon gas discharge tubes for Left and Right channels.
- Preserves full stereo imaging and creates natural spatial width through desynchronized micro-arcs.

---

## 📋 Complete Parameter Reference

| Parameter | Unit | Range | Default | Module | Description |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **PAD** | Toggle | On / Off | Off | Preamp | $-20\text{ dB}$ balanced input attenuation pad |
| **INPUT GAIN** | dB | $-26.0\text{ to } +12.0$ | $0.0\text{ dB}$ | Preamp | Input stage gain and flyback transformer sensitivity |
| **TREMOLO** | Toggle | On / Off | Off | Modulation | Master tremolo / ring modulator circuit bypass |
| **DYNAMIC** | Toggle | On / Off | Off | Modulation | Dynamics-dependent envelope-follower modulation mode |
| **RATE** | Hz | $0.85\text{ to } 2600.0$ | $4.0\text{ Hz}$ | Modulation | Tremolo rate (transitions into ring mod $> 20\text{ Hz}$) |
| **DEPTH** | % | $-100.0\text{ to } +100.0$ | $+80.0\%$ | Modulation | Bi-polar depth (positive = in-phase, negative = anti-phase) |
| **VOLTAGE** | % / kV | $0.0\text{ to } 100.0\%$ | $60.0\%$ | Plasma Core | Power supplied to tube ($1.0\text{ to } 5.5\text{ kV}$) |
| **THRESHOLD** | % | $0.0\text{ to } 100.0\%$ | $25.0\%$ | Plasma Core | Natural gas breakdown threshold and physical gate |
| **SUSTAIN** | Toggle | On / Off | Off | Pre-Drive | Optical sustain compressor before high-voltage driver |
| **OVERSATURATE** | Toggle | On / Off | Off | Pre-Drive | Full-wave rectifier octave-up / frequency doubler |
| **GAP DIST** | mm | $2.0\text{ to } 8.0$ | $4.0\text{ mm}$ | Physics Lab | Inter-electrode gap spacing (even harmonics & asymmetry) |
| **PRESSURE** | Torr | $100\text{ to } 300$ | $180\text{ Torr}$ | Physics Lab | Xenon gas pressure (breakdown stiffness & clipping knee) |
| **LOW 10Hz** | dB | $-20.0\text{ to } +20.0$ | $0.0\text{ dB}$ | Baxandall EQ | $10\text{ Hz}$ low-frequency shelving filter |
| **MID 600Hz** | dB | $-6.0\text{ to } +6.0$ | $0.0\text{ dB}$ | Baxandall EQ | $600\text{ Hz}$ midrange bell filter |
| **HIGH 20kHz**| dB | $-10.0\text{ to } +10.0$ | $0.0\text{ dB}$ | Baxandall EQ | $20\text{ kHz}$ high-frequency shelving filter |
| **CLEAN EQ** | Toggle | On / Off | Off | Routing | Enables Baxandall EQ on the DRY signal path |
| **CLEAN GATE** | Toggle | On / Off | Off | Routing | Applies tube ionization gating to the DRY signal |
| **DIRTY BLEND**| Toggle | On / Off | Off | Routing | Switches between standard Dry mix and Clean Gate mix |
| **BLEND** | % | $0.0\text{ to } 100.0\%$ | $100.0\%$ | Master | Wet / Dry balance |
| **VOLUME** | dB | $-80.0\text{ to } +12.0$ | $0.0\text{ dB}$ | Master | Master output gain |
| **OVERSAMPLING**| Enum | 1x / 2x / 4x / 8x | 4x | System | Anti-aliasing quality mode with delay compensation |
| **TRUE STEREO**| Toggle | On / Mono Link | On | System | Dual-tube independent stereo or summed mono link |

---

## 🖥️ 1U Rackmount GUI Architecture

The custom hardware GUI faithfully recreates the physical faceplate of the 1U rackmount unit:
- **Matte Black Anodized Chassis:** Heavy industrial gunmetal finish with authentic rackmount ears and mounting screw slots.
- **Illuminated Tactile Pushbuttons:** Authentic black push-switches with embedded status LED jewels featuring radial diffusion glow and specular reflections.
- **Central Xenon Discharge Tube:** Real-time procedural plasma rendering with multi-layered electric filament arcs, cathode glow, branching streamer paths, and zero flat geometric artifacts.
- **Dual-Phosphor CRT Oscilloscope:** Real-time audio waveform trace rendered with CRT phosphor persistence, accompanied by live sub-millisecond digital telemetry of voltage ($kV$) and arc current ($mA$).
- **Discharge State Annunciators:** Recessed LED indicators displaying the instantaneous physical state: `IDLE`, `TOWNSEND`, `STREAMER`, or `ARC ACTIVE`.
- **Machined Knurled Knobs:** Heavy aluminum rotary dials with illuminated value arc meters, double-click to reset, and `Shift`-drag fine adjustments.

---

## 🚀 Building & Installation

### Prerequisites
- **Rust Toolchain:** Rust 1.80+ (Stable recommended): [rustup.rs](https://rustup.rs/)
- **C++ Build Tools:** MSVC C++ Build Tools / Windows SDK (for Windows builds)

### Compilation
Clone the repository and build the release binaries:

```powershell
# Run the complete physical verification suite (14 unit & integration tests)
cargo test

# Build release-optimized VST3 / CLAP dynamic link libraries
cargo build --release
```

### Installation into DAW
Pre-compiled release bundles are located in the `dist/` directory:
- `dist/PlasmaRack.dll` — Standalone Windows 64-bit DLL
- `dist/PlasmaRack.vst3/Contents/x86_64-win/PlasmaRack.vst3` — Standard VST3 bundle format

To install in your DAW (**Ableton Live, FL Studio, Reaper, Cubase, Studio One, Bitwig**):
1. Copy the `PlasmaRack.vst3` folder into the common Windows VST3 directory:
   ```
   C:\Program Files\Common Files\VST3\
   ```
2. Rescan plugins in your DAW.
3. Open `Plasma Rack Physical` under effects plugins.

---

## 💡 Production Sweet Spots & Sonic Recipes

- **Cyberpunk 2077 Industrial Synth Bass:**
  - `VOLTAGE`: $65\%$, `THRESHOLD`: $35\%$, `OVERSATURATE`: ON, `SUSTAIN`: ON.
  - Set `BLEND` to $100\%$ and boost `LOW 10Hz` by $+6\text{ dB}`. Yields a roaring, hyper-compressed saw distortion that completely quenches into silent pauses.
- **Gated Photocell Glitch Drums:**
  - Route an acoustic drum break into Plasma Rack.
  - Turn `BLEND` to $0\%$ (Dry), `VOLTAGE` to $45\%$, and activate `CLEAN GATE`.
  - The snare and kick will violently flicker and choke, producing an authentic analog noise-gate stutter without digital gating artifacts.
- **Alien Ring-Mod Lead:**
  - `TREMOLO`: ON, `RATE`: $450\text{ Hz}$, `DEPTH`: $+90\%$, `DYNAMIC`: ON.
  - Hard transient attacks produce explosive metallic clangor that dissolves into a smooth sustained fuzz tail.

---

## 📜 License & Trademarks

- **Code License:** Dual-licensed under [MIT](LICENSE) or [Apache-2.0](LICENSE).
- *Disclaimer:* Gamechanger Audio and Plasma Rack are registered trademarks of Gamechanger Audio. This software project is an independent open-source physical simulation developed for research, education, and artistic music production.
