use crate::ship::zone;
use crate::ship::ShipDocument;
use crate::theme;
use crate::ui::ship_zone::{self, ZoneDrag};
use crate::ui::AppAction;
use eframe::egui;

const MIN_ZOOM: f32 = 0.25;
const MAX_ZOOM: f32 = 4.0;
const ZOOM_SPEED: f32 = 0.002;
const MIN_GRID_STEP_PX: f32 = 16.0;

#[derive(Default)]
pub struct CanvasState {
	pub pan: egui::Vec2,
	pub zoom: f32,
	pub active_drag: Option<ZoneDrag>,
}

impl CanvasState {
	pub fn new() -> Self {
		Self {
			pan: egui::Vec2::ZERO,
			zoom: 1.0,
			active_drag: None,
		}
	}

	pub fn origin(&self, viewport: egui::Rect) -> egui::Pos2 {
		viewport.center() + self.pan
	}

	pub fn grid_to_screen(&self, viewport: egui::Rect, grid_pos: [f32; 2]) -> egui::Pos2 {
		let world_pos = egui::vec2(grid_pos[0], grid_pos[1])*theme::GRID_SIZE;
		self.origin(viewport) + world_pos*self.zoom
	}

	pub fn screen_to_grid(&self, viewport: egui::Rect, screen_pos: egui::Pos2) -> [f32; 2] {
		let world_pos = (screen_pos - self.origin(viewport))/self.zoom;
		[world_pos.x/theme::GRID_SIZE, world_pos.y/theme::GRID_SIZE]
	}

	pub fn zone_screen_rect(&self, viewport: egui::Rect, grid_pos: [f32; 2]) -> egui::Rect {
		let half = zone::ZONE_HALF_EXTENT_F;
		let min = self.grid_to_screen(viewport, [grid_pos[0] - half, grid_pos[1] - half]);
		let max = self.grid_to_screen(viewport, [grid_pos[0] + half, grid_pos[1] + half]);
		egui::Rect::from_min_max(min, max)
	}

	pub fn zoom_around(&mut self, viewport: egui::Rect, pointer: egui::Pos2, scroll_delta: f32) {
		let old_zoom = self.zoom;
		let factor = (scroll_delta*ZOOM_SPEED).exp();
		self.zoom = (self.zoom*factor).clamp(MIN_ZOOM, MAX_ZOOM);

		let rel = pointer - self.origin(viewport);
		self.pan += rel*(1.0 - self.zoom/old_zoom);
	}
}

pub fn draw_canvas(
	canvas: &mut CanvasState,
	ships: &[ShipDocument],
	window_rect: egui::Rect,
	ui: &mut egui::Ui,
) -> Option<AppAction> {
	let (rect, _) = ui.allocate_exact_size(ui.available_size(), egui::Sense::hover());

	handle_pan_and_zoom(canvas, ui, rect);

	let painter = ui.painter_at(rect);
	painter.rect_filled(rect, 0.0, theme::CANVAS_BG);

	draw_dot_grid(&painter, rect, canvas);
	draw_origin_marker(&painter, rect, canvas);

	let interact_bounds = compute_interact_bounds(ui, rect, window_rect);
	ship_zone::draw_all_zones(ui, &painter, rect, interact_bounds, canvas, ships)
}

fn compute_interact_bounds(
	ui: &egui::Ui,
	canvas_rect: egui::Rect,
	window_rect: egui::Rect,
) -> egui::Rect {
	let is_maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
	if is_maximized {
		canvas_rect
	} else {
		canvas_rect.intersect(window_rect.shrink(theme::WINDOW_RESIZE_BORDER))
	}
}

fn handle_pan_and_zoom(canvas: &mut CanvasState, ui: &egui::Ui, rect: egui::Rect) {
	let (middle_down, delta, hover_pos, scroll) = ui.input(|i| {
		(
			i.pointer.button_down(egui::PointerButton::Middle),
			i.pointer.delta(),
			i.pointer.hover_pos(),
			i.smooth_scroll_delta.y,
		)
	});

	let pointer_in_canvas = hover_pos.is_some_and(|pos| rect.contains(pos));

	if middle_down && (pointer_in_canvas || delta != egui::Vec2::ZERO) {
		canvas.pan += delta;
	}

	if pointer_in_canvas
		&& scroll != 0.0
		&& let Some(pointer) = hover_pos
	{
		canvas.zoom_around(rect, pointer, scroll);
	}
}

fn draw_dot_grid(painter: &egui::Painter, rect: egui::Rect, canvas: &CanvasState) {
	let mut step = theme::GRID_SIZE*canvas.zoom;
	while step < MIN_GRID_STEP_PX {
		step *= 2.0;
	}

	let origin = canvas.origin(rect);
	let offset_x = (origin.x - rect.left()).rem_euclid(step);
	let offset_y = (origin.y - rect.top()).rem_euclid(step);
	let dot_radius = grid_dot_radius(canvas.zoom);

	let mut x = rect.left() + offset_x;
	while x <= rect.right() {
		let mut y = rect.top() + offset_y;
		while y <= rect.bottom() {
			painter.circle_filled(egui::pos2(x, y), dot_radius, theme::GRID_DOT);
			y += step;
		}
		x += step;
	}
}

fn draw_origin_marker(painter: &egui::Painter, rect: egui::Rect, canvas: &CanvasState) {
	let origin = canvas.origin(rect);
	if rect.contains(origin) {
		let radius = (grid_dot_radius(canvas.zoom) + 1.5).min(4.0);
		painter.circle_filled(origin, radius, theme::ORIGIN_DOT);
	}
}

fn grid_dot_radius(zoom: f32) -> f32 {
	(1.5*zoom.sqrt()).clamp(1.0, 2.5)
}
