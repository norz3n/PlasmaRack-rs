use plasma_rack::dsp::arc::{ArcConductanceDynamics, ArcState};
use plasma_rack::dsp::constants::xenon::*;
use plasma_rack::dsp::engine::{DischargeState, EngineParams, PlasmaPhysicsEngine};
use plasma_rack::dsp::harmonics::HarmonicGenerator;
use plasma_rack::dsp::lookup_tables::PhysicsLookupTables;
use plasma_rack::dsp::noise::PlasmaNoiseSynthesizer;
use plasma_rack::dsp::oversampling::{ChannelOversampler, OversamplingFactor};
use plasma_rack::dsp::tone_stack::ToneStack;
use plasma_rack::dsp::townsend::{TownsendSimulator, TownsendState};
use plasma_rack::dsp::voltage_mapper::VoltageMapper;

#[test]
fn test_xenon_physical_constants_integrity() {
    assert_eq!(IONIZATION_ENERGY_EV, 12.13);
    assert_eq!(EXCITATION_ENERGY_EV, 8.4);
    assert_eq!(MAX_VOLTAGE, 5500.0);
    assert!(RAETHER_MEEK_THRESHOLD >= 18.0);
    assert!(TOWNSEND_A > 0.0);
    assert!(TOWNSEND_B > 0.0);
}

#[test]
fn test_lookup_tables_interpolation() {
    let tables = PhysicsLookupTables::new();

    // Below ionization energy: 0.0
    assert_eq!(tables.get_ionization_rate(5.0), 0.0);
    // Above ionization energy: positive
    let rate_15 = tables.get_ionization_rate(15.0);
    let rate_20 = tables.get_ionization_rate(20.0);
    assert!(rate_15 > 0.0);
    assert!(rate_20 > rate_15);

    // Excitation rate
    assert_eq!(tables.get_excitation_rate(5.0), 0.0);
    assert!(tables.get_excitation_rate(10.0) > 0.0);

    // Townsend alpha
    let alpha = tables.get_townsend_alpha(1.0e6, 180.0);
    assert!(alpha > 0.0);
}

#[test]
fn test_voltage_mapper_dynamics() {
    let mut mapper = VoltageMapper::new(44100.0);

    // Zero input produces zero voltage (discharge extinguishes in silence)
    let v0 = mapper.process(0.0, 0.5);
    assert_eq!(v0, 0.0);

    // Full scale input ramps voltage up toward maximum
    let mut v = 0.0;
    for _ in 0..100 {
        v = mapper.process(1.0, 1.0);
    }
    assert!(v > 1000.0);
    assert!(v <= MAX_VOLTAGE);
}

#[test]
fn test_townsend_avalanche_and_raether_meek() {
    let tables = PhysicsLookupTables::new();
    let sim = TownsendSimulator::new();
    let mut state = TownsendState::default();

    let gap_m = 4.0e-3;
    let electric_field = 5.0e6; // 50 kV/cm intense field
    let pressure_torr = 150.0;
    let dt = 1.0 / 192000.0;

    let mut reached_raether_meek = false;
    for _ in 0..1000 {
        if sim.simulate(
            &mut state,
            electric_field,
            pressure_torr,
            gap_m,
            dt,
            &tables,
        ) {
            reached_raether_meek = true;
            break;
        }
    }

    assert!(reached_raether_meek);
    assert!(state.critical_integral >= RAETHER_MEEK_THRESHOLD);
    assert!(state.electron_density > 1.0e10);
}

#[test]
fn test_arc_conductance_dynamics_and_quenching() {
    let dynamics = ArcConductanceDynamics::new();
    let mut state = ArcState::default();
    dynamics.initialize_arc(&mut state, 0.5);

    assert_eq!(state.conductance_mayr, 0.5);
    assert_eq!(state.conductance_cassie, 0.5);

    let dt = 1.0 / 96000.0;

    // High voltage sustains arc current
    let current = dynamics.update(&mut state, 3000.0, dt);
    assert!(current > 0.0);
    assert!(dynamics.is_active(&state));

    // Zero voltage quenches arc
    for _ in 0..500 {
        dynamics.update(&mut state, 0.0, dt);
    }
    assert!(!dynamics.is_active(&state));
    assert_eq!(state.current, 0.0);
}

