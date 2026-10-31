//! Real-time Oscilloscope and High-Voltage Arc Telemetry display widget.

use nih_plug_egui::egui::{
    pos2, vec2, Color32, CornerRadius, Rect, Response, Sense, Stroke, StrokeKind, Ui,
};

use crate::telemetry::SCOPE_SAMPLES;

/// Draws a retro-futuristic CRT / laboratory oscilloscope with grid and phosphor trace.
pub fn draw_scope_screen(
    ui: &mut Ui,
    rect: Rect,
    samples: &[f32; SCOPE_SAMPLES],
    voltage_kv: f32,
    arc_current_ma: f32,
) -> Response {
    let response = ui.allocate_rect(rect, Sense::hover());
    let painter = ui.painter_at(rect);

    // Screen border & bezel
    painter.rect_filled(rect, CornerRadius::same(6), Color32::from_rgb(11, 13, 16));
    painter.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0f32, Color32::from_rgb(34, 38, 48)),
        StrokeKind::Inside,
    );

    let inner = rect.shrink(3.0);

    // Subtle CRT green/cyan grid lines
    let grid_color = Color32::from_rgba_premultiplied(30, 80, 70, 35);
    let center_y = inner.center().y;

    // Horizontal reticles
    for dy in [-0.35, 0.0, 0.35] {
        let y = center_y + inner.height() * dy;
        painter.line_segment(
            [pos2(inner.min.x, y), pos2(inner.max.x, y)],
            Stroke::new(1.0f32, grid_color),
        );
    }
    // Vertical reticles
    for dx in [0.25, 0.5, 0.75] {
        let x = inner.min.x + inner.width() * dx;
        painter.line_segment(
            [pos2(x, inner.min.y), pos2(x, inner.max.y)],
            Stroke::new(1.0f32, grid_color),
        );
    }

    // Trace path
    let num_points = samples.len();
    if num_points > 1 {
        let dx = inner.width() / (num_points - 1) as f32;
        let amp_scale = inner.height() * 0.40;

        let mut points = Vec::with_capacity(num_points);
        for i in 0..num_points {
            let x = inner.min.x + dx * i as f32;
            let val = samples[i].clamp(-1.2, 1.2);
            let y = center_y - val * amp_scale;
            points.push(pos2(x, y));
        }

        // Phosphor glow line
        for i in 0..points.len() - 1 {
            painter.line_segment(
                [points[i], points[i + 1]],
                Stroke::new(2.5f32, Color32::from_rgba_premultiplied(40, 240, 180, 45)),
            );
        }
        // Crisp core trace
        for i in 0..points.len() - 1 {
            painter.line_segment(
                [points[i], points[i + 1]],
                Stroke::new(1.2f32, Color32::from_rgb(70, 255, 205)),
            );
        }
    }

    // Telemetry text overlay in corners
    let kv_text = format!("{:.2} kV", voltage_kv);
    let ma_text = format!("{:.1} mA", arc_current_ma);

    painter.text(
        pos2(inner.min.x + 6.0, inner.min.y + 4.0),
        nih_plug_egui::egui::Align2::LEFT_TOP,
        kv_text,
        nih_plug_egui::egui::FontId::monospace(9.5),
        Color32::from_rgb(255, 180, 40),
    );
    painter.text(
        pos2(inner.max.x - 6.0, inner.min.y + 4.0),
        nih_plug_egui::egui::Align2::RIGHT_TOP,
        ma_text,
        nih_plug_egui::egui::FontId::monospace(9.5),
        Color32::from_rgb(60, 220, 255),
    );

    response
}

/// Renders the 4 status LED annunciators at an exact position.
pub fn draw_state_annunciators_at(ui: &mut Ui, start_pos: nih_plug_egui::egui::Pos2, state: u32) {
    let states = [
        ("IDLE", 0, Color32::from_rgb(180, 120, 30)),
        ("TOWNSEND", 1, Color32::from_rgb(170, 70, 255)),
        ("STREAMER", 2, Color32::from_rgb(40, 200, 255)),
        ("ARC DISCHARGE", 3, Color32::from_rgb(255, 255, 255)),
    ];

    let pill_w = 72.0;
    let pill_h = 20.0;
    let spacing = 6.0;

    for (i, (name, idx, active_color)) in states.into_iter().enumerate() {
        let x = start_pos.x + i as f32 * (pill_w + spacing);
        let rect = Rect::from_min_size(pos2(x, start_pos.y), vec2(pill_w, pill_h));
        let _ = ui.allocate_rect(rect, Sense::hover());
        let painter = ui.painter_at(rect);

        let is_active = state == idx;
        let (bg_color, text_color, border_stroke) = if is_active {
            (
                active_color,
                Color32::from_rgb(10, 10, 15),
                Stroke::new(1.0f32, Color32::WHITE),
            )
        } else {
            (
                Color32::from_rgb(18, 20, 25),
                Color32::from_rgb(95, 100, 115),
                Stroke::new(1.0f32, Color32::from_rgb(32, 36, 44)),
            )
        };

        painter.rect_filled(rect, CornerRadius::same(3), bg_color);
        painter.rect_stroke(rect, CornerRadius::same(3), border_stroke, StrokeKind::Inside);

        painter.text(
            rect.center(),
            nih_plug_egui::egui::Align2::CENTER_CENTER,
            name,
            nih_plug_egui::egui::FontId::proportional(8.0),
            text_color,
        );
    }
}

/// Renders the 4 status LED annunciators: IDLE, TOWNSEND, STREAMER, ARC ACTIVE.
pub fn draw_state_annunciators(ui: &mut Ui, state: u32) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 0.0);

        let states = [
            ("IDLE", 0, Color32::from_rgb(180, 120, 30)),
            ("TOWNSEND", 1, Color32::from_rgb(170, 70, 255)),
            ("STREAMER", 2, Color32::from_rgb(40, 200, 255)),
            ("ARC DISCHARGE", 3, Color32::from_rgb(255, 255, 255)),
        ];

        for (name, idx, active_color) in states {
            let is_active = state == idx;
            let (bg_color, text_color, border_stroke) = if is_active {
                (
                    active_color,
                    Color32::from_rgb(10, 10, 15),
                    Stroke::new(1.0f32, Color32::WHITE),
                )
            } else {
                (
                    Color32::from_rgb(18, 20, 25),
                    Color32::from_rgb(95, 100, 115),
                    Stroke::new(1.0f32, Color32::from_rgb(32, 36, 44)),
                )
            };

            let (rect, _) = ui.allocate_exact_size(vec2(72.0, 18.0), Sense::hover());
            let painter = ui.painter_at(rect);

            painter.rect_filled(rect, CornerRadius::same(3), bg_color);
            painter.rect_stroke(rect, CornerRadius::same(3), border_stroke, StrokeKind::Inside);

            painter.text(
                rect.center(),
                nih_plug_egui::egui::Align2::CENTER_CENTER,
                name,
                nih_plug_egui::egui::FontId::proportional(8.0),
                text_color,
            );
        }
    });
}
