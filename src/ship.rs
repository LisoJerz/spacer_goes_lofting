use crate::theme;
use eframe::egui;
use std::collections::BTreeMap;
use std::path::PathBuf;

const DEFAULT_NAME_PREFIX: &str = "ship_";
const DEFAULT_NAME_SUFFIX: &str = ".loft";

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub enum PartKind {
	Cockpit,
	Hull,
	Engine,
	Module(String),
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct PartMetadata {
	pub name: String,
	pub depth: f32,
	pub color: egui::Color32,
	pub extra: BTreeMap<String, String>,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct PartNode {
	pub kind: PartKind,
	pub meta: PartMetadata,
	pub children: Vec<PartNode>,
}

#[allow(dead_code)]
impl PartNode {
	pub fn new_cockpit(color: egui::Color32) -> Self {
		Self {
			kind: PartKind::Cockpit,
			meta: PartMetadata {
				name: "Cockpit".to_owned(),
				depth: 0.0,
				color,
				extra: BTreeMap::new(),
			},
			children: Vec::new(),
		}
	}

	pub fn attach(&mut self, child: PartNode) {
		self.children.push(child);
	}
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct ShipDocument {
	pub name: String,
	pub path: Option<PathBuf>,
	pub grid_pos: [f32; 2],
	pub source: Option<String>,
	pub root: PartNode,
}

impl ShipDocument {
	pub fn new(
		name: String,
		path: Option<PathBuf>,
		color_index: usize,
		grid_pos: [f32; 2],
		source: Option<String>,
	) -> Self {
		let color = theme::ship_color(color_index);
		Self {
			name,
			path,
			grid_pos,
			source,
			root: PartNode::new_cockpit(color),
		}
	}

	pub fn new_empty(id: usize, color_index: usize, grid_pos: [f32; 2]) -> Self {
		Self::new(Self::default_name(id), None, color_index, grid_pos, None)
	}

	pub fn from_loft(
		path: PathBuf,
		content: String,
		color_index: usize,
		grid_pos: [f32; 2],
	) -> Self {
		let name = path
			.file_name()
			.and_then(|n| n.to_str())
			.unwrap_or("unknown.loft")
			.to_owned();

		Self::new(name, Some(path), color_index, grid_pos, Some(content))
	}

	pub fn from_project_entry(
		name: String,
		path: Option<PathBuf>,
		color_index: usize,
		grid_pos: [f32; 2],
	) -> Self {
		Self::new(name, path, color_index, grid_pos, None)
	}

	pub fn default_name(id: usize) -> String {
		format!("{DEFAULT_NAME_PREFIX}{id}{DEFAULT_NAME_SUFFIX}")
	}

	pub fn generated_id(&self) -> Option<usize> {
		self.name
			.strip_prefix(DEFAULT_NAME_PREFIX)?
			.strip_suffix(DEFAULT_NAME_SUFFIX)?
			.parse::<usize>()
			.ok()
	}
}
