//! Photorealistic Xenon Gas Discharge Tube widget with authentic high-voltage plasma rendering.

use nih_plug_egui::egui::{
    pos2, vec2, Color32, CornerRadius, Painter, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui,
};

/// Renders the central high-voltage xenon gas discharge tube.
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

    // 1. Outer tube housing recess (dark gunmetal frame)
    painter.rect_filled(
        rect,
        CornerRadius::same(6),
        Color32::from_rgb(11, 13, 16),
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0f32, Color32::from_rgb(34, 38, 48)),
        StrokeKind::Inside,
    );

    // 2. Metallic end-caps (Electrodes mounts)
    let cap_w = 26.0;
    let left_cap = Rect::from_min_size(
        rect.min,
        vec2(cap_w, rect.height()),
    );
    let right_cap = Rect::from_min_size(
        pos2(rect.max.x - cap_w, rect.min.y),
        vec2(cap_w, rect.height()),
    );

    for (cap_rect, is_cathode) in [(left_cap, true), (right_cap, false)] {
        painter.rect_filled(
            cap_rect,
            CornerRadius::same(4),
            Color32::from_rgb(38, 42, 50),
        );
        painter.rect_stroke(
            cap_rect,
            CornerRadius::same(4),
            Stroke::new(1.0f32, Color32::from_rgb(60, 65, 78)),
            StrokeKind::Inside,
        );

        let label = if is_cathode { "[-]" } else { "[+]" };
        painter.text(
            cap_rect.center(),
            nih_plug_egui::egui::Align2::CENTER_CENTER,
            label,
            nih_plug_egui::egui::FontId::monospace(9.0),
            Color32::from_rgb(130, 136, 150),
        );
    }

    // 3. Glass tube inner chamber
    let tube_rect = Rect::from_min_max(
        pos2(left_cap.max.x, rect.min.y + 4.0),
        pos2(right_cap.min.x, rect.max.y - 4.0),
    );

    // Deep vacuum xenon black/indigo chamber background
    painter.rect_filled(
        tube_rect,
        CornerRadius::same(3),
        Color32::from_rgb(7, 7, 14),
    );

    // Tungsten electrode tips
    let rod_len = 14.0;
    let center_y = tube_rect.center().y;
    let left_tip = pos2(tube_rect.min.x + rod_len, center_y);
    let right_tip = pos2(tube_rect.max.x - rod_len, center_y);

    painter.line_segment(
        [pos2(tube_rect.min.x, center_y), left_tip],
        Stroke::new(3.0f32, Color32::from_rgb(170, 175, 190)),
    );
    painter.line_segment(
        [pos2(tube_rect.max.x, center_y), right_tip],
        Stroke::new(3.0f32, Color32::from_rgb(170, 175, 190)),
    );

    // 4. Render physical plasma discharge (NO solid purple discs!)
    render_discharge_arc(
        &painter,
        left_tip,
        right_tip,
        tube_rect,
        state,
        voltage_kv,
        arc_current_ma,
        audio_peak,
        time_sec,
    );

    // 5. Glass reflections (top specular edge and bottom shadow)
    let glass_top = Rect::from_min_size(
        pos2(tube_rect.min.x + 2.0, tube_rect.min.y + 1.0),
        vec2(tube_rect.width() - 4.0, 2.0),
    );
    painter.rect_filled(
        glass_top,
        CornerRadius::same(1),
        Color32::from_rgba_premultiplied(220, 235, 255, 35),
    );

    let glass_bottom = Rect::from_min_size(
        pos2(tube_rect.min.x + 2.0, tube_rect.max.y - 3.0),
        vec2(tube_rect.width() - 4.0, 2.0),
    );
    painter.rect_filled(
        glass_bottom,
        CornerRadius::same(1),
        Color32::from_rgba_premultiplied(2, 3, 6, 70),
    );

    // Glass tube contour stroke
    painter.rect_stroke(
        tube_rect,
        CornerRadius::same(3),
        Stroke::new(1.0f32, Color32::from_rgba_premultiplied(100, 120, 160, 50)),
        StrokeKind::Inside,
    );

    response
}

