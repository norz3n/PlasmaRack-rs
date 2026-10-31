//! Complete 1U Industrial Rackmount GUI layout for Plasma Rack Physical.
//!
//! Recreates the authentic front panel of the Gamechanger Audio Plasma Rack 1U hardware unit,
//! including Tremolo/Ring Mod, Optical Sustain, Oversaturate Octave-Up, Clean Gate,
//! 3-Band Baxandall EQ, Blend, Volume, and high-voltage xenon tube visualization.

use nih_plug::prelude::ParamSetter;
use nih_plug_egui::egui::{
    pos2, vec2, Button, Color32, CornerRadius, FontId, Painter, Rect, RichText, Sense, Stroke,
    StrokeKind, Ui,
};

use super::knob_widget::draw_knob_in_rect;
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
        Color32::from_rgb(15, 17, 21),
    );
    painter.rect_stroke(
        full_rect,
        CornerRadius::same(6),
        Stroke::new(1.5f32, Color32::from_rgb(38, 42, 52)),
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
    // Official Gamechanger Audio logo badge
    let logo_box = Rect::from_min_size(pos2(24.0, 9.0), vec2(20.0, 24.0));
    painter.rect_stroke(
        logo_box,
        CornerRadius::same(2),
        Stroke::new(1.0f32, Color32::from_rgb(90, 98, 115)),
        StrokeKind::Inside,
    );
    painter.text(
        logo_box.center(),
        nih_plug_egui::egui::Align2::CENTER_CENTER,
        "G\nC\nA",
        FontId::monospace(6.0),
        Color32::from_rgb(200, 206, 220),
    );

    // Official Typography
    painter.text(
        pos2(50.0, 8.0),
        nih_plug_egui::egui::Align2::LEFT_TOP,
        "PLASMA RACK",
        FontId::proportional(15.5),
        Color32::from_rgb(240, 244, 250),
    );
    painter.text(
        pos2(50.0, 24.0),
        nih_plug_egui::egui::Align2::LEFT_TOP,
        "HIGH VOLTAGE DISTORTION MODULE · 5.5 kV XENON DISCHARGE",
        FontId::monospace(7.0),
        Color32::from_rgb(120, 140, 160),
    );

    // State Annunciators
    draw_state_annunciators_at(ui, pos2(340.0, 12.0), state);

    // High Voltage Warning badge (official amber/red styling)
    let warning_rect = Rect::from_min_max(pos2(736.0, 12.0), pos2(876.0, 32.0));
    painter.rect_filled(warning_rect, CornerRadius::same(3), Color32::from_rgb(38, 14, 16));
    painter.rect_stroke(
        warning_rect,
        CornerRadius::same(3),
        Stroke::new(1.0f32, Color32::from_rgb(160, 35, 35)),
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
    // MAIN 4 PANELS: Y = 44.0 .. 316.0 (Height = 272.0)
    // ==============================================================

    // --------------------------------------------------------------
    // PANEL 1: INPUT & TREMOLO (x: 24.0 .. 206.0, width: 182.0)
    // --------------------------------------------------------------
    let panel1_rect = Rect::from_min_size(pos2(24.0, 44.0), vec2(182.0, 272.0));
    draw_panel_box(&painter, panel1_rect, "INPUT & TREMOLO");

    // Top Button Row: PAD & CLEAN/DIRTY TOGGLE
    let slot_pad = Rect::from_min_max(pos2(30.0, 70.0), pos2(110.0, 90.0));
    let pad_val = params.pad.value();
    if draw_toggle_button(ui, slot_pad, "PAD -20dB", pad_val, Color32::from_rgb(255, 59, 48)) {
        setter.set_parameter(&params.pad, !pad_val);
    }

    let slot_dirty = Rect::from_min_max(pos2(116.0, 70.0), pos2(200.0, 90.0));
    let dirty_val = params.clean_dirty_blend.value();
    if draw_toggle_button(ui, slot_dirty, if dirty_val { "DIRTY BLEND" } else { "CLEAN BLEND" }, dirty_val, Color32::from_rgb(255, 159, 10)) {
        setter.set_parameter(&params.clean_dirty_blend, !dirty_val);
    }

    // Knobs: Tremolo Depth & Rate
    let slot_depth = Rect::from_min_max(pos2(30.0, 96.0), pos2(112.0, 196.0));
    draw_knob_in_rect(
        ui,
        slot_depth,
        setter,
        &params.tremolo_depth,
        "DEPTH",
        Color32::from_rgb(0, 225, 255),
    );

    let slot_rate = Rect::from_min_max(pos2(118.0, 96.0), pos2(200.0, 196.0));
    draw_knob_in_rect(
        ui,
        slot_rate,
        setter,
        &params.tremolo_rate,
        "RATE",
        Color32::from_rgb(0, 225, 255),
    );

    // Tremolo Buttons: TREMOLO & DYNAMIC
    let slot_trem = Rect::from_min_max(pos2(30.0, 202.0), pos2(112.0, 222.0));
    let trem_val = params.tremolo.value();
    if draw_toggle_button(ui, slot_trem, "TREMOLO", trem_val, Color32::from_rgb(50, 215, 75)) {
        setter.set_parameter(&params.tremolo, !trem_val);
    }

    let slot_dyn = Rect::from_min_max(pos2(118.0, 202.0), pos2(200.0, 222.0));
    let dyn_val = params.tremolo_dynamic.value();
    if draw_toggle_button(ui, slot_dyn, "DYNAMIC", dyn_val, Color32::from_rgb(255, 180, 20)) {
        setter.set_parameter(&params.tremolo_dynamic, !dyn_val);
    }

    // Bottom Knob: Input Preamp Gain
    let slot_gain = Rect::from_min_max(pos2(65.0, 226.0), pos2(165.0, 310.0));
    draw_knob_in_rect(
        ui,
        slot_gain,
        setter,
        &params.input_gain,
        "INPUT GAIN",
        Color32::from_rgb(0, 225, 255),
    );

    // --------------------------------------------------------------
    // PANEL 2: PLASMA CORE & DRIVE (x: 214.0 .. 396.0, width: 182.0)
    // --------------------------------------------------------------
    let panel2_rect = Rect::from_min_size(pos2(214.0, 44.0), vec2(182.0, 272.0));
    draw_panel_box(&painter, panel2_rect, "PLASMA CORE & DRIVE");

    // Row 1 Knobs: Voltage & Threshold
    let slot_voltage = Rect::from_min_max(pos2(220.0, 70.0), pos2(302.0, 170.0));
    draw_knob_in_rect(
        ui,
        slot_voltage,
        setter,
        &params.voltage,
        "VOLTAGE",
        Color32::from_rgb(180, 85, 255),
    );

    let slot_threshold = Rect::from_min_max(pos2(308.0, 70.0), pos2(390.0, 170.0));
    draw_knob_in_rect(
        ui,
        slot_threshold,
        setter,
        &params.gate_threshold,
        "THRESHOLD",
        Color32::from_rgb(255, 180, 50),
    );

    // Row 2 Buttons: SUSTAIN & OVERSATURATE
    let slot_sustain = Rect::from_min_max(pos2(220.0, 176.0), pos2(302.0, 198.0));
    let sustain_val = params.sustain.value();
    if draw_toggle_button(ui, slot_sustain, "SUSTAIN", sustain_val, Color32::from_rgb(255, 180, 20)) {
        setter.set_parameter(&params.sustain, !sustain_val);
    }

    let slot_oversat = Rect::from_min_max(pos2(308.0, 176.0), pos2(390.0, 198.0));
    let oversat_val = params.oversaturate.value();
    if draw_toggle_button(ui, slot_oversat, "OVERSATURATE", oversat_val, Color32::from_rgb(255, 69, 58)) {
        setter.set_parameter(&params.oversaturate, !oversat_val);
    }

    // Row 3 Knobs: Physical Lab (Gap Distance & Gas Pressure)
    let slot_gap = Rect::from_min_max(pos2(220.0, 204.0), pos2(302.0, 306.0));
    draw_knob_in_rect(
        ui,
        slot_gap,
        setter,
        &params.gap_distance,
        "GAP DIST",
        Color32::from_rgb(70, 210, 255),
    );

    let slot_pressure = Rect::from_min_max(pos2(308.0, 204.0), pos2(390.0, 306.0));
    draw_knob_in_rect(
        ui,
        slot_pressure,
        setter,
        &params.pressure,
        "PRESSURE",
        Color32::from_rgb(70, 210, 255),
    );

    // --------------------------------------------------------------
    // PANEL 3: XENON DISCHARGE CHAMBER (x: 404.0 .. 684.0, width: 280.0)
    // --------------------------------------------------------------
    let panel3_rect = Rect::from_min_size(pos2(404.0, 44.0), vec2(280.0, 272.0));
    draw_panel_box(&painter, panel3_rect, "XENON DISCHARGE CHAMBER");

    // Central Photorealistic Xenon Plasma Tube Widget
    let tube_rect = Rect::from_min_max(pos2(412.0, 70.0), pos2(676.0, 186.0));
    draw_plasma_tube(
        ui,
        tube_rect,
        state,
        voltage_kv,
        arc_current_ma,
        audio_peak,
        time_sec,
    );

    // Dual Phosphor CRT Oscilloscope Widget
    let scope_rect = Rect::from_min_max(pos2(412.0, 194.0), pos2(676.0, 310.0));
    draw_scope_screen(ui, scope_rect, &scope_buffer, voltage_kv, arc_current_ma);

    // --------------------------------------------------------------
    // PANEL 4: BAXANDALL EQ & MASTER (x: 692.0 .. 876.0, width: 184.0)
    // --------------------------------------------------------------
    let panel4_rect = Rect::from_min_size(pos2(692.0, 44.0), vec2(184.0, 272.0));
    draw_panel_box(&painter, panel4_rect, "BAXANDALL EQ & MASTER");

    // Row 1 Knobs: 3-Band Baxandall EQ (Low, Mid, High)
    let slot_low = Rect::from_min_max(pos2(696.0, 70.0), pos2(752.0, 170.0));
    draw_knob_in_rect(
        ui,
        slot_low,
        setter,
        &params.eq_low,
        "LOW 10Hz",
        Color32::from_rgb(180, 215, 240),
    );

    let slot_mid = Rect::from_min_max(pos2(756.0, 70.0), pos2(812.0, 170.0));
    draw_knob_in_rect(
        ui,
        slot_mid,
        setter,
        &params.eq_mid,
        "MID 600Hz",
        Color32::from_rgb(180, 215, 240),
    );

    let slot_high = Rect::from_min_max(pos2(816.0, 70.0), pos2(872.0, 170.0));
    draw_knob_in_rect(
        ui,
        slot_high,
        setter,
        &params.eq_high,
        "HIGH 20kHz",
        Color32::from_rgb(180, 215, 240),
    );

    // Row 2 Buttons: CLEAN EQ & CLEAN GATE
    let slot_cleaneq = Rect::from_min_max(pos2(698.0, 176.0), pos2(780.0, 198.0));
    let cleaneq_val = params.clean_eq.value();
    if draw_toggle_button(ui, slot_cleaneq, "CLEAN EQ", cleaneq_val, Color32::from_rgb(191, 90, 242)) {
        setter.set_parameter(&params.clean_eq, !cleaneq_val);
    }

    let slot_cleangate = Rect::from_min_max(pos2(788.0, 176.0), pos2(870.0, 198.0));
    let cleangate_val = params.clean_gate.value();
    if draw_toggle_button(ui, slot_cleangate, "CLEAN GATE", cleangate_val, Color32::from_rgb(0, 225, 255)) {
        setter.set_parameter(&params.clean_gate, !cleangate_val);
    }

    // Row 3 Knobs: BLEND & VOLUME
    let slot_blend = Rect::from_min_max(pos2(698.0, 204.0), pos2(780.0, 306.0));
    draw_knob_in_rect(
        ui,
        slot_blend,
        setter,
        &params.wet_dry,
        "BLEND",
        Color32::from_rgb(0, 225, 255),
    );

    let slot_volume = Rect::from_min_max(pos2(788.0, 204.0), pos2(870.0, 306.0));
    draw_knob_in_rect(
        ui,
        slot_volume,
        setter,
        &params.output_gain,
        "VOLUME",
        Color32::from_rgb(255, 180, 50),
    );

    // ==============================================================
    // FOOTER: System Controls, Oversampling, Stereo
    // ==============================================================
    let footer_rect = Rect::from_min_size(pos2(24.0, 322.0), vec2(852.0, 38.0));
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
        pos2(36.0, 341.0),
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
        let btn_rect = Rect::from_min_size(pos2(os_x, 330.0), vec2(btn_w, 22.0));
        let selected = current_os == mode;
        let btn = Button::new(
            RichText::new(label)
                .font(FontId::monospace(9.0))
                .color(if selected {
                    Color32::from_rgb(10, 16, 22)
                } else {
                    Color32::from_rgb(150, 158, 172)
                }),
        )
        .fill(if selected {
            Color32::from_rgb(0, 225, 255)
        } else {
            Color32::from_rgb(20, 23, 30)
        })
        .stroke(if selected {
            Stroke::new(1.0f32, Color32::from_rgb(120, 240, 255))
        } else {
            Stroke::new(1.0f32, Color32::from_rgb(34, 38, 48))
        })
        .corner_radius(CornerRadius::same(3));

        if ui.put(btn_rect, btn).clicked() {
            setter.set_parameter(&params.oversampling, mode);
        }
        os_x += btn_w + 4.0;
    }

    // True Stereo Toggle Button
    let stereo_rect = Rect::from_min_size(pos2(320.0, 330.0), vec2(128.0, 22.0));
    let stereo_val = params.true_stereo.value();
    let stereo_btn = Button::new(
        RichText::new(if stereo_val {
            "TRUE STEREO: ON"
        } else {
            "TRUE STEREO: MONO"
        })
        .font(FontId::monospace(9.0))
        .color(if stereo_val {
            Color32::from_rgb(8, 22, 12)
        } else {
            Color32::from_rgb(150, 155, 165)
        }),
    )
    .fill(if stereo_val {
        Color32::from_rgb(50, 215, 75)
    } else {
        Color32::from_rgb(24, 27, 34)
    })
    .stroke(if stereo_val {
        Stroke::new(1.0f32, Color32::from_rgb(130, 250, 150))
    } else {
        Stroke::new(1.0f32, Color32::from_rgb(34, 38, 48))
    })
    .corner_radius(CornerRadius::same(3));

    if ui.put(stereo_rect, stereo_btn).clicked() {
        setter.set_parameter(&params.true_stereo, !stereo_val);
    }

    // Hardware status watermark on right
    painter.text(
        pos2(864.0, 341.0),
        nih_plug_egui::egui::Align2::RIGHT_CENTER,
        "GAMECHANGER AUDIO EMULATION",
        FontId::monospace(8.5),
        Color32::from_rgb(75, 82, 96),
    );
}

