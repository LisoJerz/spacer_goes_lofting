use eframe::egui;
use std::collections::BTreeMap;

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub enum PartKind {
	Cockpit,
	Hull,
	Engine,
	Module(String),
}

impl PartKind {
	pub fn as_str(&self) -> &str {
		match self {
			Self::Cockpit => "Cockpit",
			Self::Hull => "Hull",
			Self::Engine => "Engine",
			Self::Module(kind) => kind.as_str(),
		}
	}
}

#[derive(Debug, Clone)]
pub struct PartMetadata {
	pub name: String,
	pub depth: f32,
	pub color: egui::Color32,
	pub extra: BTreeMap<String, String>,
}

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