/// Renders the electric plasma arc according to physics discharge state.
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

    match state {
        0 => {
            // IDLE: Soft cathode glow at left electrode + occasional micro-spark
            let glow_r = 5.0 + energy * 4.0;
            painter.circle_filled(
                start,
                glow_r,
                Color32::from_rgba_premultiplied(120, 70, 230, 30),
            );

            if ((time_sec * 31.0).sin() > 0.90) && energy > 0.15 {
                draw_spark(painter, start, end, 10, 3.0, Color32::from_rgba_premultiplied(130, 90, 240, 50), 1.0, time_sec);
            }
        }
        1 => {
            // TOWNSEND: Diffuse violet gas ionization channel
            let channel_h = 16.0 + energy * 12.0;
            let aura_rect = Rect::from_min_max(
                pos2(start.x, bounds.center().y - channel_h * 0.5),
                pos2(end.x, bounds.center().y + channel_h * 0.5),
            );
            painter.rect_filled(
                aura_rect,
                CornerRadius::same(8),
                Color32::from_rgba_premultiplied(120, 50, 220, 25),
            );

            // Subtle ionization spark
            draw_spark(painter, start, end, 14, 6.0, Color32::from_rgba_premultiplied(150, 90, 255, 120), 1.2, time_sec);
        }
        2 => {
            // STREAMER: Branching streamers leaping across gap
            let channel_h = 24.0;
            let aura_rect = Rect::from_min_max(
                pos2(start.x, bounds.center().y - channel_h * 0.5),
                pos2(end.x, bounds.center().y + channel_h * 0.5),
            );
            painter.rect_filled(
                aura_rect,
                CornerRadius::same(10),
                Color32::from_rgba_premultiplied(100, 60, 240, 35),
            );

            // Cyan and violet streamer filaments
            draw_spark(painter, start, end, 18, 10.0, Color32::from_rgba_premultiplied(140, 80, 255, 180), 2.2, time_sec);
            draw_spark(painter, start, end, 18, 8.0, Color32::from_rgba_premultiplied(80, 220, 255, 210), 1.2, time_sec * 1.5);
        }
        _ => {
            // ARC: Continuous high-voltage xenon electric arc!
            let jitter_amp = (6.0 + (1.0 - (current_ma / 20.0).clamp(0.0, 1.0)) * 8.0).clamp(4.0, 14.0);

            // Layer 1: Soft diffuse xenon emission channel along the tube
            let aura_h = (28.0 + energy * 14.0).min(bounds.height() - 8.0);
            let aura_rect = Rect::from_min_max(
                pos2(start.x - 4.0, bounds.center().y - aura_h * 0.5),
                pos2(end.x + 4.0, bounds.center().y + aura_h * 0.5),
            );
            painter.rect_filled(
                aura_rect,
                CornerRadius::same(12),
                Color32::from_rgba_premultiplied(110, 45, 230, 35),
            );

            // Layer 2: Wide electric violet sheath
            draw_spark(
                painter,
                start,
                end,
                22,
                jitter_amp * 1.3,
                Color32::from_rgba_premultiplied(150, 70, 255, 120),
                5.0,
                time_sec * 2.2,
            );

            // Layer 3: Intense electric cyan / neon blue arc sheath
            draw_spark(
                painter,
                start,
                end,
                22,
                jitter_amp,
                Color32::from_rgba_premultiplied(70, 225, 255, 220),
                2.5,
                time_sec * 3.1,
            );

            // Layer 4: Searing white-hot plasma core filament
            draw_spark(
                painter,
                start,
                end,
                22,
                jitter_amp * 0.7,
                Color32::from_rgba_premultiplied(255, 255, 255, 255),
                1.2,
                time_sec * 3.1,
            );

            // Layer 5: Occasional micro-branching spark
            if (time_sec * 16.0).sin() > 0.3 {
                let mid_x = start.x + (end.x - start.x) * 0.45;
                let sub_p = pos2(mid_x, start.y + 10.0 * (time_sec * 22.0).cos());
                draw_spark(painter, start, sub_p, 8, 4.0, Color32::from_rgba_premultiplied(120, 180, 255, 140), 1.0, time_sec * 4.0);
            }
        }
    }
}

/// Draws a procedural jagged electric spark line segment between two points.
fn draw_spark(
    painter: &Painter,
    p0: Pos2,
    p1: Pos2,
    segments: usize,
    max_displacement: f32,
    color: Color32,
    stroke_width: f32,
    seed: f32,
) {
    if segments < 2 {
        painter.line_segment([p0, p1], Stroke::new(stroke_width, color));
        return;
    }

    let mut points = Vec::with_capacity(segments + 1);
    points.push(p0);

    let dx = (p1.x - p0.x) / segments as f32;
    let dy = (p1.y - p0.y) / segments as f32;

    for i in 1..segments {
        let frac = i as f32 / segments as f32;
        let base_x = p0.x + dx * i as f32;
        let base_y = p0.y + dy * i as f32;

        let env = (1.0 - (frac * 2.0 - 1.0).abs()).max(0.0);

        let jitter = ((seed * 17.13 + i as f32 * 4.31).sin()
            + (seed * 31.71 - i as f32 * 2.17).cos() * 0.5)
            * max_displacement
            * env;

        points.push(pos2(base_x, base_y + jitter));
    }
    points.push(p1);

    for i in 0..points.len() - 1 {
        painter.line_segment([points[i], points[i + 1]], Stroke::new(stroke_width, color));
    }
}
