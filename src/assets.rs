use eframe::egui;
use resvg::{tiny_skia, usvg};
use std::sync::Arc;

const ICON_SVG: &[u8] = include_bytes!("../svg/icon.svg");
const CLOSE_SVG: &[u8] = include_bytes!("../svg/close.svg");
const MAXIMIZE_SVG: &[u8] = include_bytes!("../svg/maximize.svg");
const MINIMIZE_SVG: &[u8] = include_bytes!("../svg/minimize.svg");
const RESTORE_SVG: &[u8] = include_bytes!("../svg/restoredown.svg");
const CURSOR_DEFAULT_SVG: &[u8] = include_bytes!("../svg/cursor/default.svg");
const CURSOR_POINTER_SVG: &[u8] = include_bytes!("../svg/cursor/pointer.svg");
const CURSOR_HULL_SVG: &[u8] = include_bytes!("../svg/cursor/hull.svg");
const CURSOR_BAY_SVG: &[u8] = include_bytes!("../svg/cursor/bay.svg");

const CURSOR_BASE_WIDTH: f32 = 16.0;
const CURSOR_BASE_HEIGHT: f32 = 24.0;
const CURSOR_TOOL_BASE_SIZE: f32 = 20.0;

pub struct AppCursors {
	pixels_per_point: f32,
	pub default: egui::CustomCursorImage,
	pub pointer: egui::CustomCursorImage,
	pub hull: egui::CustomCursorImage,
	pub bay: egui::CustomCursorImage,
}

impl AppCursors {
	pub fn load(pixels_per_point: f32) -> Self {
		let scale = pixels_per_point.max(1.0);
		let width = (CURSOR_BASE_WIDTH*scale).round().max(1.0) as u32;
		let height = (CURSOR_BASE_HEIGHT*scale).round().max(1.0) as u32;
		let tool_size = (CURSOR_TOOL_BASE_SIZE*scale).round().max(1.0) as u32;

		Self {
			pixels_per_point,
			default: render_cursor_svg(CURSOR_DEFAULT_SVG, width, height, [8.0/128.0, 8.0/192.0]),
			pointer: render_cursor_svg(
				CURSOR_POINTER_SVG,
				width,
				height,
				[48.0/128.0, 8.0/192.0],
			),
			hull: render_cursor_svg(CURSOR_HULL_SVG, tool_size, tool_size, [0.5, 0.5]),
			bay: render_cursor_svg(CURSOR_BAY_SVG, tool_size, tool_size, [0.5, 0.5]),
		}
	}

	pub fn ensure_scale(&mut self, pixels_per_point: f32) {
		if (self.pixels_per_point - pixels_per_point).abs() > 0.01 {
			*self = Self::load(pixels_per_point);
		}
	}
}

pub struct AppTextures {
	pub app_icon: egui::TextureHandle,
	pub minimize: egui::TextureHandle,
	pub maximize: egui::TextureHandle,
	pub restore: egui::TextureHandle,
	pub close: egui::TextureHandle,
	pub cursors: AppCursors,
}

impl AppTextures {
	pub fn load(ctx: &egui::Context) -> Self {
		let size = 32;
		Self {
			app_icon: load_svg_texture(ctx, "icon", ICON_SVG, size),
			minimize: load_svg_texture(ctx, "minimize", MINIMIZE_SVG, size),
			maximize: load_svg_texture(ctx, "maximize", MAXIMIZE_SVG, size),
			restore: load_svg_texture(ctx, "restoredown", RESTORE_SVG, size),
			close: load_svg_texture(ctx, "close", CLOSE_SVG, size),
			cursors: AppCursors::load(ctx.pixels_per_point()),
		}
	}
}

pub fn window_icon() -> egui::IconData {
	let size = 64;
	let pixmap = render_svg_rect(ICON_SVG, size, size);
	egui::IconData {
		rgba: pixmap.take(),
		width: size,
		height: size,
	}
}

fn load_svg_texture(
	ctx: &egui::Context,
	name: &str,
	svg_bytes: &[u8],
	size: u32,
) -> egui::TextureHandle {
	let pixmap = render_svg_rect(svg_bytes, size, size);
	let image = egui::ColorImage::from_rgba_unmultiplied(
		[size as usize, size as usize],
		pixmap.data(),
	);
	ctx.load_texture(name, image, egui::TextureOptions::LINEAR)
}

fn render_cursor_svg(
	svg_bytes: &[u8],
	width: u32,
	height: u32,
	hotspot_norm: [f32; 2],
) -> egui::CustomCursorImage {
	let pixmap = render_svg_rect(svg_bytes, width, height);
	let mut rgba = Vec::with_capacity((width*height*4) as usize);
	for pixel in pixmap.pixels() {
		let c = pixel.demultiply();
		rgba.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
	}

	let hx = ((width as f32)*hotspot_norm[0])
		.round()
		.clamp(0.0, (width - 1) as f32) as u16;
	let hy = ((height as f32)*hotspot_norm[1])
		.round()
		.clamp(0.0, (height - 1) as f32) as u16;

	egui::CustomCursorImage {
		rgba: Arc::from(rgba),
		size: [width as u16, height as u16],
		hotspot: [hx, hy],
	}
}

fn render_svg_rect(svg_bytes: &[u8], width: u32, height: u32) -> tiny_skia::Pixmap {
	let opt = usvg::Options::default();
	let tree = usvg::Tree::from_data(svg_bytes, &opt)
		.expect("Failed to decode SVG data");
	let mut pixmap = tiny_skia::Pixmap::new(width, height)
		.expect("Failed to allocate icon pixel buffer");

	let scale_x = (width as f32)/tree.size().width();
	let scale_y = (height as f32)/tree.size().height();
	let transform = tiny_skia::Transform::from_scale(scale_x, scale_y);

	resvg::render(&tree, transform, &mut pixmap.as_mut());
	pixmap
}
