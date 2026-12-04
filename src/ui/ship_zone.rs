use crate::ship::{zone, BodyKind, ShipDocument};
use crate::theme;
use crate::ui::body_painter;
use crate::ui::canvas::CanvasState;
use crate::ui::{ActiveTool, AppAction};
use eframe::egui;

#[derive(Clone, Copy)]
pub struct ZoneDrag {
	pub ship_index: usize,
	pub grab_offset_grid: [f32; 2],
}

pub fn draw_all_zones(
	ui: &mut egui::Ui,
	painter: &egui::Painter,
	canvas_rect: egui::Rect,
	interact_bounds: egui::Rect,
	canvas: &mut CanvasState,
	ships: &[ShipDocument],
	active_tool: ActiveTool,
) -> Option<AppAction> {
	let pending_move = update_active_drag(canvas, ships, canvas_rect, ui);
	let mut action = pending_move.and_then(|(index, grid_pos)| {
		(ships[index].grid_pos != grid_pos).then_some(AppAction::MoveShip { index, grid_pos })
	});

	let dragged_idx = canvas.active_drag.map(|d| d.ship_index);
	for idx in 0..ships.len() {
		if Some(idx) == dragged_idx {
			continue;
		}
		if let Some(act) = draw_single_zone(
			ui,
			painter,
			canvas_rect,
			interact_bounds,
			canvas,
			ships,
			idx,
			None,
			active_tool,
		) {
			action = Some(act);
		}
	}

	if let Some(idx) = dragged_idx
		&& idx < ships.len()
	{
		let override_pos = pending_move.and_then(|(m_idx, pos)| (m_idx == idx).then_some(pos));
		if let Some(act) = draw_single_zone(
			ui,
			painter,
			canvas_rect,
			interact_bounds,
			canvas,
			ships,
			idx,
			override_pos,
			active_tool,
		) {
			action = Some(act);
		}
	}

	action
}

fn update_active_drag(
	canvas: &mut CanvasState,
	ships: &[ShipDocument],
	canvas_rect: egui::Rect,
	ui: &egui::Ui,
) -> Option<(usize, [f32; 2])> {
	let drag = canvas.active_drag?;

	if drag.ship_index >= ships.len() {
		canvas.active_drag = None;
		return None;
	}

	let (primary_down, pointer_pos) = ui.input(|i| {
		(
			i.pointer.primary_down(),
			i.pointer.interact_pos().or_else(|| i.pointer.hover_pos()),
		)
	});

	if !primary_down {
		canvas.active_drag = None;
		return None;
	}

	let pos = pointer_pos?;
	let pointer_grid = canvas.screen_to_grid(canvas_rect, pos);
	let desired_raw = [
		pointer_grid[0] - drag.grab_offset_grid[0],
		pointer_grid[1] - drag.grab_offset_grid[1],
	];
	let next_pos = zone::closest_free_grid_pos(ships, drag.ship_index, desired_raw);
	Some((drag.ship_index, next_pos))
}

