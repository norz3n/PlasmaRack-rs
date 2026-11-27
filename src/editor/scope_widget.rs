//! Oscilloscope readout and discharge-state legend for the faceplate.

use nih_plug_egui::egui::{
    pos2, Color32, CornerRadius, FontId, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui,
};

use super::theme;
use crate::telemetry::SCOPE_SAMPLES;

/// Draws the output oscilloscope: a quiet phosphor trace over a muted grid.
pub fn draw_scope_screen(ui: &mut Ui, rect: Rect, samples: &[f32; SCOPE_SAMPLES]) -> Response {
    let response = ui.allocate_rect(rect, Sense::hover());
    let painter = ui.painter_at(rect);

    painter.rect_filled(rect, CornerRadius::same(4), theme::CHASSIS_DEEP);
    painter.rect_stroke(
        rect,
        CornerRadius::same(4),
        Stroke::new(1.0f32, theme::HAIRLINE),
        StrokeKind::Inside,
    );

    let screen = rect.shrink(4.0);
    painter.rect_filled(screen, CornerRadius::same(2), Color32::from_rgb(6, 9, 10));

    for fraction in [0.25, 0.5, 0.75] {
        let y = screen.min.y + screen.height() * fraction;
        let alpha = if fraction == 0.5 { 22 } else { 12 };
        painter.line_segment(
            [pos2(screen.min.x, y), pos2(screen.max.x, y)],
            Stroke::new(
                1.0f32,
                Color32::from_rgba_unmultiplied(198, 222, 228, alpha),
            ),
        );
    }
    for fraction in [0.2, 0.4, 0.6, 0.8] {
        let x = screen.min.x + screen.width() * fraction;
        painter.line_segment(
            [pos2(x, screen.min.y), pos2(x, screen.max.y)],
            Stroke::new(1.0f32, Color32::from_rgba_unmultiplied(198, 222, 228, 12)),
        );
    }

    let num_points = samples.len();
    if num_points > 1 {
        let dx = screen.width() / (num_points - 1) as f32;
        let amp_scale = screen.height() * 0.42;
        let center_y = screen.center().y;

        let mut points = Vec::with_capacity(num_points);
        for (i, sample) in samples.iter().enumerate() {
            points.push(pos2(
                screen.min.x + dx * i as f32,
                center_y - sample.clamp(-1.2, 1.2) * amp_scale,
            ));
        }

        painter.add(Shape::line(
            points.clone(),
            Stroke::new(3.5f32, Color32::from_rgba_unmultiplied(126, 222, 255, 20)),
        ));
        painter.add(Shape::line(points, Stroke::new(1.4f32, theme::ACCENT)));
    }

    painter.text(
        pos2(screen.min.x + 6.0, screen.min.y + 5.0),
        nih_plug_egui::egui::Align2::LEFT_TOP,
        "Output",
        FontId::proportional(9.0),
        theme::TEXT_MUTED,
    );

    response
}

/// Draws the four discharge states right-aligned as a quiet live legend.
///
/// `right_x` is the right edge the legend ends on, `center_y` its vertical centre.
pub fn draw_state_legend(ui: &mut Ui, right_x: f32, center_y: f32, state: u32) {
    let states = [("Idle", 0u32), ("Townsend", 1), ("Streamer", 2), ("Arc", 3)];

    let font = FontId::proportional(10.0);
    let dot_radius = 2.0;
    let dot_gap = 7.0;
    let item_gap = 18.0;

    let widths: Vec<f32> = states
        .iter()
        .map(|(name, _)| {
            ui.fonts(|fonts| {
                fonts
                    .layout_no_wrap((*name).to_owned(), font.clone(), theme::TEXT_MUTED)
                    .size()
                    .x
            })
        })
        .collect();

    let total: f32 = widths
        .iter()
        .map(|width| dot_radius * 2.0 + dot_gap + width)
        .sum::<f32>()
        + item_gap * (states.len() - 1) as f32;

    let painter = ui.painter();
    let mut x = right_x - total;

    for ((name, index), width) in states.iter().zip(widths.iter()) {
        let active = state == *index;
        let dot_center = pos2(x + dot_radius, center_y);
        painter.circle_filled(
            dot_center,
            dot_radius,
            if active {
                theme::ACCENT
            } else {
                theme::HAIRLINE_STRONG
            },
        );
        painter.text(
            pos2(x + dot_radius * 2.0 + dot_gap, center_y),
            nih_plug_egui::egui::Align2::LEFT_CENTER,
            *name,
            font.clone(),
            if active {
                theme::TEXT
            } else {
                theme::TEXT_MUTED
            },
        );
        x += dot_radius * 2.0 + dot_gap + width + item_gap;
    }
}
