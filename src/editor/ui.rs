//! Complete 1U Industrial Rackmount GUI layout for Plasma Rack Physical.

use nih_plug::prelude::ParamSetter;
use nih_plug_egui::egui::{
    pos2, vec2, Button, Color32, CornerRadius, FontId, Painter, Rect, RichText, Stroke,
    StrokeKind, Ui,
};

use super::knob_widget::{draw_compact_knob_in_rect, draw_knob_in_rect};
use super::scope_widget::{draw_scope_screen, draw_state_annunciators_at};
use super::tube_widget::draw_plasma_tube;
use crate::params::{OversamplingMode, PlasmaRackParams};
use crate::telemetry::{SharedTelemetry, SCOPE_SAMPLES};
use std::sync::atomic::Ordering;

/// Renders the complete 1U rackmount faceplate and controls.
pub fn render_plasma_rack_editor(
    ui: &mut Ui,
    params: &PlasmaRackParams,
    setter: &ParamSetter,
    telemetry: &SharedTelemetry,
    time_sec: f32,
) {
    let full_rect = ui.available_rect_before_wrap();
    let painter = ui.painter().clone();

    // 1. Rack chassis background (anodized dark steel)
    painter.rect_filled(
        full_rect,
        CornerRadius::same(6),
        Color32::from_rgb(16, 18, 22),
    );
    painter.rect_stroke(
        full_rect,
        CornerRadius::same(6),
        Stroke::new(1.5f32, Color32::from_rgb(40, 44, 54)),
        StrokeKind::Inside,
    );

    // 2. 1U Rack ears on left and right
    let ear_w = 20.0;
    let left_ear = Rect::from_min_size(full_rect.min, vec2(ear_w, full_rect.height()));
    let right_ear = Rect::from_min_size(
        pos2(full_rect.max.x - ear_w, full_rect.min.y),
        vec2(ear_w, full_rect.height()),
    );

    for ear in [left_ear, right_ear] {
        painter.rect_filled(ear, CornerRadius::same(3), Color32::from_rgb(22, 24, 30));
        painter.rect_stroke(
            ear,
            CornerRadius::same(3),
            Stroke::new(1.0f32, Color32::from_rgb(42, 46, 56)),
            StrokeKind::Inside,
        );

        // Rack mounting screw slots
        for dy in [24.0, full_rect.height() - 24.0] {
            let slot_center = pos2(ear.center().x, full_rect.min.y + dy);
            painter.rect_filled(
                Rect::from_center_size(slot_center, vec2(10.0, 14.0)),
                CornerRadius::same(5),
                Color32::from_rgb(9, 10, 13),
            );
            painter.circle_filled(slot_center, 3.5, Color32::from_rgb(110, 115, 130));
        }
    }

    // Query lock-free real-time telemetry
    let voltage_kv = telemetry.voltage_kv.load(Ordering::Relaxed);
    let arc_current_ma = telemetry.arc_current_ma.load(Ordering::Relaxed);
    let state = telemetry.discharge_state.load(Ordering::Relaxed);
    let audio_peak = telemetry.audio_peak.load(Ordering::Relaxed);

    let mut scope_buffer = [0.0f32; SCOPE_SAMPLES];
    telemetry.read_scope(&mut scope_buffer);

    // ==============================================================
    // HEADER BAR: Brand, Model, Status Annunciators, Danger Badge
    // ==============================================================
    painter.text(
        pos2(24.0, 8.0),
        nih_plug_egui::egui::Align2::LEFT_TOP,
        "PLASMA RACK",
        FontId::proportional(15.0),
        Color32::from_rgb(255, 160, 40),
    );
    painter.text(
        pos2(24.0, 24.0),
        nih_plug_egui::egui::Align2::LEFT_TOP,
        "HIGH VOLTAGE GAS DISCHARGE",
        FontId::monospace(7.5),
        Color32::from_rgb(130, 135, 150),
    );

    // State Annunciators
    draw_state_annunciators_at(ui, pos2(240.0, 12.0), state);

    // High Voltage Warning badge
    let warning_rect = Rect::from_min_max(pos2(696.0, 12.0), pos2(836.0, 32.0));
    painter.rect_filled(warning_rect, CornerRadius::same(3), Color32::from_rgb(35, 15, 15));
    painter.rect_stroke(
        warning_rect,
        CornerRadius::same(3),
        Stroke::new(1.0f32, Color32::from_rgb(120, 35, 30)),
        StrokeKind::Inside,
    );
    painter.text(
        warning_rect.center(),
        nih_plug_egui::egui::Align2::CENTER_CENTER,
        "⚡ DANGER 5500V ⚡",
        FontId::monospace(9.5),
        Color32::from_rgb(255, 75, 55),
    );

    // ==============================================================
    // MAIN 3 PANELS: Y = 44.0 .. 296.0 (Height = 252.0)
    // ==============================================================

    // Panel 1: PLASMA CORE / DRIVE (x: 24.0 .. 258.0, width: 234.0)
    let panel1_rect = Rect::from_min_size(pos2(24.0, 44.0), vec2(234.0, 252.0));
    draw_panel_box(&painter, panel1_rect, "PLASMA CORE / DRIVE");

    // Row 1: Voltage & Pressure (y: 72.0 .. 178.0, height: 106.0)
    let slot_voltage = Rect::from_min_max(pos2(32.0, 72.0), pos2(137.0, 178.0));
    draw_knob_in_rect(
        ui,
        slot_voltage,
        setter,
        &params.voltage,
        "VOLTAGE",
        Color32::from_rgb(210, 80, 255),
    );

    let slot_pressure = Rect::from_min_max(pos2(145.0, 72.0), pos2(250.0, 178.0));
    draw_knob_in_rect(
        ui,
        slot_pressure,
        setter,
        &params.pressure,
        "PRESSURE",
        Color32::from_rgb(255, 180, 50),
    );

    // Row 2: Gap Distance & Threshold (y: 184.0 .. 290.0, height: 106.0)
    let slot_gap = Rect::from_min_max(pos2(32.0, 184.0), pos2(137.0, 290.0));
    draw_knob_in_rect(
        ui,
        slot_gap,
        setter,
        &params.gap_distance,
        "GAP DIST",
        Color32::from_rgb(60, 220, 255),
    );

    let slot_threshold = Rect::from_min_max(pos2(145.0, 184.0), pos2(250.0, 290.0));
    draw_knob_in_rect(
        ui,
        slot_threshold,
        setter,
        &params.gate_threshold,
        "THRESHOLD",
        Color32::from_rgb(255, 90, 80),
    );

    // Panel 2: DISCHARGE CHAMBER & TELEMETRY (x: 268.0 .. 592.0, width: 324.0)
    let panel2_rect = Rect::from_min_size(pos2(268.0, 44.0), vec2(324.0, 252.0));
    draw_panel_box(&painter, panel2_rect, "HIGH-VOLTAGE XENON TUBE");

    // Central Discharge Tube Widget (aligned with Row 1)
    let tube_rect = Rect::from_min_max(pos2(276.0, 72.0), pos2(584.0, 178.0));
    draw_plasma_tube(
        ui,
        tube_rect,
        state,
        voltage_kv,
        arc_current_ma,
        audio_peak,
        time_sec,
    );

    // Dual Phosphor CRT Oscilloscope Widget (aligned with Row 2)
    let scope_rect = Rect::from_min_max(pos2(276.0, 184.0), pos2(584.0, 290.0));
    draw_scope_screen(ui, scope_rect, &scope_buffer, voltage_kv, arc_current_ma);

    // Panel 3: TEXTURE & TONE STACK (x: 602.0 .. 836.0, width: 234.0)
    let panel3_rect = Rect::from_min_size(pos2(602.0, 44.0), vec2(234.0, 252.0));
    draw_panel_box(&painter, panel3_rect, "TEXTURE & TONE STACK");

    // Row 1: Texture (Harmonic, Noise, Acoustic) (y: 72.0 .. 178.0, height: 106.0)
    let slot_harmonic = Rect::from_min_max(pos2(610.0, 72.0), pos2(678.0, 178.0));
    draw_knob_in_rect(
        ui,
        slot_harmonic,
        setter,
        &params.harmonic_emphasis,
        "HARMONIC",
        Color32::from_rgb(180, 100, 255),
    );

    let slot_noise = Rect::from_min_max(pos2(684.0, 72.0), pos2(754.0, 178.0));
    draw_knob_in_rect(
        ui,
        slot_noise,
        setter,
        &params.noise_amount,
        "NOISE",
        Color32::from_rgb(70, 240, 170),
    );

    let slot_acoustic = Rect::from_min_max(pos2(760.0, 72.0), pos2(830.0, 178.0));
    draw_knob_in_rect(
        ui,
        slot_acoustic,
        setter,
        &params.acoustic_fx,
        "ACOUSTIC",
        Color32::from_rgb(70, 190, 255),
    );

    // Row 2: 3-Band Tone Stack (Bass, Mid, Treble) (y: 184.0 .. 290.0, height: 106.0)
    let slot_bass = Rect::from_min_max(pos2(610.0, 184.0), pos2(678.0, 290.0));
    draw_knob_in_rect(
        ui,
        slot_bass,
        setter,
        &params.eq_low,
        "BASS",
        Color32::from_rgb(255, 140, 60),
    );

    let slot_mid = Rect::from_min_max(pos2(684.0, 184.0), pos2(754.0, 290.0));
    draw_knob_in_rect(
        ui,
        slot_mid,
        setter,
        &params.eq_mid,
        "MID",
        Color32::from_rgb(255, 200, 70),
    );

    let slot_treble = Rect::from_min_max(pos2(760.0, 184.0), pos2(830.0, 290.0));
    draw_knob_in_rect(
        ui,
        slot_treble,
        setter,
        &params.eq_high,
        "TREBLE",
        Color32::from_rgb(255, 230, 100),
    );

    // ==============================================================
    // FOOTER: System Controls, Oversampling, Stereo, Mix & Master Gain
    // ==============================================================
    let footer_rect = Rect::from_min_size(pos2(24.0, 302.0), vec2(812.0, 40.0));
    painter.rect_filled(
        footer_rect,
        CornerRadius::same(4),
        Color32::from_rgb(13, 15, 19),
    );
    painter.rect_stroke(
        footer_rect,
        CornerRadius::same(4),
        Stroke::new(1.0f32, Color32::from_rgb(30, 34, 42)),
        StrokeKind::Inside,
    );

    // Oversampling Label
    painter.text(
        pos2(36.0, 322.0),
        nih_plug_egui::egui::Align2::LEFT_CENTER,
        "OVERSAMPLING:",
        FontId::monospace(9.0),
        Color32::from_rgb(150, 155, 170),
    );

    // Oversampling Buttons
    let current_os = params.oversampling.value();
    let os_options = [
        (OversamplingMode::X1, "1x", 32.0),
        (OversamplingMode::X2, "2x", 32.0),
        (OversamplingMode::X4, "4x", 32.0),
        (OversamplingMode::X8, "8x Ultra", 64.0),
    ];

    let mut os_x = 136.0;
    for (mode, label, btn_w) in os_options {
        let btn_rect = Rect::from_min_size(pos2(os_x, 311.0), vec2(btn_w, 22.0));
        let selected = current_os == mode;
        let btn = Button::new(
            RichText::new(label)
                .font(FontId::monospace(9.0))
                .color(if selected {
                    Color32::from_rgb(10, 15, 20)
                } else {
                    Color32::from_rgb(160, 165, 180)
                }),
        )
        .fill(if selected {
            Color32::from_rgb(60, 220, 255)
        } else {
            Color32::from_rgb(22, 25, 32)
        })
        .corner_radius(CornerRadius::same(3));

        if ui.put(btn_rect, btn).clicked() {
            setter.set_parameter(&params.oversampling, mode);
        }
        os_x += btn_w + 4.0;
    }

    // True Stereo Toggle Button
    let stereo_rect = Rect::from_min_size(pos2(320.0, 311.0), vec2(128.0, 22.0));
    let stereo_val = params.true_stereo.value();
    let stereo_btn = Button::new(
        RichText::new(if stereo_val {
            "TRUE STEREO: ON"
        } else {
            "TRUE STEREO: MONO"
        })
        .font(FontId::monospace(9.0))
        .color(if stereo_val {
            Color32::from_rgb(10, 20, 15)
        } else {
            Color32::from_rgb(150, 150, 160)
        }),
    )
    .fill(if stereo_val {
        Color32::from_rgb(70, 240, 150)
    } else {
        Color32::from_rgb(28, 31, 38)
    })
    .corner_radius(CornerRadius::same(3));

    if ui.put(stereo_rect, stereo_btn).clicked() {
        setter.set_parameter(&params.true_stereo, !stereo_val);
    }

    // Master Knobs on right
    let slot_wet_dry = Rect::from_min_size(pos2(560.0, 306.0), vec2(128.0, 32.0));
    draw_compact_knob_in_rect(
        ui,
        slot_wet_dry,
        setter,
        &params.wet_dry,
        "DRY / WET",
        Color32::from_rgb(60, 210, 255),
    );

    let slot_output = Rect::from_min_size(pos2(698.0, 306.0), vec2(128.0, 32.0));
    draw_compact_knob_in_rect(
        ui,
        slot_output,
        setter,
        &params.output_gain,
        "OUTPUT",
        Color32::from_rgb(255, 180, 50),
    );
}

