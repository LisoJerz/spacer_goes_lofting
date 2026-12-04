use crate::ship::{BodyKind, PartNode, ShipBody, ShipDocument};
use crate::storage::json::{self, JsonReader};
use std::fs;
use std::path::{Path, PathBuf};

pub struct LoftFile {
	pub path: PathBuf,
	pub content: String,
	pub body: ShipBody,
}

pub fn read_loft_file(path: PathBuf) -> Result<LoftFile, String> {
	let content = fs::read_to_string(&path)
		.map_err(|err| format!("Failed to read {path:?}: {err}"))?;
	let body = parse_loft_body(&content);
	Ok(LoftFile {
		path,
		content,
		body,
	})
}

pub fn try_read_loft_source(path: &Path) -> Option<(String, ShipBody)> {
	let content = fs::read_to_string(path).ok()?;
	let body = parse_loft_body(&content);
	Some((content, body))
}

pub fn parse_loft_body(input: &str) -> ShipBody {
	if input.trim().is_empty() {
		return ShipBody::default();
	}

	let mut reader = JsonReader::new(input);
	let mut hull_cells = Vec::new();
	let mut bay_cells = Vec::new();

	let parsed = reader.parse_object(|key, r| match key {
		"hull" => parse_cell_layer(r, &mut hull_cells),
		"bay" => parse_cell_layer(r, &mut bay_cells),
		_ => r.skip_value(),
	});

	if parsed.is_ok() {
		ShipBody::from_layers(hull_cells, bay_cells)
	} else {
		ShipBody::default()
	}
}

fn parse_cell_layer(reader: &mut JsonReader<'_>, out_cells: &mut Vec<[i32; 2]>) -> Result<(), String> {
	reader.parse_object(|key, r| match key {
		"cells" => {
			*out_cells = r.parse_array(JsonReader::parse_i32_pair)?;
			Ok(())
		}
		_ => r.skip_value(),
	})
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

	serialize_body_layer(&mut out, "hull", &ship.body, BodyKind::Hull);
	serialize_body_layer(&mut out, "bay", &ship.body, BodyKind::Bay);

	out.push_str("\t\"root\": ");
	serialize_part_node(&ship.root, 1, &mut out);
	out.push_str("\n}\n");
	out
}

fn serialize_body_layer(out: &mut String, field: &str, body: &ShipBody, kind: BodyKind) {
	out.push_str(&format!("\t\"{field}\": {{\n\t\t\"cells\": ["));
	for (i, [cx, cy]) in body.cells_of(kind).enumerate() {
		if i > 0 {
			out.push_str(", ");
		}
		out.push_str(&format!("[{cx}, {cy}]"));
	}
	let svg_path = json::escape_string(&body.to_svg_path(kind));
	out.push_str(&format!("],\n\t\t\"svg_path\": \"{svg_path}\"\n\t}},\n"));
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
