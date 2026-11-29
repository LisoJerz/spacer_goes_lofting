use crate::assets::AppTextures;
use crate::theme;
use eframe::egui;

pub fn draw_title_bar(
	ui: &mut egui::Ui,
	window_rect: egui::Rect,
	bg_color: egui::Color32,
	textures: &AppTextures,
	status_text: Option<&str>,
) {
	let is_maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
	let on_resize_border = !is_maximized
		&& ui
			.input(|i| i.pointer.hover_pos())
			.is_some_and(|pos| resize_hit_test(window_rect, pos).is_some());

	egui::Frame::NONE.fill(bg_color).show(ui, |ui| {
		let buttons_width = theme::WINDOW_BUTTON_WIDTH*3.0;

		ui.allocate_ui_with_layout(
			egui::vec2(ui.available_width(), theme::TITLE_BAR_HEIGHT),
			egui::Layout::left_to_right(egui::Align::Center),
			|ui| {
				let drag_width = (ui.available_width() - buttons_width).max(0.0);
				let (drag_rect, _) = ui.allocate_exact_size(
					egui::vec2(drag_width, theme::TITLE_BAR_HEIGHT),
					egui::Sense::hover(),
				);

				let border_inset = if is_maximized {
					0.0
				} else {
					theme::WINDOW_RESIZE_BORDER
				};
				let drag_hit_rect = egui::Rect::from_min_max(
					egui::pos2(
						(drag_rect.min.x + border_inset).min(drag_rect.max.x),
						(drag_rect.min.y + border_inset).min(drag_rect.max.y),
					),
					drag_rect.max,
				);
				let response = ui.interact(
					drag_hit_rect,
					ui.scope_id().with("title_bar_drag"),
					egui::Sense::click_and_drag(),
				);

				let buttons_rect = egui::Rect::from_min_size(
					egui::pos2(drag_rect.max.x, drag_rect.min.y),
					egui::vec2(buttons_width, theme::TITLE_BAR_HEIGHT),
				);

				draw_title_content(ui, drag_rect, &textures.app_icon, status_text);

				if !on_resize_border && response.drag_started_by(egui::PointerButton::Primary) {
					ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
				}

				if !on_resize_border && response.double_clicked() {
					ui.ctx()
						.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_maximized));
				}

				draw_window_buttons(ui, buttons_rect, textures, is_maximized, !on_resize_border);
			},
		);

		ui.separator();
	});
}

fn draw_title_content(
	ui: &mut egui::Ui,
	rect: egui::Rect,
	app_icon: &egui::TextureHandle,
	status_text: Option<&str>,
) {
	ui.scope_builder(
		egui::UiBuilder::new()
			.max_rect(rect)
			.layout(egui::Layout::left_to_right(egui::Align::Center)),
		|ui| {
			ui.set_clip_rect(rect.intersect(ui.clip_rect()));
			ui.style_mut().interaction.selectable_labels = false;

			ui.add_space(6.0);
			ui.add(egui::Image::new(app_icon).fit_to_exact_size(egui::vec2(24.0, 24.0)));
			ui.add_space(8.0);
			ui.label(
				egui::RichText::new(theme::APP_TITLE)
					.font(theme::spacers_font(24.0))
					.color(egui::Color32::LIGHT_GRAY),
			);

			if let Some(status) = status_text {
				ui.add_space(10.0);
				ui.label(
					egui::RichText::new(status)
						.size(12.0)
						.color(egui::Color32::LIGHT_GRAY),
				);
			}
		},
	);
}