fn draw_panel_box(painter: &Painter, rect: Rect, title: &str) {
    // Outer panel box
    painter.rect_filled(rect, CornerRadius::same(5), Color32::from_rgb(12, 14, 18));
    painter.rect_stroke(
        rect,
        CornerRadius::same(5),
        Stroke::new(1.0f32, Color32::from_rgb(32, 36, 44)),
        StrokeKind::Inside,
    );

    // Header banner stripe
    let header_rect = Rect::from_min_size(rect.min, vec2(rect.width(), 22.0));
    painter.rect_filled(
        header_rect,
        CornerRadius {
            nw: 5,
            ne: 5,
            sw: 0,
            se: 0,
        },
        Color32::from_rgb(18, 21, 27),
    );
    painter.line_segment(
        [pos2(rect.min.x, rect.min.y + 22.0), pos2(rect.max.x, rect.min.y + 22.0)],
        Stroke::new(1.0f32, Color32::from_rgb(32, 36, 44)),
    );

    // Title in header banner
    let title_pos = pos2(rect.min.x + 10.0, rect.min.y + 5.0);
    painter.text(
        title_pos,
        nih_plug_egui::egui::Align2::LEFT_TOP,
        title,
        FontId::monospace(8.5),
        Color32::from_rgb(130, 138, 155),
    );
}