use crate::assets::AppTextures;
use crate::ship::{zone, BodyKind, ShipBody, ShipDocument};
use crate::storage::{self, OpenedFile, ProjectFile};
use crate::theme;
use crate::ui::canvas::CanvasState;
use crate::ui::{self, ActiveTool, AppAction, UiView};
use eframe::egui;
use std::path::PathBuf;

pub struct SpacerGoesLoftingApp {
	theme_color: egui::Color32,
	textures: Option<AppTextures>,
	open_ships: Vec<ShipDocument>,
	current_project: Option<PathBuf>,
	next_ship_id: usize,
	active_tool: ActiveTool,
	canvas: CanvasState,
}

impl Default for SpacerGoesLoftingApp {
	fn default() -> Self {
		Self {
			theme_color: theme::DEFAULT_THEME_COLOR,
			textures: None,
			open_ships: Vec::new(),
			current_project: None,
			next_ship_id: 1,
			active_tool: ActiveTool::None,
			canvas: CanvasState::new(),
		}
	}
}

impl SpacerGoesLoftingApp {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn add_new_ship(&mut self) {
		let idx = self.open_ships.len();
		let grid_pos = zone::find_spawn_grid_pos(&self.open_ships);
		let doc = ShipDocument::new_empty(self.next_ship_id, idx, grid_pos);
		self.next_ship_id += 1;
		self.open_ships.push(doc);
	}

	pub fn add_loaded_ship(&mut self, file: storage::LoftFile) {
		let idx = self.open_ships.len();
		let grid_pos = zone::find_spawn_grid_pos(&self.open_ships);
		let doc = ShipDocument::from_loft(file.path, file.content, file.body, idx, grid_pos);
		self.open_ships.push(doc);
	}

	pub fn move_ship(&mut self, index: usize, desired_pos: [f32; 2]) {
		if index >= self.open_ships.len() {
			return;
		}
		let resolved = zone::closest_free_grid_pos(&self.open_ships, index, desired_pos);
		self.open_ships[index].grid_pos = resolved;
	}

	pub fn set_body_cell(&mut self, ship_index: usize, cell: [i32; 2], kind: Option<BodyKind>) {
		if let Some(ship) = self.open_ships.get_mut(ship_index) {
			ship.set_body_cell(cell, kind);
		}
	}

	fn toggle_tool(&mut self, tool: ActiveTool) {
		self.active_tool = if self.active_tool == tool {
			ActiveTool::None
		} else {
			tool
		};
	}

	pub fn open_path(&mut self, path: PathBuf) -> Result<(), String> {
		match storage::load_file(path)? {
			OpenedFile::Loft(file) => {
				println!(
					"Loaded ship: {:?} ({} bytes)",
					file.path,
					file.content.len()
				);
				self.add_loaded_ship(file);
				Ok(())
			}
			OpenedFile::Project(project) => {
				self.switch_to_project(project)?;
				println!("Switched to project: {:?}", self.current_project);
				Ok(())
			}
		}
	}

	pub fn switch_to_project(&mut self, project: ProjectFile) -> Result<(), String> {
		if let Some(prev_path) = &self.current_project
			&& prev_path != &project.path
		{
			storage::write_project_file(prev_path, &self.open_ships)?;
		}

		let mut loaded: Vec<ShipDocument> = Vec::with_capacity(project.ships.len());
		for (i, entry) in project.ships.into_iter().enumerate() {
			let desired = entry.grid_pos;
			let (source, body) = match entry.path.as_deref().and_then(storage::try_read_loft_source)
			{
				Some((src, b)) => (Some(src), b),
				None => (None, ShipBody::default()),
			};
			let doc =
				ShipDocument::from_project_entry(entry.name, entry.path, i, desired, source, body);
			let idx = loaded.len();
			loaded.push(doc);
			if !zone::is_zone_free(&loaded, Some(idx), loaded[idx].grid_pos) {
				let resolved = zone::closest_free_grid_pos(&loaded, idx, desired);
				loaded[idx].grid_pos = resolved;
			}
		}
		self.open_ships = loaded;
		self.canvas.active_drag = None;

		let max_id = self
			.open_ships
			.iter()
			.filter_map(ShipDocument::generated_id)
			.max()
			.unwrap_or(0);
		self.next_ship_id = max_id + 1;

		self.current_project = Some(project.path);
		Ok(())
	}

