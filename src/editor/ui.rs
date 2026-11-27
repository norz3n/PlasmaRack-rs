//! One-unit rack faceplate: silkscreened controls around the xenon tube window.
//!
//! Layout is a fixed 960 x 400 canvas laid out on a 4 px grid. The graphite
//! chrome carries no saturated color; the tube, scope trace and live indicators
//! are the only places where the discharge palette appears.

use nih_plug::prelude::ParamSetter;
use nih_plug_egui::egui::{
    pos2, vec2, Align2, Color32, CornerRadius, CursorIcon, FontId, Painter, Pos2, Rect, Sense,
    Stroke, StrokeKind, Ui,
};

use super::knob_widget::draw_knob_in_rect;
use super::scope_widget::{draw_scope_screen, draw_state_legend};
use super::theme;
use super::tube_widget::draw_plasma_tube;
use crate::params::{OversamplingMode, PlasmaRackParams};
use crate::telemetry::{SharedTelemetry, SCOPE_SAMPLES};
use std::sync::atomic::Ordering;

const CONTENT_LEFT: f32 = 48.0;
const CONTENT_RIGHT: f32 = 912.0;
const SECTION_LABEL_Y: f32 = 72.0;
const TOGGLE_HEIGHT: f32 = 28.0;
const FOOTER_RULE_Y: f32 = 356.0;
const FOOTER_CONTROL_Y: f32 = 360.0;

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

    draw_chassis(&painter, full_rect);

    let voltage_kv = telemetry.voltage_kv.load(Ordering::Relaxed);
    let arc_current_ma = telemetry.arc_current_ma.load(Ordering::Relaxed);
    let state = telemetry.discharge_state.load(Ordering::Relaxed);
    let audio_peak = telemetry.audio_peak.load(Ordering::Relaxed);

    let mut scope_buffer = [0.0f32; SCOPE_SAMPLES];
    telemetry.read_scope(&mut scope_buffer);

    draw_header(ui, &painter, voltage_kv, arc_current_ma, state);

    draw_section_label(&painter, CONTENT_LEFT, "Input & tremolo");
    draw_section_label(&painter, 244.0, "Plasma core & drive");
    draw_section_label(&painter, 440.0, "Baxandall EQ & master");
    draw_section_label(&painter, 632.0, "Xenon discharge chamber");

    // ----------------------------------------------------------------
    // Input & tremolo
    // ----------------------------------------------------------------
    let pad = params.pad.value();
    if draw_toggle_button(
        ui,
        toggle_rect(48.0, 88.0, 84.0, TOGGLE_HEIGHT),
        "Pad −20 dB",
        pad,
    ) {
        setter.set_parameter(&params.pad, !pad);
    }

    let dirty = params.clean_dirty_blend.value();
    if draw_toggle_button(
        ui,
        toggle_rect(144.0, 88.0, 84.0, TOGGLE_HEIGHT),
        "Dirty blend",
        dirty,
    ) {
        setter.set_parameter(&params.clean_dirty_blend, !dirty);
    }

    draw_knob_in_rect(
        ui,
        Rect::from_min_max(pos2(48.0, 128.0), pos2(132.0, 216.0)),
        setter,
        &params.tremolo_depth,
        "Depth",
    );
    draw_knob_in_rect(
        ui,
        Rect::from_min_max(pos2(144.0, 128.0), pos2(228.0, 216.0)),
        setter,
        &params.tremolo_rate,
        "Rate",
    );

    let tremolo = params.tremolo.value();
    if draw_toggle_button(
        ui,
        toggle_rect(48.0, 228.0, 84.0, TOGGLE_HEIGHT),
        "Tremolo",
        tremolo,
    ) {
        setter.set_parameter(&params.tremolo, !tremolo);
    }

    let dynamic = params.tremolo_dynamic.value();
    if draw_toggle_button(
        ui,
        toggle_rect(144.0, 228.0, 84.0, TOGGLE_HEIGHT),
        "Dynamic",
        dynamic,
    ) {
        setter.set_parameter(&params.tremolo_dynamic, !dynamic);
    }

    draw_knob_in_rect(
        ui,
        Rect::from_min_max(pos2(76.0, 264.0), pos2(200.0, 348.0)),
        setter,
        &params.input_gain,
        "Input gain",
    );

    // ----------------------------------------------------------------
    // Plasma core & drive
    // ----------------------------------------------------------------
    let sustain = params.sustain.value();
    if draw_toggle_button(
        ui,
        toggle_rect(244.0, 88.0, 84.0, TOGGLE_HEIGHT),
        "Sustain",
        sustain,
    ) {
        setter.set_parameter(&params.sustain, !sustain);
    }

    let oversaturate = params.oversaturate.value();
    if draw_toggle_button(
        ui,
        toggle_rect(340.0, 88.0, 84.0, TOGGLE_HEIGHT),
        "Oversaturate",
        oversaturate,
    ) {
        setter.set_parameter(&params.oversaturate, !oversaturate);
    }

    draw_knob_in_rect(
        ui,
        Rect::from_min_max(pos2(244.0, 128.0), pos2(328.0, 216.0)),
        setter,
        &params.voltage,
        "Voltage",
    );
    draw_knob_in_rect(
        ui,
        Rect::from_min_max(pos2(340.0, 128.0), pos2(424.0, 216.0)),
        setter,
        &params.gate_threshold,
        "Threshold",
    );

    draw_knob_in_rect(
        ui,
        Rect::from_min_max(pos2(244.0, 228.0), pos2(328.0, 348.0)),
        setter,
        &params.gap_distance,
        "Electrode gap",
    );
    draw_knob_in_rect(
        ui,
        Rect::from_min_max(pos2(340.0, 228.0), pos2(424.0, 348.0)),
        setter,
        &params.pressure,
        "Gas pressure",
    );

    // ----------------------------------------------------------------
    // Baxandall EQ & master
    // ----------------------------------------------------------------
    draw_knob_in_rect(
        ui,
        Rect::from_min_max(pos2(440.0, 88.0), pos2(496.0, 176.0)),
        setter,
        &params.eq_low,
        "Low 10 Hz",
    );
    draw_knob_in_rect(
        ui,
        Rect::from_min_max(pos2(504.0, 88.0), pos2(560.0, 176.0)),
        setter,
        &params.eq_mid,
        "Mid 600 Hz",
    );
    draw_knob_in_rect(
        ui,
        Rect::from_min_max(pos2(568.0, 88.0), pos2(624.0, 176.0)),
        setter,
        &params.eq_high,
        "High 20 kHz",
    );

    let clean_eq = params.clean_eq.value();
    if draw_toggle_button(
        ui,
        toggle_rect(440.0, 188.0, 88.0, TOGGLE_HEIGHT),
        "Clean EQ",
        clean_eq,
    ) {
        setter.set_parameter(&params.clean_eq, !clean_eq);
    }

    let clean_gate = params.clean_gate.value();
    if draw_toggle_button(
        ui,
        toggle_rect(540.0, 188.0, 88.0, TOGGLE_HEIGHT),
        "Clean gate",
        clean_gate,
    ) {
        setter.set_parameter(&params.clean_gate, !clean_gate);
    }

    draw_knob_in_rect(
        ui,
        Rect::from_min_max(pos2(440.0, 228.0), pos2(528.0, 348.0)),
        setter,
        &params.wet_dry,
        "Blend",
    );
    draw_knob_in_rect(
        ui,
        Rect::from_min_max(pos2(540.0, 228.0), pos2(628.0, 348.0)),
        setter,
        &params.output_gain,
        "Volume",
    );

    // ----------------------------------------------------------------
    // Xenon discharge chamber
    // ----------------------------------------------------------------
    draw_plasma_tube(
        ui,
        Rect::from_min_max(pos2(632.0, 88.0), pos2(912.0, 244.0)),
        state,
        voltage_kv,
        arc_current_ma,
        audio_peak,
        time_sec,
    );

    draw_scope_screen(
        ui,
        Rect::from_min_max(pos2(632.0, 256.0), pos2(912.0, 348.0)),
        &scope_buffer,
    );

    draw_footer(ui, &painter, params, setter);
}

