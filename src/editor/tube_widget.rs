//! Xenon discharge tube window: the only saturated surface on the faceplate.

use nih_plug_egui::egui::{
    pos2, vec2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Response, Sense, Shape, Stroke,
    StrokeKind, Ui,
};

use super::theme;

/// Renders the high-voltage xenon tube inside its recessed window.
pub fn draw_plasma_tube(
    ui: &mut Ui,
    rect: Rect,
    state: u32,
    voltage_kv: f32,
    arc_current_ma: f32,
    audio_peak: f32,
    time_sec: f32,
) -> Response {
    let response = ui.allocate_rect(rect, Sense::hover());
    let painter = ui.painter_at(rect);

    painter.rect_filled(rect, CornerRadius::same(6), theme::CHASSIS_DEEP);
    painter.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0f32, theme::HAIRLINE),
        StrokeKind::Inside,
    );

    let window = rect.shrink(7.0);
    painter.rect_filled(window, CornerRadius::same(4), Color32::from_rgb(4, 5, 8));
    painter.rect_stroke(
        window,
        CornerRadius::same(4),
        Stroke::new(1.0f32, Color32::from_rgb(24, 28, 34)),
        StrokeKind::Inside,
    );

    let cap_width = 18.0;
    let left_cap = Rect::from_min_size(window.min, vec2(cap_width, window.height()));
    let right_cap = Rect::from_min_size(
        pos2(window.max.x - cap_width, window.min.y),
        vec2(cap_width, window.height()),
    );

    for cap in [left_cap, right_cap] {
        painter.rect_filled(cap, CornerRadius::same(2), Color32::from_rgb(25, 29, 34));
        painter.rect_stroke(
            cap,
            CornerRadius::same(2),
            Stroke::new(1.0f32, theme::HAIRLINE),
            StrokeKind::Inside,
        );
        painter.line_segment(
            [
                pos2(cap.center().x, cap.min.y + 10.0),
                pos2(cap.center().x, cap.max.y - 10.0),
            ],
            Stroke::new(1.0f32, Color32::from_rgb(14, 16, 19)),
        );
        painter.line_segment(
            [
                pos2(cap.center().x + 2.0, cap.min.y + 8.0),
                pos2(cap.center().x + 2.0, cap.max.y - 8.0),
            ],
            Stroke::new(1.0f32, Color32::from_rgba_unmultiplied(210, 222, 240, 18)),
        );
    }

    let glass = Rect::from_min_max(
        pos2(left_cap.max.x, window.min.y),
        pos2(right_cap.min.x, window.max.y),
    );
    painter.rect_filled(glass, CornerRadius::same(2), Color32::from_rgb(5, 6, 12));

    let center_y = glass.center().y;
    let rod_length = 26.0;
    let left_tip = pos2(glass.min.x + rod_length, center_y);
    let right_tip = pos2(glass.max.x - rod_length, center_y);

    for (outer, inner) in [
        (pos2(glass.min.x, center_y), left_tip),
        (pos2(glass.max.x, center_y), right_tip),
    ] {
        painter.line_segment(
            [outer, inner],
            Stroke::new(6.0f32, Color32::from_rgba_unmultiplied(150, 160, 178, 32)),
        );
        painter.line_segment(
            [outer, inner],
            Stroke::new(2.2f32, Color32::from_rgb(154, 162, 176)),
        );
    }

    render_discharge_arc(
        &painter,
        left_tip,
        right_tip,
        glass,
        state,
        voltage_kv,
        arc_current_ma,
        audio_peak,
        time_sec,
    );

    painter.line_segment(
        [
            pos2(glass.min.x + 2.0, glass.min.y + 1.0),
            pos2(glass.max.x - 2.0, glass.min.y + 1.0),
        ],
        Stroke::new(1.0f32, Color32::from_rgba_unmultiplied(214, 230, 250, 26)),
    );
    painter.line_segment(
        [
            pos2(glass.min.x + 2.0, glass.max.y - 1.0),
            pos2(glass.max.x - 2.0, glass.max.y - 1.0),
        ],
        Stroke::new(1.0f32, Color32::from_rgb(2, 3, 5)),
    );

    painter.text(
        pos2(glass.min.x + 8.0, glass.max.y - 5.0),
        nih_plug_egui::egui::Align2::LEFT_BOTTOM,
        "Xenon",
        FontId::monospace(7.5),
        Color32::from_rgb(93, 102, 117),
    );
    painter.text(
        pos2(glass.max.x - 8.0, glass.max.y - 5.0),
        nih_plug_egui::egui::Align2::RIGHT_BOTTOM,
        "5.5 kV max",
        FontId::monospace(7.5),
        Color32::from_rgb(93, 102, 117),
    );

    response
}

