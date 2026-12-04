use crate::theme;
use eframe::egui;
use std::collections::{BTreeMap, BTreeSet};

pub const CELL_UNITS: f32 = 32.0;
pub const HULL_FILLET_UNITS: f32 = 13.344;
pub const BAY_FILLET_UNITS: f32 = HULL_FILLET_UNITS/3.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BodyKind {
	Bay,
	Hull,
}

impl BodyKind {
	pub fn fillet_units(self) -> f32 {
		match self {
			Self::Hull => HULL_FILLET_UNITS,
			Self::Bay => BAY_FILLET_UNITS,
		}
	}

	pub fn fillet_ratio(self) -> f32 {
		self.fillet_units()/CELL_UNITS
	}

	pub fn color(self, ship_color: egui::Color32) -> egui::Color32 {
		match self {
			Self::Hull => ship_color,
			Self::Bay => theme::scale_color_brightness(ship_color, 0.5),
		}
	}
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShipBody {
	cells: BTreeMap<[i32; 2], BodyKind>,
}

impl ShipBody {
	pub fn from_layers(
		hull_cells: impl IntoIterator<Item = [i32; 2]>,
		bay_cells: impl IntoIterator<Item = [i32; 2]>,
	) -> Self {
		let mut cells = BTreeMap::new();
		for cell in bay_cells {
			cells.insert(cell, BodyKind::Bay);
		}
		for cell in hull_cells {
			cells.insert(cell, BodyKind::Hull);
		}
		Self { cells }
	}

	pub fn is_empty(&self) -> bool {
		self.cells.is_empty()
	}

	pub fn get(&self, cell: [i32; 2]) -> Option<BodyKind> {
		self.cells.get(&cell).copied()
	}

	pub fn contains_any(&self, cell: [i32; 2]) -> bool {
		self.cells.contains_key(&cell)
	}

	pub fn set(&mut self, cell: [i32; 2], kind: Option<BodyKind>) -> bool {
		match kind {
			Some(k) => self.cells.insert(cell, k) != Some(k),
			None => self.cells.remove(&cell).is_some(),
		}
	}

	pub fn iter(&self) -> impl Iterator<Item = ([i32; 2], BodyKind)> + '_ {
		self.cells.iter().map(|(&c, &k)| (c, k))
	}

