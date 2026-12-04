pub mod body;
pub mod part;
pub mod zone;

pub use crate::ship::body::{BodyKind, ShipBody};
pub use crate::ship::part::PartNode;

use crate::theme;
use std::path::PathBuf;

const DEFAULT_NAME_PREFIX: &str = "ship_";
const DEFAULT_NAME_SUFFIX: &str = ".loft";

#[derive(Debug, Clone)]
pub struct ShipDocument {
	pub name: String,
	pub path: Option<PathBuf>,
	pub grid_pos: [f32; 2],
	pub source: Option<String>,
	pub is_saved: bool,
	pub body: ShipBody,
	pub root: PartNode,
}

impl ShipDocument {
	pub fn new(
		name: String,
		path: Option<PathBuf>,
		color_index: usize,
		grid_pos: [f32; 2],
		source: Option<String>,
		is_saved: bool,
		body: ShipBody,
	) -> Self {
		let color = theme::ship_color(color_index);
		Self {
			name,
			path,
			grid_pos: zone::snap_to_grid(grid_pos),
			source,
			is_saved,
			body,
			root: PartNode::new_cockpit(color),
		}
	}

	pub fn new_empty(id: usize, color_index: usize, grid_pos: [f32; 2]) -> Self {
		Self::new(
			Self::default_name(id),
			None,
			color_index,
			grid_pos,
			None,
			false,
			ShipBody::default(),
		)
	}

	pub fn from_loft(
		path: PathBuf,
		content: String,
		body: ShipBody,
		color_index: usize,
		grid_pos: [f32; 2],
	) -> Self {
		let name = path
			.file_name()
			.and_then(|n| n.to_str())
			.unwrap_or("unknown.loft")
			.to_owned();

		Self::new(
			name,
			Some(path),
			color_index,
			grid_pos,
			Some(content),
			true,
			body,
		)
	}

	pub fn from_project_entry(
		name: String,
		path: Option<PathBuf>,
		color_index: usize,
		grid_pos: [f32; 2],
		source: Option<String>,
		body: ShipBody,
	) -> Self {
		let is_saved = path.is_some() && source.is_some();
		Self::new(name, path, color_index, grid_pos, source, is_saved, body)
	}

	pub fn set_body_cell(&mut self, cell: [i32; 2], kind: Option<BodyKind>) -> bool {
		if !zone::is_editable_cell(cell) {
			return false;
		}
		let changed = self.body.set(cell, kind);
		if changed {
			self.is_saved = false;
			self.source = None;
		}
		changed
	}

	pub fn mark_saved(&mut self, path: PathBuf, content: String) {
		if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
			self.name = file_name.to_owned();
		}
		self.path = Some(path);
		self.source = Some(content);
		self.is_saved = true;
	}

	pub fn stem_name(&self) -> &str {
		let bytes = self.name.as_bytes();
		let suffix = DEFAULT_NAME_SUFFIX.as_bytes();
		if bytes.len() > suffix.len()
			&& bytes[bytes.len() - suffix.len()..].eq_ignore_ascii_case(suffix)
		{
			&self.name[..bytes.len() - suffix.len()]
		} else {
			&self.name
		}
	}

	pub fn display_name(&self) -> String {
		if self.is_saved {
			self.name.clone()
		} else {
			format!("{}*", self.stem_name())
		}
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
