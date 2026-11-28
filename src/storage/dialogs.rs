use crate::storage::{LOFT_EXT, PROJECT_EXT};
use std::path::PathBuf;

fn base_dialog() -> rfd::FileDialog {
	let dialog = rfd::FileDialog::new();
	match std::env::current_dir() {
		Ok(cwd) => dialog.set_directory(cwd),
		Err(_) => dialog,
	}
}

pub fn pick_file_to_open() -> Option<PathBuf> {
	base_dialog()
		.set_title("Open ship (.loft) or project (.sgl)")
		.add_filter(
			"Spacer Goes Lofting (.loft, .sgl)",
			&[LOFT_EXT, PROJECT_EXT],
		)
		.add_filter("Ship (.loft)", &[LOFT_EXT])
		.add_filter("Project (.sgl)", &[PROJECT_EXT])
		.pick_file()
}

pub fn pick_project_save_path() -> Option<PathBuf> {
	let mut path = base_dialog()
		.set_title("Save project")
		.add_filter(
			format!("Spacer Goes Lofting Project (.{PROJECT_EXT})"),
			&[PROJECT_EXT],
		)
		.set_file_name(format!("project.{PROJECT_EXT}"))
		.save_file()?;

	let has_project_ext = path
		.extension()
		.and_then(|e| e.to_str())
		.is_some_and(|e| e.eq_ignore_ascii_case(PROJECT_EXT));

	if !has_project_ext {
		path.set_extension(PROJECT_EXT);
	}

	Some(path)
}
