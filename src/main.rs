#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod engine;
mod icons;
mod keys;
mod layouts;
mod logo;
mod theme;
mod tray;
mod ui;

use std::sync::Arc;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let viewport = egui::ViewportBuilder::default()
        .with_title("rsnap — Rust SOCD & Interactive Keyboard Studio")
        .with_inner_size([1260.0, 830.0])
        .with_min_inner_size([960.0, 640.0])
        .with_icon(Arc::new(logo::build_window_icon()));

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "rsnap",
        options,
        Box::new(|cc| Ok(Box::new(ui::RsnapApp::new(cc)))),
    )
}
