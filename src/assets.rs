use eframe::egui;
use resvg::{tiny_skia, usvg};

const ICON_SVG: &[u8] = include_bytes!("../svg/icon.svg");
const CLOSE_SVG: &[u8] = include_bytes!("../svg/close.svg");
const MAXIMIZE_SVG: &[u8] = include_bytes!("../svg/maximize.svg");
const MINIMIZE_SVG: &[u8] = include_bytes!("../svg/minimize.svg");
const RESTORE_SVG: &[u8] = include_bytes!("../svg/restoredown.svg");

pub struct AppTextures {
	pub app_icon: egui::TextureHandle,
	pub minimize: egui::TextureHandle,
	pub maximize: egui::TextureHandle,
	pub restore: egui::TextureHandle,
	pub close: egui::TextureHandle,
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
		}
	}
}

pub fn window_icon() -> egui::IconData {
	let size = 64;
	let pixmap = render_svg(ICON_SVG, size);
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
	let pixmap = render_svg(svg_bytes, size);
	let image = egui::ColorImage::from_rgba_unmultiplied(
		[size as usize, size as usize],
		pixmap.data(),
	);
	ctx.load_texture(name, image, egui::TextureOptions::LINEAR)
}

fn render_svg(svg_bytes: &[u8], size: u32) -> tiny_skia::Pixmap {
	let opt = usvg::Options::default();
	let tree = usvg::Tree::from_data(svg_bytes, &opt)
		.expect("Failed to decode SVG data");
	let mut pixmap = tiny_skia::Pixmap::new(size, size)
		.expect("Failed to allocate icon pixel buffer");

	let target = size as f32;
	let scale_x = target/tree.size().width();
	let scale_y = target/tree.size().height();
	let transform = tiny_skia::Transform::from_scale(scale_x, scale_y);

	resvg::render(&tree, transform, &mut pixmap.as_mut());
	pixmap
}