fn draw_panel_box(painter: &Painter, rect: Rect, title: &str) {
    // Outer panel box
    painter.rect_filled(rect, CornerRadius::same(5), Color32::from_rgb(12, 14, 18));
    painter.rect_stroke(
        rect,
        CornerRadius::same(5),
        Stroke::new(1.0f32, Color32::from_rgb(30, 34, 42)),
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
        Color32::from_rgb(18, 20, 26),
    );
    painter.line_segment(
        [pos2(rect.min.x, rect.min.y + 22.0), pos2(rect.max.x, rect.min.y + 22.0)],
        Stroke::new(1.0f32, Color32::from_rgb(30, 34, 42)),
    );

    // Title in header banner
    let title_pos = pos2(rect.min.x + 8.0, rect.min.y + 5.0);
    painter.text(
        title_pos,
        nih_plug_egui::egui::Align2::LEFT_TOP,
        title,
        FontId::monospace(8.0),
        Color32::from_rgb(130, 138, 155),
    );
}

fn draw_toggle_button(
    ui: &mut Ui,
    rect: Rect,
    label: &str,
    is_active: bool,
    active_color: Color32,
) -> bool {
    let response = ui.allocate_rect(rect, Sense::click());
    let painter = ui.painter_at(rect);

    // Physical pushbutton tactile body
    let bg_color = if is_active {
        Color32::from_rgb(26, 30, 38)
    } else {
        Color32::from_rgb(18, 20, 26)
    };
    let border_stroke = if is_active {
        Stroke::new(1.0f32, Color32::from_rgb(55, 62, 78))
    } else {
        Stroke::new(1.0f32, Color32::from_rgb(30, 34, 44))
    };

    painter.rect_filled(rect, CornerRadius::same(3), bg_color);
    painter.rect_stroke(rect, CornerRadius::same(3), border_stroke, StrokeKind::Inside);

    // Authentic hardware indicator LED jewel on left
    let led_center = pos2(rect.min.x + 8.5, rect.center().y);
    let led_radius = 2.8;

    if is_active {
        // Soft outer radial glow
        painter.circle_filled(
            led_center,
            led_radius + 2.2,
            Color32::from_rgba_premultiplied(
                (active_color.r() as f32 * 0.35) as u8,
                (active_color.g() as f32 * 0.35) as u8,
                (active_color.b() as f32 * 0.35) as u8,
                75,
            ),
        );
        // Active illuminated core
        painter.circle_filled(led_center, led_radius, active_color);
        // Specular highlight dot
        painter.circle_filled(
            pos2(led_center.x - 0.7, led_center.y - 0.7),
            0.9,
            Color32::WHITE,
        );
    } else {
        // Dark unlit bezel lens
        painter.circle_filled(led_center, led_radius, Color32::from_rgb(26, 29, 36));
        painter.circle_stroke(
            led_center,
            led_radius,
            Stroke::new(1.0f32, Color32::from_rgb(40, 44, 54)),
        );
    }

    // Button label shifted slightly right to center comfortably next to LED
    let text_color = if is_active {
        Color32::from_rgb(240, 244, 252)
    } else {
        Color32::from_rgb(125, 132, 146)
    };

    painter.text(
        pos2(rect.min.x + 13.0 + (rect.width() - 13.0) * 0.5, rect.center().y),
        nih_plug_egui::egui::Align2::CENTER_CENTER,
        label,
        FontId::monospace(8.0),
        text_color,
    );

    response.clicked()
}
