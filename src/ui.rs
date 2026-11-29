pub mod canvas;
pub mod ribbon;
pub mod window;

use crate::assets::{AppCursors, AppTextures};
use crate::ship::ShipDocument;
use crate::ui::canvas::CanvasState;
use eframe::egui;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppAction {
	NewShip,
	OpenFile,
	SaveProject,
	SaveFleet,
	BodyHull,
	BodyFrame,
	BodyBay,
}

#[derive(Clone, Copy)]
pub struct UiView<'a> {
	pub theme_color: egui::Color32,
	pub status_text: Option<&'a str>,
	pub ships: &'a [ShipDocument],
	pub textures: &'a AppTextures,
}

pub fn draw(view: UiView<'_>, canvas: &mut CanvasState, ui: &mut egui::Ui) -> Option<AppAction> {
	let window_rect = ui.max_rect();
	ui.spacing_mut().item_spacing = egui::Vec2::ZERO;

	let separator_color = ui.style().visuals.panel_fill;
	let action = ui
		.scope(|ui| {
			ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
			ui.visuals_mut().widgets.noninteractive.bg_stroke =
				egui::Stroke::new(1.0, separator_color);

			window::draw_title_bar(
				ui,
				window_rect,
				view.theme_color,
				view.textures,
				view.status_text,
			);
			ribbon::draw_ribbon(ui, view.theme_color)
		})
		.inner;

	canvas::draw_canvas(canvas, view.ships, ui);
	window::handle_window_resize(ui, window_rect);
	apply_cursor_style(ui.ctx(), &view.textures.cursors);

	action
}

fn apply_cursor_style(ctx: &egui::Context, cursors: &AppCursors) {
	let icon = ctx.output(|o| o.cursor_icon);
	let custom = match icon {
		egui::CursorIcon::Default => Some(cursors.default.clone()),
		egui::CursorIcon::PointingHand => Some(cursors.pointer.clone()),
		_ => None,
	};
	ctx.set_cursor_image(custom);
}
