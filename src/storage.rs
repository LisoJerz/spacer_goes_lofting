pub mod dialogs;
mod json;

use crate::ship::ShipDocument;
use crate::storage::json::JsonReader;
use std::fs;
use std::path::{Path, PathBuf};

pub const PROJECT_EXT: &str = "sgl";
pub const LOFT_EXT: &str = "loft";

pub struct LoftFile {
	pub path: PathBuf,
	pub content: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProjectShipEntry {
	pub name: String,
	pub path: Option<PathBuf>,
	pub grid_pos: [f32; 2],
}

#[derive(Debug, Clone)]
pub struct ProjectFile {
	pub path: PathBuf,
	pub ships: Vec<ProjectShipEntry>,
}

pub enum OpenedFile {
	Loft(LoftFile),
	Project(ProjectFile),
}

pub fn load_file(path: PathBuf) -> Result<OpenedFile, String> {
	let is_project = path
		.extension()
		.and_then(|e| e.to_str())
		.is_some_and(|e| e.eq_ignore_ascii_case(PROJECT_EXT));

	if is_project {
		read_project_file(path).map(OpenedFile::Project)
	} else {
		read_loft_file(path).map(OpenedFile::Loft)
	}
}

pub fn read_loft_file(path: PathBuf) -> Result<LoftFile, String> {
	let content = fs::read_to_string(&path)
		.map_err(|err| format!("Failed to read {path:?}: {err}"))?;
	Ok(LoftFile { path, content })
}

pub fn read_project_file(path: PathBuf) -> Result<ProjectFile, String> {
	let content = fs::read_to_string(&path)
		.map_err(|err| format!("Failed to read {path:?}: {err}"))?;
	let ships = parse_project_json(&content)?;
	Ok(ProjectFile { path, ships })
}

pub fn write_project_file(path: &Path, ships: &[ShipDocument]) -> Result<(), String> {
	let content = serialize_project(ships);
	fs::write(path, content).map_err(|err| format!("Failed to write {path:?}: {err}"))
}

pub fn serialize_project(ships: &[ShipDocument]) -> String {
	let mut out = String::from("{\n\t\"version\": 1,\n\t\"ships\": [\n");
	for (i, ship) in ships.iter().enumerate() {
		let path_field = match &ship.path {
			Some(p) => format!("\"{}\"", json::escape_string(&p.to_string_lossy())),
			None => "null".to_owned(),
		};
		let comma = if i + 1 < ships.len() { "," } else { "" };
		let name = json::escape_string(&ship.name);
		let [gx, gy] = ship.grid_pos;

		out.push_str(&format!(
			"\t\t{{\n\t\t\t\"name\": \"{name}\",\n\t\t\t\"path\": {path_field},\n\t\t\t\"grid_pos\": [{gx}, {gy}]\n\t\t}}{comma}\n"
		));
	}
	out.push_str("\t]\n}\n");
	out
}

pub fn parse_project_json(input: &str) -> Result<Vec<ProjectShipEntry>, String> {
	let mut reader = JsonReader::new(input);
	let mut ships = None;

	reader.parse_object(|key, r| match key {
		"ships" => {
			ships = Some(r.parse_array(parse_ship_entry)?);
			Ok(())
		}
		_ => r.skip_value(),
	})?;
	reader.expect_eof()?;

	ships.ok_or_else(|| "Missing \"ships\" field in project file".to_owned())
}

fn parse_ship_entry(reader: &mut JsonReader<'_>) -> Result<ProjectShipEntry, String> {
	let mut name = None;
	let mut path = None;
	let mut grid_pos = None;

	reader.parse_object(|key, r| {
		match key {
			"name" => name = Some(r.parse_string()?),
			"path" => path = r.parse_nullable_string()?.map(PathBuf::from),
			"grid_pos" => grid_pos = Some(r.parse_f32_pair()?),
			_ => r.skip_value()?,
		}
		Ok(())
	})?;

	Ok(ProjectShipEntry {
		name: name.ok_or_else(|| "Missing \"name\" field in ship entry".to_owned())?,
		path,
		grid_pos: grid_pos.unwrap_or([0.0, 0.0]),
	})
}
