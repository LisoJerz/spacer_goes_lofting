#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod assets;
mod ship;
mod storage;
mod theme;
mod ui;

use crate::app::SpacerGoesLoftingApp;
use eframe::egui;
use std::sync::Arc;

fn main() -> eframe::Result<()> {
	let options = eframe::NativeOptions {
		viewport: egui::ViewportBuilder::default()
			.with_inner_size([1280.0, 720.0])
			.with_min_inner_size([480.0, 320.0])
			.with_title(theme::APP_TITLE)
			.with_decorations(false)
			.with_icon(Arc::new(assets::window_icon())),
		..Default::default()
	};

	eframe::run_native(
		theme::APP_TITLE,
		options,
		Box::new(|cc| {
			theme::setup_fonts(&cc.egui_ctx);
			Ok(Box::new(SpacerGoesLoftingApp::new()))
		}),
	)
}