fn render_discharge_arc(
    painter: &Painter,
    start: Pos2,
    end: Pos2,
    bounds: Rect,
    state: u32,
    voltage_kv: f32,
    current_ma: f32,
    peak: f32,
    time_sec: f32,
) {
    let energy = (voltage_kv / 5.5).clamp(0.0, 1.0) * 0.5 + (peak * 2.0).clamp(0.0, 1.0) * 0.5;
    let center = pos2((start.x + end.x) * 0.5, bounds.center().y);

    for tip in [start, end] {
        let halo = 4.0 + energy * 4.0;
        for (scale, alpha) in [(2.4f32, 10u8), (1.5, 20), (0.8, 46)] {
            painter.circle_filled(
                tip,
                halo * scale,
                Color32::from_rgba_unmultiplied(160, 130, 255, alpha),
            );
        }
    }

    match state {
        0 => {
            if ((time_sec * 31.0).sin() > 0.90) && energy > 0.15 {
                draw_spark(
                    painter,
                    &spark_points(start, end, 12, 3.0, time_sec),
                    Stroke::new(1.0f32, Color32::from_rgba_unmultiplied(170, 130, 255, 90)),
                );
            }
        }
        1 => {
            let channel_h = (30.0 + energy * 20.0).min(bounds.height() - 12.0);
            draw_haze(
                painter,
                center,
                (end.x - start.x) * 0.5,
                channel_h * 0.5,
                Color32::from_rgba_unmultiplied(138, 92, 255, 22),
            );
            draw_spark(
                painter,
                &spark_points(start, end, 16, 6.0, time_sec),
                Stroke::new(1.6f32, Color32::from_rgba_unmultiplied(176, 132, 255, 150)),
            );
        }
        2 => {
            draw_haze(
                painter,
                center,
                (end.x - start.x) * 0.5,
                36.0,
                Color32::from_rgba_unmultiplied(120, 84, 240, 26),
            );
            draw_haze(
                painter,
                center,
                (end.x - start.x) * 0.45,
                12.0,
                Color32::from_rgba_unmultiplied(126, 222, 255, 20),
            );
            draw_spark(
                painter,
                &spark_points(start, end, 18, 10.0, time_sec),
                Stroke::new(1.8f32, Color32::from_rgba_unmultiplied(150, 100, 255, 170)),
            );
            draw_spark(
                painter,
                &spark_points(start, end, 18, 8.0, time_sec * 1.5),
                Stroke::new(1.1f32, Color32::from_rgba_unmultiplied(126, 222, 255, 200)),
            );
        }
        _ => {
            let current = (current_ma / 20.0).clamp(0.0, 1.0);
            let jitter = (9.0 + (1.0 - current) * 9.0).clamp(7.0, 18.0);
            let channel_h = (52.0 + energy * 26.0).min(bounds.height() - 12.0);

            draw_haze(
                painter,
                center,
                (end.x - start.x) * 0.5,
                channel_h * 0.5,
                Color32::from_rgba_unmultiplied(116, 62, 236, 22),
            );
            draw_haze(
                painter,
                center,
                (end.x - start.x) * 0.46,
                14.0 + energy * 6.0,
                Color32::from_rgba_unmultiplied(126, 222, 255, 24),
            );

            let path = spark_points(start, end, 22, jitter, time_sec * 2.2);
            draw_spark(
                painter,
                &path,
                Stroke::new(7.0f32, Color32::from_rgba_unmultiplied(140, 84, 255, 80)),
            );
            draw_spark(
                painter,
                &path,
                Stroke::new(3.2f32, Color32::from_rgba_unmultiplied(126, 222, 255, 215)),
            );
            draw_spark(
                painter,
                &path,
                Stroke::new(1.3f32, Color32::from_rgba_unmultiplied(246, 250, 255, 255)),
            );

            if (time_sec * 16.0).sin() > 0.3 {
                let mid_x = start.x + (end.x - start.x) * 0.45;
                let branch_end = pos2(mid_x, start.y + 14.0 * (time_sec * 22.0).cos());
                draw_spark(
                    painter,
                    &spark_points(start, branch_end, 8, 5.0, time_sec * 4.0),
                    Stroke::new(1.2f32, Color32::from_rgba_unmultiplied(140, 190, 255, 150)),
                );
            }
        }
    }
}

/// Stacked ellipses approximate the diffuse gas glow without a flat banner.
fn draw_haze(painter: &Painter, center: Pos2, half_width: f32, half_height: f32, color: Color32) {
    for (width_scale, height_scale, alpha_scale) in [
        (1.0f32, 1.0f32, 1.0f32),
        (0.8, 0.76, 1.5),
        (0.56, 0.5, 2.0),
        (0.3, 0.26, 2.6),
    ] {
        painter.add(Shape::ellipse_filled(
            center,
            vec2(half_width * width_scale, half_height * height_scale),
            Color32::from_rgba_unmultiplied(
                color.r(),
                color.g(),
                color.b(),
                ((color.a() as f32) * alpha_scale).min(255.0) as u8,
            ),
        ));
    }
}

fn draw_spark(painter: &Painter, points: &[Pos2], stroke: Stroke) {
    painter.add(Shape::line(points.to_vec(), stroke));
}

/// Builds a coherent jagged filament so every glow layer follows the same path.
fn spark_points(
    p0: Pos2,
    p1: Pos2,
    segments: usize,
    max_displacement: f32,
    seed: f32,
) -> Vec<Pos2> {
    if segments < 2 {
        return vec![p0, p1];
    }

    let mut points = Vec::with_capacity(segments + 1);
    points.push(p0);

    let dx = (p1.x - p0.x) / segments as f32;
    let dy = (p1.y - p0.y) / segments as f32;

    for i in 1..segments {
        let frac = i as f32 / segments as f32;
        let envelope = (1.0 - (frac * 2.0 - 1.0).abs()).max(0.0);
        let jitter = ((seed * 17.13 + i as f32 * 4.31).sin()
            + (seed * 31.71 - i as f32 * 2.17).cos() * 0.5)
            * max_displacement
            * envelope;

        points.push(pos2(p0.x + dx * i as f32, p0.y + dy * i as f32 + jitter));
    }
    points.push(p1);
    points
}