	pub fn save_project_to(&mut self, path: PathBuf) -> Result<(), String> {
		storage::write_project_file(&path, &self.open_ships)?;
		println!("Saved project: {path:?}");
		self.current_project = Some(path);
		Ok(())
	}

	pub fn save_ship(&mut self, index: usize) -> Result<(), String> {
		let Some(ship) = self.open_ships.get(index) else {
			return Ok(());
		};

		let target_path = match &ship.path {
			Some(path) if path.exists() => path.clone(),
			_ => match storage::dialogs::pick_loft_save_path(&ship.name) {
				Some(path) => path,
				None => return Ok(()),
			},
		};

		let written = storage::write_loft_file(&target_path, ship)?;
		if let Some(ship_mut) = self.open_ships.get_mut(index) {
			ship_mut.mark_saved(target_path.clone(), written);
		}

		println!("Saved ship: {target_path:?}");
		Ok(())
	}

	fn status_text(&self) -> Option<String> {
		let proj_name = self
			.current_project
			.as_ref()
			.and_then(|p| p.file_name())
			.and_then(|n| n.to_str());

		match (proj_name, self.open_ships.len()) {
			(Some(proj), 0) => Some(format!("[{proj}]")),
			(Some(proj), n) => Some(format!("[{proj} | Ships: {n}]")),
			(None, 0) => None,
			(None, 1) => Some(format!("[{}]", self.open_ships[0].display_name())),
			(None, n) => Some(format!("[Open: {n}]")),
		}
	}

	fn handle_action(&mut self, action: AppAction) {
		let result = match action {
			AppAction::NewShip => {
				self.add_new_ship();
				Ok(())
			}
			AppAction::OpenFile => match storage::dialogs::pick_file_to_open() {
				Some(path) => self.open_path(path),
				None => Ok(()),
			},
			AppAction::SaveProject => match storage::dialogs::pick_project_save_path() {
				Some(path) => self.save_project_to(path),
				None => Ok(()),
			},
			AppAction::BodyHull => {
				self.toggle_tool(ActiveTool::Hull);
				Ok(())
			}
			AppAction::BodyBay => {
				self.toggle_tool(ActiveTool::Bay);
				Ok(())
			}
			AppAction::CancelTool => {
				self.active_tool = ActiveTool::None;
				Ok(())
			}
			AppAction::SaveShip(index) => self.save_ship(index),
			AppAction::MoveShip { index, grid_pos } => {
				self.move_ship(index, grid_pos);
				Ok(())
			}
			AppAction::SetBodyCell {
				ship_index,
				cell,
				kind,
			} => {
				self.set_body_cell(ship_index, cell, kind);
				Ok(())
			}
			AppAction::SaveFleet | AppAction::BodyFrame => Ok(()),
		};

		if let Err(err) = result {
			eprintln!("{err}");
		}
	}
}

impl eframe::App for SpacerGoesLoftingApp {
	fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
		let status_text = self.status_text();
		let textures = self
			.textures
			.get_or_insert_with(|| AppTextures::load(ui.ctx()));
		textures.cursors.ensure_scale(ui.ctx().pixels_per_point());

		let view = UiView {
			theme_color: self.theme_color,
			status_text: status_text.as_deref(),
			active_tool: self.active_tool,
			ships: &self.open_ships,
			textures,
		};

		if let Some(action) = ui::draw(view, &mut self.canvas, ui) {
			self.handle_action(action);
		}
	}
}
