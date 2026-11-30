use std::collections::{BTreeMap, BTreeSet};

pub const CELL_UNITS: f32 = 32.0;
pub const FILLET_UNITS: f32 = 13.344;
pub const FILLET_RATIO: f32 = FILLET_UNITS/CELL_UNITS;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HullShape {
	cells: BTreeSet<[i32; 2]>,
}

impl HullShape {
	pub fn from_cells(iter: impl IntoIterator<Item = [i32; 2]>) -> Self {
		Self {
			cells: iter.into_iter().collect(),
		}
	}

	pub fn is_empty(&self) -> bool {
		self.cells.is_empty()
	}

	pub fn contains(&self, cell: [i32; 2]) -> bool {
		self.cells.contains(&cell)
	}

	pub fn set(&mut self, cell: [i32; 2], present: bool) -> bool {
		if present {
			self.cells.insert(cell)
		} else {
			self.cells.remove(&cell)
		}
	}

	pub fn iter(&self) -> impl Iterator<Item = [i32; 2]> + '_ {
		self.cells.iter().copied()
	}

	pub fn to_svg_path(&self) -> String {
		if self.cells.is_empty() {
			return String::new();
		}

		let mut outgoing: BTreeMap<[i32; 2], Vec<Dir>> = BTreeMap::new();
		for &[cx, cy] in &self.cells {
			if !self.contains([cx, cy - 1]) {
				outgoing.entry([cx, cy]).or_default().push(Dir::Right);
			}
			if !self.contains([cx + 1, cy]) {
				outgoing.entry([cx + 1, cy]).or_default().push(Dir::Down);
			}
			if !self.contains([cx, cy + 1]) {
				outgoing
					.entry([cx + 1, cy + 1])
					.or_default()
					.push(Dir::Left);
			}
			if !self.contains([cx - 1, cy]) {
				outgoing.entry([cx, cy + 1]).or_default().push(Dir::Up);
			}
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
					subpaths.push(format_svg_loop(&loop_edges));
				}
			}
		}

		subpaths.join(" ")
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

fn format_svg_loop(edges: &[([i32; 2], Dir)]) -> String {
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

	let r = FILLET_UNITS;
	let mut out = String::new();

	for (idx, &(v, in_dir, out_dir)) in corners.iter().enumerate() {
		let vx = (v[0] as f32)*CELL_UNITS;
		let vy = (v[1] as f32)*CELL_UNITS;
		let [ix, iy] = in_dir.unit_f32();
		let [ox, oy] = out_dir.unit_f32();

		let enter_x = vx - ix*r;
		let enter_y = vy - iy*r;
		let exit_x = vx + ox*r;
		let exit_y = vy + oy*r;
		let sweep = if out_dir == in_dir.turn_cw() { 1 } else { 0 };

		if idx == 0 {
			out.push_str(&format!("M {enter_x:.3} {enter_y:.3}"));
		} else {
			out.push_str(&format!(" L {enter_x:.3} {enter_y:.3}"));
		}

		out.push_str(&format!(
			" A {r:.3} {r:.3} 0 0 {sweep} {exit_x:.3} {exit_y:.3}"
		));
	}

	let &(first_v, first_in, _) = &corners[0];
	let [ix, iy] = first_in.unit_f32();
	let close_x = (first_v[0] as f32)*CELL_UNITS - ix*r;
	let close_y = (first_v[1] as f32)*CELL_UNITS - iy*r;
	out.push_str(&format!(" L {close_x:.3} {close_y:.3} Z"));
	out
}