	pub fn cells_of(&self, kind: BodyKind) -> impl Iterator<Item = [i32; 2]> + '_ {
		self.cells
			.iter()
			.filter_map(move |(&c, &k)| (k == kind).then_some(c))
	}

	pub fn to_svg_path(&self, kind: BodyKind) -> String {
		let mut outgoing: BTreeMap<[i32; 2], Vec<Dir>> = BTreeMap::new();
		let mut has_any = false;

		for ([cx, cy], cell_kind) in self.iter() {
			if cell_kind != kind {
				continue;
			}
			has_any = true;
			if self.get([cx, cy - 1]) != Some(kind) {
				outgoing.entry([cx, cy]).or_default().push(Dir::Right);
			}
			if self.get([cx + 1, cy]) != Some(kind) {
				outgoing.entry([cx + 1, cy]).or_default().push(Dir::Down);
			}
			if self.get([cx, cy + 1]) != Some(kind) {
				outgoing
					.entry([cx + 1, cy + 1])
					.or_default()
					.push(Dir::Left);
			}
			if self.get([cx - 1, cy]) != Some(kind) {
				outgoing.entry([cx, cy + 1]).or_default().push(Dir::Up);
			}
		}

		if !has_any {
			return String::new();
		}

		let mut used: BTreeSet<([i32; 2], Dir)> = BTreeSet::new();
		let mut subpaths = Vec::new();

		for (&start_v, dirs) in &outgoing {
			for &start_dir in dirs {
				if used.contains(&(start_v, start_dir)) {
					continue;
				}
				let loop_edges = trace_loop(&outgoing, &mut used, start_v, start_dir);
				if !loop_edges.is_empty() {
					subpaths.push(self.format_svg_loop(&loop_edges, kind));
				}
			}
		}

		subpaths.join(" ")
	}

	fn vertex_touches_other_kind(&self, v: [i32; 2], kind: BodyKind) -> bool {
		let around = [
			[v[0] - 1, v[1] - 1],
			[v[0], v[1] - 1],
			[v[0] - 1, v[1]],
			[v[0], v[1]],
		];
		around
			.into_iter()
			.any(|c| matches!(self.get(c), Some(other) if other != kind))
	}

	fn format_svg_loop(&self, edges: &[([i32; 2], Dir)], kind: BodyKind) -> String {
		let mut corners: Vec<([i32; 2], Dir, Dir)> = Vec::new();
		for i in 0..edges.len() {
			let (_, prev_dir) = edges[(i + edges.len() - 1) % edges.len()];
			let (v, cur_dir) = edges[i];
			if prev_dir != cur_dir {
				corners.push((v, prev_dir, cur_dir));
			}
		}

		if corners.is_empty() {
			return String::new();
		}

		let base_r = kind.fillet_units();
		let mut out = String::new();
		let mut first_enter = [0.0_f32, 0.0_f32];

		for (idx, &(v, in_dir, out_dir)) in corners.iter().enumerate() {
			let vx = (v[0] as f32)*CELL_UNITS;
			let vy = (v[1] as f32)*CELL_UNITS;
			let is_convex = out_dir == in_dir.turn_cw();
			let sharp = is_convex && self.vertex_touches_other_kind(v, kind);
			let r = if sharp { 0.0 } else { base_r };

			let [ix, iy] = in_dir.unit_f32();
			let [ox, oy] = out_dir.unit_f32();
			let enter_x = vx - ix*r;
			let enter_y = vy - iy*r;

			if idx == 0 {
				first_enter = [enter_x, enter_y];
				out.push_str(&format!("M {enter_x:.3} {enter_y:.3}"));
			} else {
				out.push_str(&format!(" L {enter_x:.3} {enter_y:.3}"));
			}

			if r > 0.0 {
				let exit_x = vx + ox*r;
				let exit_y = vy + oy*r;
				let sweep = if is_convex { 1 } else { 0 };
				out.push_str(&format!(
					" A {r:.3} {r:.3} 0 0 {sweep} {exit_x:.3} {exit_y:.3}"
				));
			}
		}

		out.push_str(&format!(
			" L {:.3} {:.3} Z",
			first_enter[0], first_enter[1]
		));
		out
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Dir {
	Right,
	Down,
	Left,
	Up,
}

impl Dir {
	fn step(self) -> [i32; 2] {
		match self {
			Self::Right => [1, 0],
			Self::Down => [0, 1],
			Self::Left => [-1, 0],
			Self::Up => [0, -1],
		}
	}

	fn unit_f32(self) -> [f32; 2] {
		let [dx, dy] = self.step();
		[dx as f32, dy as f32]
	}

	fn turn_cw(self) -> Self {
		match self {
			Self::Right => Self::Down,
			Self::Down => Self::Left,
			Self::Left => Self::Up,
			Self::Up => Self::Right,
		}
	}

	fn turn_ccw(self) -> Self {
		match self {
			Self::Right => Self::Up,
			Self::Up => Self::Left,
			Self::Left => Self::Down,
			Self::Down => Self::Right,
		}
	}
}

fn trace_loop(
	outgoing: &BTreeMap<[i32; 2], Vec<Dir>>,
	used: &mut BTreeSet<([i32; 2], Dir)>,
	start_v: [i32; 2],
	start_dir: Dir,
) -> Vec<([i32; 2], Dir)> {
	let mut edges = Vec::new();
	let mut v = start_v;
	let mut dir = start_dir;

	loop {
		if !used.insert((v, dir)) {
			break;
		}
		edges.push((v, dir));

		let [dx, dy] = dir.step();
		let next_v = [v[0] + dx, v[1] + dy];
		if next_v == start_v && dir == start_dir {
			break;
		}

		let Some(candidates) = outgoing.get(&next_v) else {
			break;
		};

		let preferred = [dir.turn_cw(), dir, dir.turn_ccw()];
		let chosen = preferred.into_iter().find(|&cand| {
			candidates.contains(&cand)
				&& (!used.contains(&(next_v, cand)) || (next_v == start_v && cand == start_dir))
		});

		let Some(next_dir) = chosen else {
			break;
		};

		v = next_v;
		dir = next_dir;
		if v == start_v && dir == start_dir {
			break;
		}
	}

	edges
}
