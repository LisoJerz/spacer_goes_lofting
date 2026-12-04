pub mod body_painter;
pub mod canvas;
pub mod ribbon;
pub mod ship_zone;
pub mod window;

use crate::assets::{AppCursors, AppTextures};
use crate::ship::{BodyKind, ShipDocument};
use crate::ui::canvas::CanvasState;
use eframe::egui;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActiveTool {
	#[default]
	None,
	Hull,
	Bay,
}

impl ActiveTool {
	pub fn body_kind(self) -> Option<BodyKind> {
		match self {
			Self::None => None,
			Self::Hull => Some(BodyKind::Hull),
			Self::Bay => Some(BodyKind::Bay),
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppAction {
	NewShip,
	OpenFile,
	SaveProject,
	SaveFleet,
	BodyHull,
	BodyFrame,
	BodyBay,
	CancelTool,
	SaveShip(usize),
	MoveShip { index: usize, grid_pos: [f32; 2] },
	SetBodyCell {
		ship_index: usize,
		cell: [i32; 2],
		kind: Option<BodyKind>,
	},
}

#[derive(Clone, Copy)]
pub struct UiView<'a> {
	pub theme_color: egui::Color32,
	pub status_text: Option<&'a str>,
	pub active_tool: ActiveTool,
	pub ships: &'a [ShipDocument],
	pub textures: &'a AppTextures,
}

pub fn draw(view: UiView<'_>, canvas: &mut CanvasState, ui: &mut egui::Ui) -> Option<AppAction> {
	let window_rect = ui.max_rect();
	ui.spacing_mut().item_spacing = egui::Vec2::ZERO;

	let cancel_action = (view.active_tool != ActiveTool::None
		&& ui.input(|i| i.key_pressed(egui::Key::Escape)))
	.then_some(AppAction::CancelTool);

	let separator_color = ui.style().visuals.panel_fill;
	let ribbon_action = ui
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
			ribbon::draw_ribbon(ui, view.theme_color, view.active_tool)
		})
		.inner;

	let canvas_action =
		canvas::draw_canvas(canvas, view.ships, view.active_tool, window_rect, ui);
	window::handle_window_resize(ui, window_rect);
	apply_cursor_style(ui.ctx(), &view.textures.cursors, view.active_tool);

	ribbon_action.or(canvas_action).or(cancel_action)
}

fn apply_cursor_style(ctx: &egui::Context, cursors: &AppCursors, active_tool: ActiveTool) {
	let icon = ctx.output(|o| o.cursor_icon);
	let custom = match icon {
		egui::CursorIcon::Default => match active_tool {
			ActiveTool::Hull => Some(cursors.hull.clone()),
			ActiveTool::Bay => Some(cursors.bay.clone()),
			ActiveTool::None => Some(cursors.default.clone()),
		},
		egui::CursorIcon::PointingHand => Some(cursors.pointer.clone()),
		_ => None,
	};
	ctx.set_cursor_image(custom);
}
