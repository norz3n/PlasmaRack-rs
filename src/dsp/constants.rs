//! Physical constants for high-voltage xenon gas discharge simulation.
//!
//! Based on experimental physics data for xenon discharges at pressures of 100-300 Torr
//! and voltages up to 5500V as found in the Gamechanger Audio Plasma Rack / Pedal hardware.

/// Fundamental physical and atomic constants
pub mod xenon {
    /// First ionization energy of xenon (Xe -> Xe+ + e-) in eV.
    pub const IONIZATION_ENERGY_EV: f32 = 12.13;

    /// First excitation energy of xenon in eV.
    pub const EXCITATION_ENERGY_EV: f32 = 8.4;

    /// Metastable state energy of xenon in eV.
    pub const METASTABLE_ENERGY_EV: f32 = 9.4;

    /// Elementary electric charge in Coulombs.
    pub const ELEMENTARY_CHARGE_C: f32 = 1.602_176_63e-19;

    /// Electron rest mass in kg.
    pub const ELECTRON_MASS_KG: f32 = 9.109_383_7e-31;

    /// Boltzmann constant in J/K.
    pub const BOLTZMANN_CONSTANT_JK: f32 = 1.380_649e-23;

    /// First Townsend ionization coefficient A for xenon (in 1 / (cm * Torr)).
    pub const TOWNSEND_A: f32 = 12.0;

    /// First Townsend ionization coefficient B for xenon (in V / (cm * Torr)).
    pub const TOWNSEND_B: f32 = 180.0;

    /// Cathode secondary electron emission coefficient gamma (dimensionless).
    pub const SECONDARY_EMISSION_COEFF: f32 = 0.01;

    /// Electron drift velocity in xenon at typical E/p (m/s).
    pub const ELECTRON_DRIFT_VELOCITY: f32 = 1.0e5;

    /// Raether-Meek avalanche-to-streamer threshold integral: \int \alpha dx >= 18.0.
    pub const RAETHER_MEEK_THRESHOLD: f32 = 18.0;

    /// Streamer propagation minimum velocity (m/s).
    pub const STREAMER_VELOCITY_MIN: f32 = 1.0e5;

    /// Streamer propagation maximum velocity (m/s).
    pub const STREAMER_VELOCITY_MAX: f32 = 1.0e7;

    /// Streamer channel minimum radius (m).
    pub const STREAMER_RADIUS_MIN: f32 = 1.0e-4; // 0.1 mm

    /// Streamer channel maximum radius (m).
    pub const STREAMER_RADIUS_MAX: f32 = 1.0e-3; // 1.0 mm

    /// Stability field for positive streamer propagation in xenon (V/m).
    pub const E_STABILITY: f32 = 7.0e4; // 0.7 kV/cm

    /// Streamer head electric field enhancement factor.
    pub const FIELD_ENHANCEMENT_FACTOR: f32 = 3.5;

    /// Mayr model thermal cooling time constant (seconds).
    pub const TAU_MAYR: f32 = 1.0e-3; // 1.0 ms

    /// Mayr model power loss reference (Watts).
    pub const P0_MAYR: f32 = 100.0;

    /// Cassie model dynamic time constant (seconds).
    pub const TAU_CASSIE: f32 = 0.5e-3; // 0.5 ms

    /// Cassie model steady-state arc voltage reference (Volts).
    pub const U0_CASSIE: f32 = 50.0;

    /// Arc extinction current threshold (Amperes). Arc quenches below this current.
    pub const ARC_EXTINCTION_CURRENT: f32 = 0.01; // 10 mA

    /// Cathode + anode sheath fall voltage (Volts).
    pub const ARC_SHEATH_FALL_VOLTAGE: f32 = 15.0;

    /// Plasma electrical conductivity constant (S/m).
    pub const PLASMA_CONDUCTIVITY: f32 = 1.0e3;

    /// Maximum operational peak voltage (Volts).
    pub const MAX_VOLTAGE: f32 = 5500.0;

    /// DC bias / pre-charge voltage across the tube (Volts).
    pub const DC_OFFSET_VOLTAGE: f32 = 1000.0;

    /// Nominal gas breakdown voltage threshold (Volts).
    pub const V_BREAKDOWN_THRESHOLD: f32 = 3000.0;

    /// Characteristic voltage for stochastic breakdown probability (Volts).
    pub const V_CHARACTERISTIC: f32 = 1000.0;

    /// Breakdown probability slope parameter beta.
    pub const BREAKDOWN_BETA: f32 = 1.5;

    /// Minimum voltage to sustain an ongoing discharge (Volts).
    pub const MIN_SUSTAIN_VOLTAGE: f32 = 150.0;

    /// Low-frequency toroidal plasma rotation frequency in Hz.
    pub const TOROIDAL_FREQUENCY_HZ: f32 = 2.0;

    /// Convection modulation frequency range (Hz).
    pub const CONVECTION_FREQ_MIN: f32 = 10.0;
    pub const CONVECTION_FREQ_MAX: f32 = 100.0;

    /// Acoustic tube cavity resonance frequency range (Hz).
    pub const ACOUSTIC_FREQ_MIN: f32 = 40_000.0;
    pub const ACOUSTIC_FREQ_MAX: f32 = 60_000.0;
}