fn draw_chassis(painter: &Painter, full_rect: Rect) {
    painter.rect_filled(full_rect, CornerRadius::same(8), theme::CHASSIS);
    painter.rect_stroke(
        full_rect,
        CornerRadius::same(8),
        Stroke::new(1.0f32, theme::HAIRLINE),
        StrokeKind::Inside,
    );

    for ear in [
        Rect::from_min_max(pos2(0.0, 8.0), pos2(16.0, full_rect.max.y - 8.0)),
        Rect::from_min_max(
            pos2(full_rect.max.x - 16.0, 8.0),
            pos2(full_rect.max.x, full_rect.max.y - 8.0),
        ),
    ] {
        painter.rect_filled(ear, CornerRadius::same(4), theme::CHASSIS_DEEP);
        painter.line_segment(
            [
                pos2(ear.center().x, ear.min.y),
                pos2(ear.center().x, ear.max.y),
            ],
            Stroke::new(1.0f32, theme::HAIRLINE),
        );

        for screw_y in [ear.min.y + 16.0, ear.max.y - 16.0] {
            let center = pos2(ear.center().x, screw_y);
            painter.circle_filled(center, 4.5, theme::PANEL);
            painter.circle_stroke(center, 4.5, Stroke::new(1.0f32, theme::HAIRLINE_STRONG));
            painter.line_segment(
                [
                    pos2(center.x - 2.5, center.y),
                    pos2(center.x + 2.5, center.y),
                ],
                Stroke::new(1.0f32, theme::CHASSIS_DEEP),
            );
        }
    }
}