fn draw_window_buttons(
	ui: &mut egui::Ui,
	rect: egui::Rect,
	textures: &AppTextures,
	is_maximized: bool,
	interactive: bool,
) {
	ui.scope_builder(
		egui::UiBuilder::new()
			.max_rect(rect)
			.layout(egui::Layout::left_to_right(egui::Align::Center)),
		|ui| {
			ui.spacing_mut().item_spacing.x = 0.0;

			if window_control_button(ui, &textures.minimize, false, interactive).clicked()
				&& interactive
			{
				ui.ctx()
					.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
			}

			let max_tex = if is_maximized {
				&textures.restore
			} else {
				&textures.maximize
			};
			if window_control_button(ui, max_tex, false, interactive).clicked() && interactive {
				ui.ctx()
					.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_maximized));
			}

			if window_control_button(ui, &textures.close, true, interactive).clicked()
				&& interactive
			{
				ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
			}
		},
	);
}

fn window_control_button(
	ui: &mut egui::Ui,
	texture: &egui::TextureHandle,
	is_close: bool,
	interactive: bool,
) -> egui::Response {
	let button_size = egui::vec2(theme::WINDOW_BUTTON_WIDTH, theme::TITLE_BAR_HEIGHT);
	let sense = if interactive {
		egui::Sense::click()
	} else {
		egui::Sense::hover()
	};
	let (rect, response) = ui.allocate_exact_size(button_size, sense);

	let bg_color = if interactive && response.hovered() {
		ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
		if is_close {
			theme::CLOSE_BUTTON_HOVER
		} else {
			egui::Color32::from_white_alpha(20)
		}
	} else {
		egui::Color32::TRANSPARENT
	};

	if ui.is_rect_visible(rect) {
		ui.painter().rect_filled(rect, 7.0, bg_color);

		let icon_rect = egui::Rect::from_center_size(rect.center(), egui::vec2(18.0, 18.0));
		ui.painter().image(
			texture.id(),
			icon_rect,
			egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
			egui::Color32::WHITE,
		);
	}

	response
}

pub fn handle_window_resize(ui: &egui::Ui, window_rect: egui::Rect) {
	if ui.input(|i| i.viewport().maximized.unwrap_or(false)) {
		return;
	}

	let (hover_pos, primary_pressed, any_down) = ui.input(|i| {
		(
			i.pointer.hover_pos(),
			i.pointer.primary_pressed(),
			i.pointer.any_down(),
		)
	});

	if any_down && !primary_pressed {
		return;
	}

	let Some(pos) = hover_pos else {
		return;
	};

	let Some((dir, cursor)) = resize_hit_test(window_rect, pos) else {
		return;
	};

	ui.ctx().set_cursor_icon(cursor);

	if primary_pressed {
		ui.ctx()
			.send_viewport_cmd(egui::ViewportCommand::BeginResize(dir));
	}
}

fn resize_hit_test(
	rect: egui::Rect,
	pos: egui::Pos2,
) -> Option<(egui::ResizeDirection, egui::CursorIcon)> {
	let border = theme::WINDOW_RESIZE_BORDER;
	let left = pos.x <= rect.left() + border;
	let right = pos.x >= rect.right() - border;
	let top = pos.y <= rect.top() + border;
	let bottom = pos.y >= rect.bottom() - border;

	match (left, right, top, bottom) {
		(true, _, true, _) => Some((egui::ResizeDirection::NorthWest, egui::CursorIcon::ResizeNwSe)),
		(_, true, true, _) => Some((egui::ResizeDirection::NorthEast, egui::CursorIcon::ResizeNeSw)),
		(true, _, _, true) => Some((egui::ResizeDirection::SouthWest, egui::CursorIcon::ResizeNeSw)),
		(_, true, _, true) => Some((egui::ResizeDirection::SouthEast, egui::CursorIcon::ResizeNwSe)),
		(true, _, _, _) => Some((egui::ResizeDirection::West, egui::CursorIcon::ResizeHorizontal)),
		(_, true, _, _) => Some((egui::ResizeDirection::East, egui::CursorIcon::ResizeHorizontal)),
		(_, _, true, _) => Some((egui::ResizeDirection::North, egui::CursorIcon::ResizeVertical)),
		(_, _, _, true) => Some((egui::ResizeDirection::South, egui::CursorIcon::ResizeVertical)),
		_ => None,
	}
}
