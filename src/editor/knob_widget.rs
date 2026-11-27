//! Instrument-style rotary knob with a silkscreened legend and value readout.

use nih_plug::prelude::{FloatParam, Param, ParamSetter};
use nih_plug_egui::egui::{pos2, CursorIcon, FontId, Painter, Pos2, Rect, Sense, Stroke, Ui};

use super::theme;

const START_ANGLE_DEG: f32 = 135.0;
const ARC_SWEEP_DEG: f32 = 270.0;

/// Draws a rotary knob centred in the given slot, with its label and value below.
pub fn draw_knob_in_rect(
    ui: &mut Ui,
    rect: Rect,
    setter: &ParamSetter,
    param: &FloatParam,
    label: &str,
) {
    let response = ui.allocate_rect(rect, Sense::click_and_drag());
    let shift_held = ui.input(|i| i.modifiers.shift);
    let drag_speed = if shift_held { 0.001 } else { 0.004 };

    if response.dragged() {
        let delta = -response.drag_delta().y + response.drag_delta().x;
        let current = param.unmodulated_normalized_value();
        setter.set_parameter_normalized(param, (current + delta * drag_speed).clamp(0.0, 1.0));
    }

    if response.double_clicked() {
        setter.set_parameter_normalized(param, param.default_normalized_value());
    }

    let normalized = param.unmodulated_normalized_value();
    let value_text = param.normalized_value_to_string(normalized, true);
    let hovered = response.hovered();
    let painter = ui.painter_at(rect);

    let dial = (rect.width() - 12.0)
        .min(rect.height() - 30.0)
        .clamp(28.0, 50.0);
    let radius = dial * 0.5 - 1.0;

    // The value arc sits 3.5 px outside the dial, and the label block needs
    // 28 px below the dial centre. Reserve both so nothing is clipped by the slot.
    let arc_overhang = 3.5;
    let above = dial * 0.5 + arc_overhang;
    let below = radius + 28.0;
    let content_height = above + below;
    let offset = ((rect.height() - content_height) * 0.5).max(1.0);
    let center = pos2(rect.center().x, rect.min.y + offset + above);

    let start_angle = START_ANGLE_DEG.to_radians();
    let end_angle = (START_ANGLE_DEG + ARC_SWEEP_DEG).to_radians();
    let current_angle = start_angle + normalized * (end_angle - start_angle);

    let track_radius = radius + 3.5;
    draw_arc(
        &painter,
        center,
        track_radius,
        start_angle,
        end_angle,
        Stroke::new(1.5f32, theme::HAIRLINE_STRONG),
    );
    draw_arc(
        &painter,
        center,
        track_radius,
        start_angle,
        current_angle,
        Stroke::new(2.0f32, theme::TEXT),
    );

    painter.circle_filled(center, radius, theme::SURFACE);
    painter.circle_stroke(
        center,
        radius,
        Stroke::new(
            1.0f32,
            if hovered {
                theme::TEXT_MUTED
            } else {
                theme::HAIRLINE_STRONG
            },
        ),
    );
    painter.circle_stroke(
        center,
        radius - 3.0,
        Stroke::new(1.0f32, theme::CHASSIS_DEEP),
    );

    let pointer_inner = radius * 0.38;
    let pointer_outer = radius * 0.84;
    painter.line_segment(
        [
            pos2(
                center.x + pointer_inner * current_angle.cos(),
                center.y + pointer_inner * current_angle.sin(),
            ),
            pos2(
                center.x + pointer_outer * current_angle.cos(),
                center.y + pointer_outer * current_angle.sin(),
            ),
        ],
        Stroke::new(2.0f32, theme::TEXT),
    );

    let label_y = center.y + radius + 4.0;
    painter.text(
        pos2(rect.center().x, label_y),
        nih_plug_egui::egui::Align2::CENTER_TOP,
        label,
        FontId::proportional(10.0),
        theme::TEXT_SECONDARY,
    );
    painter.text(
        pos2(rect.center().x, label_y + 12.0),
        nih_plug_egui::egui::Align2::CENTER_TOP,
        value_text.clone(),
        FontId::monospace(10.0),
        theme::TEXT,
    );

    response.on_hover_cursor(CursorIcon::ResizeVertical);
}

fn draw_arc(painter: &Painter, center: Pos2, radius: f32, start: f32, end: f32, stroke: Stroke) {
    let steps = 32;
    let delta = (end - start) / steps as f32;
    if delta.abs() < 1e-4 {
        return;
    }

    let mut prev = pos2(
        center.x + radius * start.cos(),
        center.y + radius * start.sin(),
    );
    for i in 1..=steps {
        let angle = start + delta * i as f32;
        let next = pos2(
            center.x + radius * angle.cos(),
            center.y + radius * angle.sin(),
        );
        painter.line_segment([prev, next], stroke);
        prev = next;
    }
}
