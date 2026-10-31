//! Custom industrial rotary knob widget with brushed metal cap and illuminated angle track.

use nih_plug::prelude::{FloatParam, Param, ParamSetter};
use nih_plug_egui::egui::{
    pos2, Color32, FontId, Pos2, Rect, Sense, Stroke, Ui,
};

/// Draws an industrial rotary knob perfectly contained within the given rectangular slot.
pub fn draw_knob_in_rect(
    ui: &mut Ui,
    rect: Rect,
    setter: &ParamSetter,
    param: &FloatParam,
    label: &str,
    accent_color: Color32,
) {
    let response = ui.allocate_rect(rect, Sense::click_and_drag());

    // Handle mouse drag interaction
    if response.dragged() {
        let delta = -response.drag_delta().y + response.drag_delta().x;
        let speed = if ui.input(|i| i.modifiers.shift) {
            0.001
        } else {
            0.004
        };
        let current_normalized = param.unmodulated_normalized_value();
        let new_normalized = (current_normalized + delta * speed).clamp(0.0, 1.0);
        setter.set_parameter_normalized(param, new_normalized);
    }

    // Double-click to reset to default
    if response.double_clicked() {
        setter.set_parameter_normalized(param, param.default_normalized_value());
    }

    let normalized = param.unmodulated_normalized_value();
    let painter = ui.painter_at(rect);

    // Compute dial dimensions: reserve ~34px at bottom for label + value
    let dial_size = (rect.width() - 14.0).min(rect.height() - 34.0).clamp(28.0, 50.0);
    let radius = dial_size * 0.5 - 2.0;
    let knob_center = pos2(rect.center().x, rect.min.y + dial_size * 0.5 + 4.0);

    // Rotary angle range: 240 degrees (from 135 deg to 405 deg)
    let start_angle = 135.0f32.to_radians();
    let end_angle = 405.0f32.to_radians();
    let current_angle = start_angle + normalized * (end_angle - start_angle);

    // 1. Outer track background arc
    let track_radius = radius + 2.5;
    draw_arc(
        &painter,
        knob_center,
        track_radius,
        start_angle,
        end_angle,
        Stroke::new(2.0f32, Color32::from_rgb(30, 33, 42)),
    );

    // 2. Illuminated value arc
    draw_arc(
        &painter,
        knob_center,
        track_radius,
        start_angle,
        current_angle,
        Stroke::new(2.2f32, accent_color),
    );

    // 3. Knob body (dark brushed metal)
    painter.circle_filled(knob_center, radius, Color32::from_rgb(24, 27, 34));
    painter.circle_stroke(
        knob_center,
        radius,
        Stroke::new(1.0f32, Color32::from_rgb(55, 60, 75)),
    );

    // Inner bevel ring
    painter.circle_stroke(
        knob_center,
        radius - 2.5,
        Stroke::new(1.0f32, Color32::from_rgb(18, 20, 25)),
    );

    // 4. Pointer line
    let pointer_r0 = radius * 0.35;
    let pointer_r1 = radius * 0.85;
    let cos_a = current_angle.cos();
    let sin_a = current_angle.sin();
    let p0 = pos2(knob_center.x + pointer_r0 * cos_a, knob_center.y + pointer_r0 * sin_a);
    let p1 = pos2(knob_center.x + pointer_r1 * cos_a, knob_center.y + pointer_r1 * sin_a);
    painter.line_segment([p0, p1], Stroke::new(2.0f32, Color32::WHITE));

    // 5. Label text below dial
    let label_y = knob_center.y + radius + 7.0;
    painter.text(
        pos2(rect.center().x, label_y),
        nih_plug_egui::egui::Align2::CENTER_TOP,
        label,
        FontId::proportional(8.5),
        Color32::from_rgb(160, 166, 182),
    );

    // 6. Formatted value text below label
    let value_str = param.normalized_value_to_string(normalized, true);
    let val_y = label_y + 12.0;
    painter.text(
        pos2(rect.center().x, val_y),
        nih_plug_egui::egui::Align2::CENTER_TOP,
        value_str,
        FontId::monospace(8.5),
        accent_color,
    );
}