#[allow(clippy::too_many_arguments)]
fn draw_single_zone(
	ui: &mut egui::Ui,
	painter: &egui::Painter,
	canvas_rect: egui::Rect,
	interact_bounds: egui::Rect,
	canvas: &mut CanvasState,
	ships: &[ShipDocument],
	idx: usize,
	override_pos: Option<[f32; 2]>,
	active_tool: ActiveTool,
) -> Option<AppAction> {
	let ship = &ships[idx];
	let grid_pos = override_pos.unwrap_or(ship.grid_pos);
	let zone_rect = canvas.zone_screen_rect(canvas_rect, grid_pos);
	if !canvas_rect.intersects(zone_rect) {
		return None;
	}

	let is_dragging = canvas.active_drag.is_some_and(|d| d.ship_index == idx);
	let accent = ship.root.meta.color;
	let rounding = egui::CornerRadius::same(7);

	let body_top_y = canvas
		.grid_to_screen(canvas_rect, [grid_pos[0], grid_pos[1] - zone::ZONE_HALF_EXTENT_F])
		.y
		.clamp(zone_rect.min.y, zone_rect.max.y);
	let ribbon_rect = egui::Rect::from_min_max(
		zone_rect.min,
		egui::pos2(zone_rect.max.x, body_top_y),
	);
	let body_rect = egui::Rect::from_min_max(
		egui::pos2(zone_rect.min.x, body_top_y),
		zone_rect.max,
	);

	let pad = (3.0*canvas.zoom).clamp(2.0, 5.0);
	let max_btn_w = (ribbon_rect.width() - pad*2.0).max(0.0);
	let btn_w = (50.0*canvas.zoom.sqrt()).clamp(34.0, 62.0).min(max_btn_w);
	let btn_h = (ribbon_rect.height() - pad*2.0).clamp(0.0, 26.0);
	let save_rect = egui::Rect::from_center_size(
		egui::pos2(ribbon_rect.max.x - pad - btn_w*0.5, ribbon_rect.center().y),
		egui::vec2(btn_w, btn_h),
	);
	let drag_rect = egui::Rect::from_min_max(
		ribbon_rect.min,
		egui::pos2(
			(save_rect.min.x - pad).max(ribbon_rect.min.x),
			ribbon_rect.max.y,
		),
	);

	let mut action = None;
	let mut drag_hovered = false;
	let mut save_hovered = false;

	let clipped_save = save_rect.intersect(interact_bounds);
	if canvas.active_drag.is_none() && clipped_save.width() > 2.0 && clipped_save.height() > 2.0 {
		let save_resp = ui.interact(
			clipped_save,
			ui.scope_id().with(("zone_save", idx)),
			egui::Sense::click(),
		);
		save_hovered = save_resp.hovered();
		if save_hovered {
			ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
		}
		if save_resp.clicked() {
			action = Some(AppAction::SaveShip(idx));
		}
	}

	let clipped_drag = drag_rect.intersect(interact_bounds);
	if canvas.active_drag.is_none() && clipped_drag.width() > 2.0 && clipped_drag.height() > 2.0 {
		let drag_resp = ui.interact(
			clipped_drag,
			ui.scope_id().with(("zone_ribbon_drag", idx)),
			egui::Sense::click_and_drag(),
		);
		drag_hovered = drag_resp.hovered();
		if drag_resp.drag_started_by(egui::PointerButton::Primary) {
			let press_pos = ui
				.input(|i| i.pointer.press_origin().or_else(|| i.pointer.hover_pos()))
				.unwrap_or(clipped_drag.center());
			let press_grid = canvas.screen_to_grid(canvas_rect, press_pos);
			canvas.active_drag = Some(ZoneDrag {
				ship_index: idx,
				grab_offset_grid: [press_grid[0] - grid_pos[0], press_grid[1] - grid_pos[1]],
			});
		}
	}

	let fill_alpha = if is_dragging { 22 } else { 12 };
	let zone_fill =
		egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), fill_alpha);
	painter.rect_filled(zone_rect, rounding, zone_fill);

	painter.rect_filled(
		ribbon_rect,
		egui::CornerRadius {
			nw: 7,
			ne: 7,
			sw: 0,
			se: 0,
		},
		theme::ZONE_RIBBON_BG,
	);

	let sep_alpha = if is_dragging || drag_hovered { 220 } else { 140 };
	let border_color =
		egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), sep_alpha);

	let body_painter = painter.with_clip_rect(body_rect.intersect(canvas_rect));
	if ship.body.is_empty() {
		let ship_pos = canvas.grid_to_screen(canvas_rect, grid_pos);
		let ship_radius = (8.0*canvas.zoom).clamp(4.0, 22.0);
		body_painter.circle_filled(ship_pos, ship_radius, accent);
		body_painter.circle_stroke(
			ship_pos,
			ship_radius,
			egui::Stroke::new(1.5, theme::CANVAS_BG),
		);
	} else {
		body_painter::draw_body(&body_painter, canvas_rect, canvas, grid_pos, &ship.body, accent);
	}

	if let Some(tool_kind) = active_tool.body_kind()
		&& canvas.active_drag.is_none()
		&& let Some(cell_action) = handle_body_painting(
			ui,
			&body_painter,
			canvas_rect,
			body_rect.intersect(interact_bounds),
			canvas,
			ship,
			idx,
			grid_pos,
			tool_kind,
		)
	{
		action = Some(cell_action);
	}

	painter.line_segment(
		[
			egui::pos2(ribbon_rect.min.x, ribbon_rect.max.y),
			egui::pos2(ribbon_rect.max.x, ribbon_rect.max.y),
		],
		egui::Stroke::new(1.0, border_color),
	);

	let border_width = if is_dragging { 2.0 } else { 1.5 };
	painter.rect_stroke(
		zone_rect,
		rounding,
		egui::Stroke::new(border_width, border_color),
		egui::StrokeKind::Inside,
	);

	let title_pad = (8.0*canvas.zoom).clamp(4.0, 10.0);
	let title_clip = egui::Rect::from_min_max(
		egui::pos2(drag_rect.min.x + title_pad, drag_rect.min.y),
		egui::pos2(
			(drag_rect.max.x - 2.0).max(drag_rect.min.x + title_pad),
			drag_rect.max.y,
		),
	)
	.intersect(canvas_rect);

	if title_clip.width() > 4.0 && ribbon_rect.height() >= 10.0 {
		let font_size = (13.0*canvas.zoom.sqrt()).clamp(9.0, 16.0);
		let label = ship.display_name();
		painter.with_clip_rect(title_clip).text(
			egui::pos2(title_clip.min.x, ribbon_rect.center().y),
			egui::Align2::LEFT_CENTER,
			label,
			egui::FontId::proportional(font_size),
			theme::SHIP_LABEL_TEXT,
		);
	}

	if save_rect.width() > 8.0 && save_rect.height() > 8.0 {
		let btn_bg = if save_hovered {
			theme::ZONE_SAVE_HOVER
		} else {
			theme::ZONE_SAVE_BG
		};
		let btn_rounding = (3.0*canvas.zoom).clamp(2.0, 4.0);
		painter.rect_filled(save_rect, btn_rounding, btn_bg);
		painter.rect_stroke(
			save_rect,
			btn_rounding,
			egui::Stroke::new(1.0, border_color),
			egui::StrokeKind::Inside,
		);

		let btn_font_size = (11.0*canvas.zoom.sqrt()).clamp(8.5, 13.5);
		painter.with_clip_rect(save_rect.intersect(canvas_rect)).text(
			save_rect.center(),
			egui::Align2::CENTER_CENTER,
			"SAVE",
			egui::FontId::proportional(btn_font_size),
			egui::Color32::WHITE,
		);
	}

	action
}

