#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod engine;
mod icons;
mod keys;
mod layouts;
mod linux_keys;
mod logo;
mod theme;
mod tray;
mod ui;

use std::sync::Arc;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let viewport = egui::ViewportBuilder::default()
        .with_title("rsnap")
        .with_inner_size([1240.0, 820.0])
        .with_min_inner_size([920.0, 620.0])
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
