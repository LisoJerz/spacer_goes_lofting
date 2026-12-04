use crate::theme;
use crate::ui::{ActiveTool, AppAction};
use eframe::egui;

const BUTTON_SIZE: [f32; 2] = [96.0, 64.0];
const BUTTON_GAP: f32 = 6.0;
const SECTION_PADDING: f32 = 6.0;
const SECTION_CONTENT_HEIGHT: f32 = 76.0;
const SECTION_LABEL_HEIGHT: f32 = 20.0;
const SEPARATOR_WIDTH: f32 = 1.0;

const FILE_BUTTONS: [(&str, AppAction); 4] = [
	("NEW", AppAction::NewShip),
	("OPEN", AppAction::OpenFile),
	("SAVE\n.SGL", AppAction::SaveProject),
	("SAVE\nFLEET", AppAction::SaveFleet),
];

const BODY_BUTTONS: [(&str, AppAction); 3] = [
	("HULL", AppAction::BodyHull),
	("FRAME", AppAction::BodyFrame),
	("BAY", AppAction::BodyBay),
];

pub fn draw_ribbon(
	ui: &mut egui::Ui,
	bg_color: egui::Color32,
	active_tool: ActiveTool,
) -> Option<AppAction> {
	let full_width = ui.available_width();
	let (strip_rect, _) = ui.allocate_exact_size(
		egui::vec2(full_width, theme::RIBBON_HEIGHT),
		egui::Sense::hover(),
	);
	ui.painter().rect_filled(strip_rect, 0.0, theme::CANVAS_BG);

	let margin = if is_fullscreen_or_maximized(ui) {
		0.0
	} else {
		1.0_f32.min(strip_rect.width()*0.5)
	};
	let toolbar_rect = strip_rect.shrink2(egui::vec2(margin, 0.0));

	ui.painter().rect_filled(
		toolbar_rect,
		egui::CornerRadius {
			nw: 0,
			ne: 0,
			sw: 7,
			se: 7,
		},
		bg_color,
	);

	let min_content_width =
		section_width(FILE_BUTTONS.len()) + SEPARATOR_WIDTH + section_width(BODY_BUTTONS.len());
	let layout_rect = egui::Rect::from_min_size(
		toolbar_rect.min,
		egui::vec2(
			toolbar_rect.width().max(min_content_width),
			toolbar_rect.height(),
		),
	);

	let mut triggered_action = None;

	ui.scope_builder(
		egui::UiBuilder::new()
			.max_rect(layout_rect)
			.layout(egui::Layout::left_to_right(egui::Align::Min)),
		|ui| {
			ui.set_clip_rect(toolbar_rect.intersect(ui.clip_rect()));
			ui.set_min_height(theme::RIBBON_HEIGHT);

			let file_action = draw_action_section(ui, "File", &FILE_BUTTONS, active_tool);
			ui.add(egui::Separator::default().spacing(SEPARATOR_WIDTH));
			let body_action = draw_action_section(ui, "Body", &BODY_BUTTONS, active_tool);

			triggered_action = file_action.or(body_action);
		},
	);

	triggered_action
}

fn is_button_active(btn_action: AppAction, active_tool: ActiveTool) -> bool {
	matches!(
		(btn_action, active_tool),
		(AppAction::BodyHull, ActiveTool::Hull) | (AppAction::BodyBay, ActiveTool::Bay)
	)
}

fn draw_action_section(
	ui: &mut egui::Ui,
	name: &str,
	buttons: &[(&str, AppAction)],
	active_tool: ActiveTool,
) -> Option<AppAction> {
	let mut action = None;

	draw_section(ui, name, section_width(buttons.len()), |ui| {
		for (i, &(label, btn_action)) in buttons.iter().enumerate() {
			if i > 0 {
				ui.add_space(BUTTON_GAP);
			}
			let active = is_button_active(btn_action, active_tool);
			if ribbon_button(ui, BUTTON_SIZE, label, active).clicked() {
				action = Some(btn_action);
			}
		}
	});

	action
}

fn draw_section(
	ui: &mut egui::Ui,
	name: &str,
	width: f32,
	add_contents: impl FnOnce(&mut egui::Ui),
) {
	ui.vertical(|ui| {
		ui.set_min_width(width);
		ui.set_max_width(width);

		ui.allocate_ui_with_layout(
			egui::vec2(width, SECTION_CONTENT_HEIGHT),
			egui::Layout::left_to_right(egui::Align::Center),
			|ui| {
				ui.set_min_size(egui::vec2(width, SECTION_CONTENT_HEIGHT));
				ui.add_space(SECTION_PADDING);
				add_contents(ui);
			},
		);

		ui.allocate_ui_with_layout(
			egui::vec2(width, SECTION_LABEL_HEIGHT),
			egui::Layout::centered_and_justified(egui::Direction::TopDown),
			|ui| {
				ui.set_min_size(egui::vec2(width, SECTION_LABEL_HEIGHT));
				ui.label(
					egui::RichText::new(name)
						.size(12.0)
						.color(egui::Color32::LIGHT_GRAY),
				);
			},
		);
	});
}

fn ribbon_button(
	ui: &mut egui::Ui,
	size: [f32; 2],
	label: &str,
	is_active: bool,
) -> egui::Response {
	let mut button = egui::Button::new("");
	if is_active {
		button = button
			.fill(theme::RIBBON_BTN_ACTIVE_BG)
			.stroke(egui::Stroke::new(1.5, egui::Color32::WHITE));
	} else {
		button = button.stroke(egui::Stroke::NONE);
	}

	let response = ui.add_sized(size, button);
	if response.hovered() {
		ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
	}

	if ui.is_rect_visible(response.rect) {
		let text_color = if is_active {
			egui::Color32::WHITE
		} else {
			ui.style().interact(&response).text_color()
		};
		let font_id = theme::spacers_font(20.0);

		let galleys: Vec<_> = label
			.lines()
			.map(|line| {
				ui.painter()
					.layout_no_wrap(line.to_owned(), font_id.clone(), text_color)
			})
			.collect();

		let line_gap = 6.0;
		let total_height: f32 = galleys
			.iter()
			.map(|g| g.mesh_bounds.height().max(0.0))
			.sum::<f32>()
			+ line_gap*(galleys.len().saturating_sub(1) as f32);

		let mut cursor_y = response.rect.center().y - total_height*0.5;

		for galley in galleys {
			let bounds = galley.mesh_bounds;
			if bounds.width() > 0.0 && bounds.height() > 0.0 {
				let target_center = egui::pos2(
					response.rect.center().x,
					cursor_y + bounds.height()*0.5,
				);
				let pos = target_center - bounds.center().to_vec2();
				ui.painter().galley(pos, galley, text_color);
				cursor_y += bounds.height() + line_gap;
			}
		}
	}

	response
}

const fn section_width(buttons: usize) -> f32 {
	let gaps = buttons.saturating_sub(1);
	SECTION_PADDING*2.0 + (buttons as f32)*BUTTON_SIZE[0] + (gaps as f32)*BUTTON_GAP
}

fn is_fullscreen_or_maximized(ui: &egui::Ui) -> bool {
	ui.input(|i| {
		let vp = i.viewport();
		vp.maximized.unwrap_or(false) || vp.fullscreen.unwrap_or(false)
	})
}
