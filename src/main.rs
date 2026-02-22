#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::{HardwareAcceleration, NativeOptions, egui::ViewportBuilder, run_native};

mod gui;
mod midi;
mod storage;
mod util;

use eframe::egui;
use gui::app::SfMinimizerApp;

fn main() {
    let options = NativeOptions {
        viewport: ViewportBuilder::default().with_inner_size([800.0, 600.0]),
        hardware_acceleration: HardwareAcceleration::Preferred,
        ..Default::default()
    };

    let _ = run_native(
        "Sound Font Minimizer",
        options,
        Box::new(|cc| {
            let mut fonts = egui::FontDefinitions::default();
            egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
            cc.egui_ctx.set_fonts(fonts);

            Ok(Box::new(SfMinimizerApp::new(cc)))
        }),
    );
}
