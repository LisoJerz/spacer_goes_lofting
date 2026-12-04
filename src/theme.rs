use eframe::egui;
use std::sync::Arc;

pub const APP_TITLE: &str = "SPACER GOES LOFTING";

const SPACERS_FONT_KEY: &str = "spacers_visual";
const SPACERS_FAMILY_NAME: &str = "SpacersVisual";

pub const TITLE_BAR_HEIGHT: f32 = 32.0;
pub const WINDOW_BUTTON_WIDTH: f32 = 46.0;
pub const WINDOW_RESIZE_BORDER: f32 = 6.0;
pub const RIBBON_HEIGHT: f32 = 96.0;
pub const GRID_SIZE: f32 = 32.0;

pub const DEFAULT_THEME_COLOR: egui::Color32 = egui::Color32::from_rgb(83, 120, 147);
pub const CANVAS_BG: egui::Color32 = egui::Color32::from_rgb(20, 22, 26);
pub const GRID_DOT: egui::Color32 = egui::Color32::from_rgb(65, 72, 84);
pub const ORIGIN_DOT: egui::Color32 = egui::Color32::from_rgb(108, 144, 172);
pub const SHIP_LABEL_TEXT: egui::Color32 = egui::Color32::from_rgb(220, 225, 232);
pub const ZONE_RIBBON_BG: egui::Color32 = egui::Color32::from_rgba_premultiplied(28, 32, 40, 240);
pub const ZONE_SAVE_BG: egui::Color32 = egui::Color32::from_rgb(56, 78, 96);
pub const ZONE_SAVE_HOVER: egui::Color32 = egui::Color32::from_rgb(83, 120, 147);
pub const RIBBON_BTN_ACTIVE_BG: egui::Color32 = egui::Color32::from_rgb(20, 22, 26);
pub const CLOSE_BUTTON_HOVER: egui::Color32 = egui::Color32::from_rgb(232, 17, 35);

const SHIP_COLORS: [egui::Color32; 6] = [
	egui::Color32::from_rgb(235, 111, 146),
	egui::Color32::from_rgb(156, 207, 216),
	egui::Color32::from_rgb(246, 193, 119),
	egui::Color32::from_rgb(166, 209, 137),
	egui::Color32::from_rgb(196, 167, 231),
	egui::Color32::from_rgb(234, 154, 151),
];

pub fn ship_color(index: usize) -> egui::Color32 {
	SHIP_COLORS[index % SHIP_COLORS.len()]
}

pub fn scale_color_brightness(color: egui::Color32, factor: f32) -> egui::Color32 {
	let scale = |channel: u8| ((channel as f32)*factor).round().clamp(0.0, 255.0) as u8;
	egui::Color32::from_rgb(scale(color.r()), scale(color.g()), scale(color.b()))
}

pub fn spacers_font(size: f32) -> egui::FontId {
	egui::FontId::new(size, egui::FontFamily::Name(SPACERS_FAMILY_NAME.into()))
}

pub fn setup_fonts(ctx: &egui::Context) {
	let mut fonts = egui::FontDefinitions::default();

	let mut font_data = egui::FontData::from_static(include_bytes!("../fonts/SpacersVisual.ttf"));
	font_data.tweak.y_offset_factor = 0.15;

	fonts
		.font_data
		.insert(SPACERS_FONT_KEY.to_owned(), Arc::new(font_data));

	fonts.families.insert(
		egui::FontFamily::Name(SPACERS_FAMILY_NAME.into()),
		vec![SPACERS_FONT_KEY.to_owned()],
	);

	ctx.set_fonts(fonts);

	ctx.all_styles_mut(|style| {
		style
			.text_styles
			.insert(egui::TextStyle::Button, spacers_font(24.0));
		style.visuals.interact_cursor = Some(egui::CursorIcon::PointingHand);
		style.interaction.selectable_labels = false;
	});
}