/// Draws a compact horizontal master knob (dial on left, label/value on right) for footers/bars.
pub fn draw_compact_knob_in_rect(
    ui: &mut Ui,
    rect: Rect,
    setter: &ParamSetter,
    param: &FloatParam,
    label: &str,
    accent_color: Color32,
) {
    let response = ui.allocate_rect(rect, Sense::click_and_drag());

    if response.dragged() {
        let delta = -response.drag_delta().y + response.drag_delta().x;
        let speed = if ui.input(|i| i.modifiers.shift) {
            0.001
        } else {
            0.004
        };
        let current_normalized = param.unmodulated_normalized_value();
        let new_normalized = (current_normalized + delta * speed).clamp(0.0, 1.0);
        setter.set_parameter_normalized(param, new_normalized);
    }

    if response.double_clicked() {
        setter.set_parameter_normalized(param, param.default_normalized_value());
    }

    let normalized = param.unmodulated_normalized_value();
    let painter = ui.painter_at(rect);

    // Dial on the left side of the slot
    let knob_center = pos2(rect.min.x + 16.0, rect.center().y);
    let radius = 10.0;

    let start_angle = 135.0f32.to_radians();
    let end_angle = 405.0f32.to_radians();
    let current_angle = start_angle + normalized * (end_angle - start_angle);

    let track_radius = radius + 2.0;
    draw_arc(
        &painter,
        knob_center,
        track_radius,
        start_angle,
        end_angle,
        Stroke::new(1.8f32, Color32::from_rgb(30, 33, 42)),
    );
    draw_arc(
        &painter,
        knob_center,
        track_radius,
        start_angle,
        current_angle,
        Stroke::new(1.8f32, accent_color),
    );

    painter.circle_filled(knob_center, radius, Color32::from_rgb(24, 27, 34));
    painter.circle_stroke(
        knob_center,
        radius,
        Stroke::new(1.0f32, Color32::from_rgb(55, 60, 75)),
    );

    let cos_a = current_angle.cos();
    let sin_a = current_angle.sin();
    let p0 = pos2(knob_center.x + radius * 0.35 * cos_a, knob_center.y + radius * 0.35 * sin_a);
    let p1 = pos2(knob_center.x + radius * 0.85 * cos_a, knob_center.y + radius * 0.85 * sin_a);
    painter.line_segment([p0, p1], Stroke::new(1.8f32, Color32::WHITE));

    // Label and value on the right
    let text_x = rect.min.x + 34.0;
    painter.text(
        pos2(text_x, rect.center().y - 6.0),
        nih_plug_egui::egui::Align2::LEFT_CENTER,
        label,
        FontId::proportional(8.5),
        Color32::from_rgb(160, 166, 182),
    );

    let value_str = param.normalized_value_to_string(normalized, true);
    painter.text(
        pos2(text_x, rect.center().y + 6.0),
        nih_plug_egui::egui::Align2::LEFT_CENTER,
        value_str,
        FontId::monospace(8.5),
        accent_color,
    );
}

fn draw_arc(painter: &nih_plug_egui::egui::Painter, center: Pos2, radius: f32, start: f32, end: f32, stroke: Stroke) {
    let steps = 28;
    let delta = (end - start) / steps as f32;
    if delta.abs() < 1e-4 {
        return;
    }

    let mut prev = pos2(center.x + radius * start.cos(), center.y + radius * start.sin());
    for i in 1..=steps {
        let angle = start + delta * i as f32;
        let next = pos2(center.x + radius * angle.cos(), center.y + radius * angle.sin());
        painter.line_segment([prev, next], stroke);
        prev = next;
    }
}
