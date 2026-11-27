//! Faceplate palette shared by the rack chassis and its widgets.
//!
//! The chrome is a single cool graphite ramp with silkscreen ink, so the xenon
//! discharge inside the tube window is the only source of saturated color.

use nih_plug_egui::egui::{Color32, Context, CornerRadius, Stroke, Visuals};

/// Deepest recess, used behind the rack ears and for engraved grooves.
pub const CHASSIS_DEEP: Color32 = Color32::from_rgb(10, 12, 14);
/// Anodized faceplate body.
pub const CHASSIS: Color32 = Color32::from_rgb(13, 15, 17);
/// Recessed control surface.
pub const PANEL: Color32 = Color32::from_rgb(18, 21, 24);
/// Resting button and knob body.
pub const SURFACE: Color32 = Color32::from_rgb(24, 27, 32);
/// Hovered or engaged surface.
pub const SURFACE_RAISED: Color32 = Color32::from_rgb(38, 43, 50);
/// Hairline separator, around 10% of the primary ink.
pub const HAIRLINE: Color32 = Color32::from_rgb(38, 42, 48);
/// Hairline for controls that need a little more definition.
pub const HAIRLINE_STRONG: Color32 = Color32::from_rgb(58, 64, 72);
/// Silkscreen primary ink.
pub const TEXT: Color32 = Color32::from_rgb(232, 236, 241);
/// Silkscreen secondary ink for labels.
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(166, 173, 184);
/// Muted ink for metadata and legends.
pub const TEXT_MUTED: Color32 = Color32::from_rgb(116, 124, 136);
/// Ion cyan taken from the xenon discharge, used for live indicators only.
pub const ACCENT: Color32 = Color32::from_rgb(126, 222, 255);
/// Restrained accent for hairlines and selection outlines.
pub const ACCENT_DEEP: Color32 = Color32::from_rgb(62, 139, 168);

/// Applies the faceplate palette to egui's own widgets, such as tooltips.
pub fn apply_visuals(context: &Context) {
    let mut visuals = Visuals::dark();
    visuals.panel_fill = CHASSIS;
    visuals.window_fill = PANEL;
    visuals.window_stroke = Stroke::new(1.0f32, HAIRLINE);
    visuals.window_corner_radius = CornerRadius::same(6);
    visuals.extreme_bg_color = CHASSIS_DEEP;
    visuals.faint_bg_color = SURFACE;
    visuals.override_text_color = Some(TEXT);
    visuals.selection.bg_fill = ACCENT_DEEP;
    visuals.selection.stroke = Stroke::new(1.0f32, TEXT);

    visuals.widgets.noninteractive.fg_stroke.color = TEXT_SECONDARY;
    visuals.widgets.inactive.bg_fill = SURFACE;
    visuals.widgets.inactive.weak_bg_fill = SURFACE;
    visuals.widgets.hovered.bg_fill = SURFACE_RAISED;
    visuals.widgets.hovered.weak_bg_fill = SURFACE_RAISED;
    visuals.widgets.active.bg_fill = SURFACE_RAISED;
    visuals.widgets.active.weak_bg_fill = SURFACE_RAISED;

    context.set_visuals(visuals);
}
