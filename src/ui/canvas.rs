use crate::ship::ShipDocument;
use crate::theme;
use eframe::egui;

const MIN_ZOOM: f32 = 0.25;
const MAX_ZOOM: f32 = 4.0;
const ZOOM_SPEED: f32 = 0.002;
const MIN_GRID_STEP_PX: f32 = 16.0;

pub struct CanvasState {
	pub pan: egui::Vec2,
	pub zoom: f32,
}

impl Default for CanvasState {
	fn default() -> Self {
		Self {
			pan: egui::Vec2::ZERO,
			zoom: 1.0,
		}
	}
}

impl CanvasState {
	pub fn origin(&self, viewport: egui::Rect) -> egui::Pos2 {
		viewport.center() + self.pan
	}

	pub fn grid_to_screen(&self, viewport: egui::Rect, grid_pos: [f32; 2]) -> egui::Pos2 {
		let world_pos = egui::vec2(grid_pos[0], grid_pos[1])*theme::GRID_SIZE;
		self.origin(viewport) + world_pos*self.zoom
	}

	#[allow(dead_code)]
	pub fn screen_to_grid(&self, viewport: egui::Rect, screen_pos: egui::Pos2) -> [f32; 2] {
		let world_pos = (screen_pos - self.origin(viewport))/self.zoom;
		[world_pos.x/theme::GRID_SIZE, world_pos.y/theme::GRID_SIZE]
	}

	pub fn zoom_around(&mut self, viewport: egui::Rect, pointer: egui::Pos2, scroll_delta: f32) {
		let old_zoom = self.zoom;
		let factor = (scroll_delta*ZOOM_SPEED).exp();
		self.zoom = (self.zoom*factor).clamp(MIN_ZOOM, MAX_ZOOM);

		let rel = pointer - self.origin(viewport);
		self.pan += rel*(1.0 - self.zoom/old_zoom);
	}
}

pub fn draw_canvas(canvas: &mut CanvasState, ships: &[ShipDocument], ui: &mut egui::Ui) {
	let (rect, response) =
		ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag());

	handle_canvas_input(canvas, ui, rect, &response);

	let painter = ui.painter_at(rect);
	painter.rect_filled(rect, 0.0, theme::CANVAS_BG);

	draw_dot_grid(&painter, rect, canvas);
	draw_origin_marker(&painter, rect, canvas);
	draw_ships(&painter, rect, canvas, ships);
}

fn handle_canvas_input(
	canvas: &mut CanvasState,
	ui: &egui::Ui,
	rect: egui::Rect,
	response: &egui::Response,
) {
	if response.dragged_by(egui::PointerButton::Middle) {
		canvas.pan += response.drag_delta();
	}

	if response.hovered() {
		let scroll = ui.input(|i| i.smooth_scroll_delta.y);
		if scroll != 0.0
			&& let Some(pointer) = ui.input(|i| i.pointer.hover_pos())
		{
			canvas.zoom_around(rect, pointer, scroll);
		}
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

fn draw_ships(
	painter: &egui::Painter,
	rect: egui::Rect,
	canvas: &CanvasState,
	ships: &[ShipDocument],
) {
	let ship_radius = (8.0*canvas.zoom).clamp(4.0, 22.0);
	let label_size = (13.0*canvas.zoom.sqrt()).clamp(10.0, 18.0);
	let visible_bounds = rect.expand(120.0);

	for ship in ships {
		let screen_pos = canvas.grid_to_screen(rect, ship.grid_pos);
		if !visible_bounds.contains(screen_pos) {
			continue;
		}

		painter.circle_filled(screen_pos, ship_radius, ship.root.meta.color);
		painter.circle_stroke(
			screen_pos,
			ship_radius,
			egui::Stroke::new(1.5, theme::CANVAS_BG),
		);
		painter.text(
			screen_pos + egui::vec2(0.0, ship_radius + 6.0),
			egui::Align2::CENTER_TOP,
			&ship.name,
			egui::FontId::proportional(label_size),
			theme::SHIP_LABEL_TEXT,
		);
	}
}

fn grid_dot_radius(zoom: f32) -> f32 {
	(1.5*zoom.sqrt()).clamp(1.0, 2.5)
}
