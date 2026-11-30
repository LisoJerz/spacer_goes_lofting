use crate::ship::hull::{HullShape, FILLET_RATIO};
use crate::ui::canvas::CanvasState;
use eframe::egui;
use std::collections::BTreeSet;
use std::f32::consts::FRAC_PI_2;

const ARC_STEPS: usize = 12;

pub fn draw_hull(
	painter: &egui::Painter,
	canvas_rect: egui::Rect,
	canvas: &CanvasState,
	ship_grid_pos: [f32; 2],
	hull: &HullShape,
	color: egui::Color32,
) {
	if hull.is_empty() {
		return;
	}

	let mut mesh = egui::Mesh::default();
	let mut edge_strokes: Vec<Vec<egui::Pos2>> = Vec::new();
	let mut empty_neighbors: BTreeSet<[i32; 2]> = BTreeSet::new();

	for [cx, cy] in hull.iter() {
		for neighbor in [[cx - 1, cy], [cx + 1, cy], [cx, cy - 1], [cx, cy + 1]] {
			if !hull.contains(neighbor) {
				empty_neighbors.insert(neighbor);
			}
		}

		let rect = canvas.cell_screen_rect(canvas_rect, ship_grid_pos, [cx, cy]);
		let center = rect.center();
		let r = rect.width()*FILLET_RATIO;

		let quadrants = [
			(
				rect.left_top(),
				1.0_f32,
				1.0_f32,
				hull.contains([cx - 1, cy]),
				hull.contains([cx, cy - 1]),
			),
			(
				rect.right_top(),
				-1.0_f32,
				1.0_f32,
				hull.contains([cx + 1, cy]),
				hull.contains([cx, cy - 1]),
			),
			(
				rect.left_bottom(),
				1.0_f32,
				-1.0_f32,
				hull.contains([cx - 1, cy]),
				hull.contains([cx, cy + 1]),
			),
			(
				rect.right_bottom(),
				-1.0_f32,
				-1.0_f32,
				hull.contains([cx + 1, cy]),
				hull.contains([cx, cy + 1]),
			),
		];

		for (corner, sx, sy, has_x, has_y) in quadrants {
			if has_x || has_y {
				emit_solid_quadrant(
					&mut mesh,
					&mut edge_strokes,
					corner,
					center,
					has_x,
					has_y,
					color,
				);
			} else {
				emit_convex_quadrant(
					&mut mesh,
					&mut edge_strokes,
					corner,
					center,
					sx,
					sy,
					r,
					color,
				);
			}
		}
	}

	for [cx, cy] in empty_neighbors {
		let rect = canvas.cell_screen_rect(canvas_rect, ship_grid_pos, [cx, cy]);
		let r = rect.width()*FILLET_RATIO;

		let corners = [
			(rect.left_top(), 1.0_f32, 1.0_f32, [-1, 0], [0, -1], [-1, -1]),
			(
				rect.right_top(),
				-1.0_f32,
				1.0_f32,
				[1, 0],
				[0, -1],
				[1, -1],
			),
			(
				rect.left_bottom(),
				1.0_f32,
				-1.0_f32,
				[-1, 0],
				[0, 1],
				[-1, 1],
			),
			(
				rect.right_bottom(),
				-1.0_f32,
				-1.0_f32,
				[1, 0],
				[0, 1],
				[1, 1],
			),
		];

		for (corner, sx, sy, dx, dy, diag) in corners {
			if hull.contains([cx + dx[0], cy + dx[1]])
				&& hull.contains([cx + dy[0], cy + dy[1]])
				&& hull.contains([cx + diag[0], cy + diag[1]])
			{
				emit_concave_spandrel(&mut mesh, &mut edge_strokes, corner, sx, sy, r, color);
			}
		}
	}

	painter.add(egui::Shape::mesh(mesh));

	let aa_stroke = egui::Stroke::new(1.0, color);
	for chain in edge_strokes {
		if chain.len() == 2 {
			painter.line_segment([chain[0], chain[1]], aa_stroke);
		} else if chain.len() > 2 {
			painter.add(egui::Shape::line(chain, aa_stroke));
		}
	}
}