fn draw_header(ui: &mut Ui, painter: &Painter, voltage_kv: f32, arc_current_ma: f32, state: u32) {
    let badge = Rect::from_min_size(pos2(48.0, 20.0), vec2(24.0, 24.0));
    painter.rect_stroke(
        badge,
        CornerRadius::same(4),
        Stroke::new(1.0f32, theme::HAIRLINE_STRONG),
        StrokeKind::Inside,
    );
    for (index, letter) in ["G", "C", "A"].iter().enumerate() {
        painter.text(
            pos2(badge.center().x, badge.min.y + 6.5 + index as f32 * 7.5),
            Align2::CENTER_CENTER,
            *letter,
            FontId::monospace(7.0),
            theme::TEXT_SECONDARY,
        );
    }

    painter.text(
        pos2(84.0, 21.0),
        Align2::LEFT_TOP,
        "High-voltage distortion module",
        FontId::proportional(10.0),
        theme::TEXT_SECONDARY,
    );
    painter.text(
        pos2(84.0, 36.0),
        Align2::LEFT_TOP,
        "Xenon discharge · 1U",
        FontId::proportional(9.0),
        theme::TEXT_MUTED,
    );

    draw_state_legend(ui, 600.0, 34.0, state);

    draw_tracked_text(
        ui,
        painter,
        pos2(772.0, 25.0),
        "PLASMA RACK",
        FontId::monospace(17.0),
        4.5,
        theme::TEXT,
    );
    painter.text(
        pos2(772.0, 44.0),
        Align2::CENTER_CENTER,
        format!("{voltage_kv:.2} kV  ·  {arc_current_ma:.1} mA"),
        FontId::monospace(9.5),
        theme::TEXT_SECONDARY,
    );
}

fn draw_section_label(painter: &Painter, x: f32, label: &str) {
    painter.text(
        pos2(x, SECTION_LABEL_Y),
        Align2::LEFT_TOP,
        label,
        FontId::proportional(10.5),
        theme::TEXT_SECONDARY,
    );
}