#[allow(clippy::too_many_arguments)]
fn handle_body_painting(
	ui: &egui::Ui,
	body_painter: &egui::Painter,
	canvas_rect: egui::Rect,
	clipped_body: egui::Rect,
	canvas: &CanvasState,
	ship: &ShipDocument,
	ship_index: usize,
	grid_pos: [f32; 2],
	tool_kind: BodyKind,
) -> Option<AppAction> {
	if clipped_body.width() <= 2.0 || clipped_body.height() <= 2.0 {
		return None;
	}

	let (hover_pos, primary_down, secondary_down) = ui.input(|i| {
		(
			i.pointer.hover_pos(),
			i.pointer.button_down(egui::PointerButton::Primary),
			i.pointer.button_down(egui::PointerButton::Secondary),
		)
	});

	let ptr = hover_pos?;
	if !clipped_body.contains(ptr) {
		return None;
	}

	let world_grid = canvas.screen_to_grid(canvas_rect, ptr);
	let cell = [
		(world_grid[0] - grid_pos[0]).floor() as i32,
		(world_grid[1] - grid_pos[1]).floor() as i32,
	];
	if !zone::is_editable_cell(cell) {
		return None;
	}

	let cell_rect = canvas.cell_screen_rect(canvas_rect, grid_pos, cell);
	let existing = ship.body.get(cell);
	body_painter::draw_cell_hover(body_painter, cell_rect, ship.root.meta.color, tool_kind, existing);

	if primary_down && existing != Some(tool_kind) {
		Some(AppAction::SetBodyCell {
			ship_index,
			cell,
			kind: Some(tool_kind),
		})
	} else if secondary_down && existing.is_some() {
		Some(AppAction::SetBodyCell {
			ship_index,
			cell,
			kind: None,
		})
	} else {
		None
	}
}