pub fn draw_cell_hover(
	painter: &egui::Painter,
	cell_rect: egui::Rect,
	accent: egui::Color32,
	already_filled: bool,
) {
	let r = (cell_rect.width()*FILLET_RATIO).round().clamp(1.0, 255.0) as u8;
	let rounding = egui::CornerRadius::same(r);
	let alpha = if already_filled { 40 } else { 70 };
	let fill = egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), alpha);
	let stroke_color =
		egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 190);

	if !already_filled {
		painter.rect_filled(cell_rect, rounding, fill);
	}
	painter.rect_stroke(
		cell_rect,
		rounding,
		egui::Stroke::new(1.2, stroke_color),
		egui::StrokeKind::Inside,
	);
}

fn emit_solid_quadrant(
	mesh: &mut egui::Mesh,
	edge_strokes: &mut Vec<Vec<egui::Pos2>>,
	corner: egui::Pos2,
	center: egui::Pos2,
	has_x: bool,
	has_y: bool,
	color: egui::Color32,
) {
	let p_horiz = egui::pos2(center.x, corner.y);
	let p_vert = egui::pos2(corner.x, center.y);

	let base = push_vertex(mesh, corner, color);
	let i1 = push_vertex(mesh, p_horiz, color);
	let i2 = push_vertex(mesh, center, color);
	let i3 = push_vertex(mesh, p_vert, color);

	mesh.add_triangle(base, i1, i2);
	mesh.add_triangle(base, i2, i3);

	if !has_y {
		edge_strokes.push(vec![corner, p_horiz]);
	}
	if !has_x {
		edge_strokes.push(vec![corner, p_vert]);
	}
}

#[allow(clippy::too_many_arguments)]
fn emit_convex_quadrant(
	mesh: &mut egui::Mesh,
	edge_strokes: &mut Vec<Vec<egui::Pos2>>,
	corner: egui::Pos2,
	center: egui::Pos2,
	sx: f32,
	sy: f32,
	r: f32,
	color: egui::Color32,
) {
	let arc_c = egui::pos2(corner.x + sx*r, corner.y + sy*r);
	let mut chain = Vec::with_capacity(ARC_STEPS + 3);
	chain.push(egui::pos2(center.x, corner.y));

	for k in 0..=ARC_STEPS {
		let theta = (k as f32/ARC_STEPS as f32)*FRAC_PI_2;
		chain.push(egui::pos2(
			arc_c.x - sx*r*theta.sin(),
			arc_c.y - sy*r*theta.cos(),
		));
	}

	chain.push(egui::pos2(corner.x, center.y));

	let fan_root = push_vertex(mesh, center, color);
	let mut prev = push_vertex(mesh, chain[0], color);
	for &pt in &chain[1..] {
		let cur = push_vertex(mesh, pt, color);
		mesh.add_triangle(fan_root, prev, cur);
		prev = cur;
	}

	edge_strokes.push(chain);
}

fn emit_concave_spandrel(
	mesh: &mut egui::Mesh,
	edge_strokes: &mut Vec<Vec<egui::Pos2>>,
	corner: egui::Pos2,
	sx: f32,
	sy: f32,
	r: f32,
	color: egui::Color32,
) {
	let arc_c = egui::pos2(corner.x + sx*r, corner.y + sy*r);
	let mut arc_pts = Vec::with_capacity(ARC_STEPS + 1);

	for k in 0..=ARC_STEPS {
		let theta = (k as f32/ARC_STEPS as f32)*FRAC_PI_2;
		arc_pts.push(egui::pos2(
			arc_c.x - sx*r*theta.sin(),
			arc_c.y - sy*r*theta.cos(),
		));
	}

	let fan_root = push_vertex(mesh, corner, color);
	let mut prev = push_vertex(mesh, arc_pts[0], color);
	for &pt in &arc_pts[1..] {
		let cur = push_vertex(mesh, pt, color);
		mesh.add_triangle(fan_root, prev, cur);
		prev = cur;
	}

	edge_strokes.push(arc_pts);
}

fn push_vertex(mesh: &mut egui::Mesh, pos: egui::Pos2, color: egui::Color32) -> u32 {
	let idx = mesh.vertices.len() as u32;
	mesh.vertices.push(egui::epaint::Vertex {
		pos,
		uv: egui::epaint::WHITE_UV,
		color,
	});
	idx
}