#[test]
fn test_harmonic_generator_stability() {
    let tables = PhysicsLookupTables::new();
    let mut gen = HarmonicGenerator::new();

    for i in 0..100 {
        let x = (i as f32 / 100.0) * 2.0 - 1.0;
        let harm = gen.generate(x, 4.0, 0.0, 1.0, &tables);
        assert!(!harm.is_nan());
        assert!(!harm.is_infinite());
        assert!(harm.abs() <= 2.5);
    }
}

#[test]
fn test_noise_synthesizer() {
    let mut synth = PlasmaNoiseSynthesizer::new(12345);
    let sample = synth.process(1.0e16, 3.0, 0.5);
    assert!(!sample.is_nan());
    assert!(!sample.is_infinite());
}

#[test]
fn test_tone_stack_stability() {
    let mut eq = ToneStack::new();
    eq.update(44100.0, 6.0, -3.0, 4.0);

    for _ in 0..1000 {
        let out = eq.process(0.5);
        assert!(!out.is_nan());
        assert!(!out.is_infinite());
    }
}

#[test]
fn test_oversampler_impulse_response() {
    for factor in [
        OversamplingFactor::X1,
        OversamplingFactor::X2,
        OversamplingFactor::X4,
        OversamplingFactor::X8,
    ] {
        let mut os = ChannelOversampler::new(factor);

        // Process a 1.0 impulse followed by zeroes
        let mut max_val = 0.0f32;
        for s in 0..128 {
            let in_val = if s == 0 { 1.0 } else { 0.0 };
            let out = os.process_sample(in_val, |sub| sub * 0.95);
            assert!(!out.is_nan());
            assert!(!out.is_infinite());
            max_val = max_val.max(out.abs());
        }
        assert!(max_val > 0.0);
    }
}

#[test]
fn test_full_physics_engine_end_to_end() {
    let tables = PhysicsLookupTables::new();
    let mut engine = PlasmaPhysicsEngine::new(96000.0, 0xcafe_beef);
    let params = EngineParams {
        plasma_voltage: 0.75,
        pressure_torr: 180.0,
        gap_distance_mm: 4.0,
        harmonic_emphasis_db: 3.0,
        noise_amount: 0.2,
        acoustic_fx: 0.25,
        gate_threshold: 0.2,
    };

    // Feed a simulated guitar sine wave
    let prep = params.prepare();

    let mut state_counts = [0usize; 4];
    let mut arc_occurred = false;
    for i in 0..4800 {
        let t = i as f32 / 96000.0;
        let sine_in = (2.0 * std::f32::consts::PI * 220.0 * t).sin() * 0.9;
        let out = engine.process_sample(sine_in, &prep, &tables);

        assert!(!out.is_nan(), "Output must never be NaN");
        assert!(!out.is_infinite(), "Output must never be infinite");
        assert!(out.abs() <= 1.0, "Output must be soft limited to [-1, 1]");

        let st = engine.state() as usize;
        state_counts[st] += 1;
        if engine.state() == DischargeState::Arc {
            arc_occurred = true;
        }
    }

    println!("State counts [Idle, Townsend, Streamer, Arc]: {:?}", state_counts);
    assert!(arc_occurred, "Discharge state should transition into Arc under strong drive. State counts: {:?}", state_counts);

    // Feed silence and verify that arc cleanly quenches back to Idle!
    for _ in 0..4800 {
        let out = engine.process_sample(0.0, &prep, &tables);
        assert!(!out.is_nan());
    }
    assert_eq!(
        engine.state(),
        DischargeState::Idle,
        "Discharge must quench back to Idle after input goes silent"
    );

}
