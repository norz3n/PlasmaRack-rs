pub mod knob_widget;
pub mod scope_widget;
pub mod theme;
pub mod tube_widget;
pub mod ui;

use nih_plug::prelude::Editor;
use nih_plug_egui::{create_egui_editor, egui, EguiState};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::params::PlasmaRackParams;
use crate::telemetry::SharedTelemetry;
use ui::render_plasma_rack_editor;

pub const GUI_WIDTH: u32 = 960;
pub const GUI_HEIGHT: u32 = 400;

/// Creates the complete egui editor interface for Plasma Rack.
pub fn create_editor(
    params: Arc<PlasmaRackParams>,
    telemetry: SharedTelemetry,
    egui_state: Arc<EguiState>,
) -> Option<Box<dyn Editor>> {
    let start_time = Instant::now();

    create_egui_editor(
        egui_state,
        false,
        |_, _| {},
        move |egui_ctx, setter, visuals_applied| {
            if !*visuals_applied {
                theme::apply_visuals(egui_ctx);
                *visuals_applied = true;
            }

            // Throttle repaint to ~60 FPS (16ms) to avoid hogging CPU/GPU inside DAW
            egui_ctx.request_repaint_after(Duration::from_millis(16));

            let elapsed = start_time.elapsed().as_secs_f32();

            egui::CentralPanel::default()
                .frame(egui::Frame::NONE.fill(theme::CHASSIS))
                .show(egui_ctx, |ui| {
                    render_plasma_rack_editor(ui, &params, setter, &telemetry, elapsed);
                });
        },
    )
}
