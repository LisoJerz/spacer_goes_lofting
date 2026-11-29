use crate::ship::ShipDocument;

pub const ZONE_HALF_EXTENT: i32 = 4;
pub const ZONE_HALF_EXTENT_F: f32 = ZONE_HALF_EXTENT as f32;
pub const ZONE_SIZE: f32 = (ZONE_HALF_EXTENT*2) as f32;
const DEFAULT_SPAWN_STEP: i32 = ZONE_HALF_EXTENT*2 + 2;

pub fn snap_to_grid(pos: [f32; 2]) -> [f32; 2] {
	[pos[0].round(), pos[1].round()]
}

pub fn zones_overlap(a: [f32; 2], b: [f32; 2]) -> bool {
	let limit = ZONE_SIZE - 0.001;
	(a[0] - b[0]).abs() < limit && (a[1] - b[1]).abs() < limit
}

pub fn is_zone_free(
	ships: &[ShipDocument],
	ignore_index: Option<usize>,
	candidate: [f32; 2],
) -> bool {
	ships
		.iter()
		.enumerate()
		.all(|(i, other)| Some(i) == ignore_index || !zones_overlap(candidate, other.grid_pos))
}

pub fn find_spawn_grid_pos(ships: &[ShipDocument]) -> [f32; 2] {
	let mut col = 0_i32;
	loop {
		let candidate = [(col*DEFAULT_SPAWN_STEP) as f32, 0.0];
		if is_zone_free(ships, None, candidate) {
			return candidate;
		}
		col += 1;
	}
}

pub fn closest_free_grid_pos(
	ships: &[ShipDocument],
	moving_index: usize,
	desired_raw: [f32; 2],
) -> [f32; 2] {
	let snapped = snap_to_grid(desired_raw);
	if is_zone_free(ships, Some(moving_index), snapped) {
		return snapped;
	}

	let sx = snapped[0] as i32;
	let sy = snapped[1] as i32;
	let span = ZONE_HALF_EXTENT*2;

	let mut best: Option<([f32; 2], f32)> = None;
	let mut consider = |gx: i32, gy: i32| {
		let cand = [gx as f32, gy as f32];
		if !is_zone_free(ships, Some(moving_index), cand) {
			return;
		}
		let dx = cand[0] - desired_raw[0];
		let dy = cand[1] - desired_raw[1];
		let dist_sq = dx*dx + dy*dy;
		if best.is_none_or(|(_, best_d)| dist_sq < best_d) {
			best = Some((cand, dist_sq));
		}
	};

	let search_radius = span*2;
	for dy in -search_radius..=search_radius {
		for dx in -search_radius..=search_radius {
			consider(sx + dx, sy + dy);
		}
	}

	for (i, other) in ships.iter().enumerate() {
		if i == moving_index {
			continue;
		}
		let ox = other.grid_pos[0].round() as i32;
		let oy = other.grid_pos[1].round() as i32;
		for edge_x in [ox - span, ox + span] {
			consider(edge_x, sy.clamp(oy - span, oy + span));
		}
		for edge_y in [oy - span, oy + span] {
			consider(sx.clamp(ox - span, ox + span), edge_y);
		}
	}

	best.map_or(ships[moving_index].grid_pos, |(pos, _)| pos)
}