fn draw_footer(ui: &mut Ui, painter: &Painter, params: &PlasmaRackParams, setter: &ParamSetter) {
    painter.line_segment(
        [
            pos2(CONTENT_LEFT, FOOTER_RULE_Y),
            pos2(CONTENT_RIGHT, FOOTER_RULE_Y),
        ],
        Stroke::new(1.0f32, theme::HAIRLINE),
    );
    painter.text(
        pos2(CONTENT_LEFT, FOOTER_CONTROL_Y + 12.0),
        Align2::LEFT_CENTER,
        "Oversampling",
        FontId::proportional(10.0),
        theme::TEXT_SECONDARY,
    );

    let current = params.oversampling.value();
    let options = [
        (OversamplingMode::X1, "1×"),
        (OversamplingMode::X2, "2×"),
        (OversamplingMode::X4, "4×"),
        (OversamplingMode::X8, "8×"),
    ];

    let mut x = 136.0;
    for (mode, label) in options {
        let rect = Rect::from_min_size(pos2(x, FOOTER_CONTROL_Y), vec2(36.0, 24.0));
        if draw_segment_button(ui, rect, label, current == mode) {
            setter.set_parameter(&params.oversampling, mode);
        }
        x += 40.0;
    }

    let stereo = params.true_stereo.value();
    if draw_toggle_button(
        ui,
        toggle_rect(792.0, FOOTER_CONTROL_Y, 120.0, 24.0),
        "True stereo",
        stereo,
    ) {
        setter.set_parameter(&params.true_stereo, !stereo);
    }
}

fn toggle_rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(width, height))
}

fn draw_toggle_button(ui: &mut Ui, rect: Rect, label: &str, is_active: bool) -> bool {
    let response = ui.allocate_rect(rect, Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter_at(rect);

    let fill = if is_active {
        if hovered {
            Color32::from_rgb(46, 52, 60)
        } else {
            theme::SURFACE_RAISED
        }
    } else if hovered {
        theme::PANEL
    } else {
        Color32::from_rgb(20, 23, 27)
    };

    painter.rect_filled(rect, CornerRadius::same(6), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(
            1.0f32,
            if is_active {
                theme::HAIRLINE_STRONG
            } else {
                theme::HAIRLINE
            },
        ),
        StrokeKind::Inside,
    );

    let led = pos2(rect.min.x + 12.0, rect.center().y);
    if is_active {
        painter.circle_filled(led, 3.0, theme::ACCENT);
    } else {
        painter.circle_filled(led, 3.0, Color32::from_rgb(28, 32, 37));
        painter.circle_stroke(led, 3.0, Stroke::new(1.0f32, theme::HAIRLINE_STRONG));
    }

    painter.text(
        pos2(rect.min.x + 22.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(10.0),
        if is_active {
            theme::TEXT
        } else {
            theme::TEXT_SECONDARY
        },
    );

    let clicked = response.clicked();

    response.on_hover_cursor(CursorIcon::PointingHand);
    clicked
}

fn draw_segment_button(ui: &mut Ui, rect: Rect, label: &str, selected: bool) -> bool {
    let response = ui.allocate_rect(rect, Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter_at(rect);

    let fill = if selected {
        theme::TEXT
    } else if hovered {
        theme::SURFACE_RAISED
    } else {
        theme::SURFACE
    };

    painter.rect_filled(rect, CornerRadius::same(4), fill);
    if !selected {
        painter.rect_stroke(
            rect,
            CornerRadius::same(4),
            Stroke::new(1.0f32, theme::HAIRLINE),
            StrokeKind::Inside,
        );
    }

    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::monospace(10.0),
        if selected {
            theme::CHASSIS
        } else {
            theme::TEXT_SECONDARY
        },
    );

    let clicked = response.clicked();
    response.on_hover_cursor(CursorIcon::PointingHand);
    clicked
}

fn draw_tracked_text(
    ui: &Ui,
    painter: &Painter,
    center: Pos2,
    text: &str,
    font: FontId,
    tracking: f32,
    color: Color32,
) {
    let widths: Vec<f32> = text
        .chars()
        .map(|character| ui.fonts(|fonts| fonts.glyph_width(&font, character)))
        .collect();
    let total: f32 =
        widths.iter().sum::<f32>() + tracking * (widths.len().saturating_sub(1)) as f32;

    let mut x = center.x - total * 0.5;
    for (character, width) in text.chars().zip(widths) {
        painter.text(
            pos2(x, center.y),
            Align2::LEFT_CENTER,
            character.to_string(),
            font.clone(),
            color,
        );
        x += width + tracking;
    }
}
