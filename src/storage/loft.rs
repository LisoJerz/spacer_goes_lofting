use crate::ship::{HullShape, PartNode, ShipDocument};
use crate::storage::json::{self, JsonReader};
use std::fs;
use std::path::{Path, PathBuf};

pub struct LoftFile {
	pub path: PathBuf,
	pub content: String,
	pub hull: HullShape,
}

pub fn read_loft_file(path: PathBuf) -> Result<LoftFile, String> {
	let content = fs::read_to_string(&path)
		.map_err(|err| format!("Failed to read {path:?}: {err}"))?;
	let hull = parse_loft_hull(&content);
	Ok(LoftFile {
		path,
		content,
		hull,
	})
}

pub fn try_read_loft_source(path: &Path) -> Option<(String, HullShape)> {
	let content = fs::read_to_string(path).ok()?;
	let hull = parse_loft_hull(&content);
	Some((content, hull))
}

pub fn parse_loft_hull(input: &str) -> HullShape {
	if input.trim().is_empty() {
		return HullShape::default();
	}

	let mut reader = JsonReader::new(input);
	let mut cells = Vec::new();
	let parsed = reader.parse_object(|key, r| match key {
		"hull" => r.parse_object(|hkey, hr| match hkey {
			"cells" => {
				cells = hr.parse_array(JsonReader::parse_i32_pair)?;
				Ok(())
			}
			_ => hr.skip_value(),
		}),
		_ => r.skip_value(),
	});

	if parsed.is_ok() {
		HullShape::from_cells(cells)
	} else {
		HullShape::default()
	}
}

pub fn write_loft_file(path: &Path, ship: &ShipDocument) -> Result<String, String> {
	let content = match &ship.source {
		Some(existing) => existing.clone(),
		None => serialize_loft(ship),
	};
	fs::write(path, &content).map_err(|err| format!("Failed to write {path:?}: {err}"))?;
	Ok(content)
}

pub fn serialize_loft(ship: &ShipDocument) -> String {
	let mut out = String::from("{\n\t\"version\": 1,\n");

	out.push_str("\t\"hull\": {\n\t\t\"cells\": [");
	for (i, [cx, cy]) in ship.hull.iter().enumerate() {
		if i > 0 {
			out.push_str(", ");
		}
		out.push_str(&format!("[{cx}, {cy}]"));
	}
	let svg_path = json::escape_string(&ship.hull.to_svg_path());
	out.push_str(&format!("],\n\t\t\"svg_path\": \"{svg_path}\"\n\t}},\n"));

	out.push_str("\t\"root\": ");
	serialize_part_node(&ship.root, 1, &mut out);
	out.push_str("\n}\n");
	out
}

fn serialize_part_node(node: &PartNode, indent: usize, out: &mut String) {
	let pad = "\t".repeat(indent);
	let inner = "\t".repeat(indent + 1);
	let kind = json::escape_string(node.kind.as_str());
	let name = json::escape_string(&node.meta.name);
	let depth = node.meta.depth;
	let c = node.meta.color;

	out.push_str(&format!(
		"{{\n{inner}\"kind\": \"{kind}\",\n{inner}\"name\": \"{name}\",\n{inner}\"depth\": {depth},\n{inner}\"color\": [{}, {}, {}],\n",
		c.r(),
		c.g(),
		c.b()
	));

	if !node.meta.extra.is_empty() {
		out.push_str(&format!("{inner}\"extra\": {{\n"));
		let extra_pad = "\t".repeat(indent + 2);
		for (i, (k, v)) in node.meta.extra.iter().enumerate() {
			let comma = if i + 1 < node.meta.extra.len() { "," } else { "" };
			out.push_str(&format!(
				"{extra_pad}\"{}\": \"{}\"{comma}\n",
				json::escape_string(k),
				json::escape_string(v)
			));
		}
		out.push_str(&format!("{inner}}},\n"));
	}

	if node.children.is_empty() {
		out.push_str(&format!("{inner}\"children\": []\n{pad}}}"));
	} else {
		out.push_str(&format!("{inner}\"children\": [\n"));
		let child_pad = "\t".repeat(indent + 2);
		for (i, child) in node.children.iter().enumerate() {
			let comma = if i + 1 < node.children.len() { "," } else { "" };
			out.push_str(&child_pad);
			serialize_part_node(child, indent + 2, out);
			out.push_str(&format!("{comma}\n"));
		}
		out.push_str(&format!("{inner}]\n{pad}}}"));
	}
}
