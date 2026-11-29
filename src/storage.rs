pub mod dialogs;
mod json;
pub mod loft;
pub mod project;

pub use crate::storage::loft::{LoftFile, try_read_loft_source, write_loft_file};
pub use crate::storage::project::{ProjectFile, write_project_file};

use std::path::PathBuf;

pub const PROJECT_EXT: &str = "sgl";
pub const LOFT_EXT: &str = "loft";

pub enum OpenedFile {
	Loft(LoftFile),
	Project(ProjectFile),
}

pub fn load_file(path: PathBuf) -> Result<OpenedFile, String> {
	let is_project = path
		.extension()
		.and_then(|e| e.to_str())
		.is_some_and(|e| e.eq_ignore_ascii_case(PROJECT_EXT));

	if is_project {
		project::read_project_file(path).map(OpenedFile::Project)
	} else {
		loft::read_loft_file(path).map(OpenedFile::Loft)
	}
}
