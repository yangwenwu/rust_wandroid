#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod app;
mod browser;
mod models;
mod paint;

use app::WanApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1240.0, 810.0])
            .with_min_inner_size([810.0, 540.0])
            .with_icon(paint::window_icon())
            .with_title("WanAndroid   ·   Rust"),
        ..Default::default()
    };

    eframe::run_native(
        "rust_wandroid",
        options,
        Box::new(|cc| Ok(Box::new(WanApp::new(cc)))),
    )
}
