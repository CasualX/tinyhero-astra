use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use thplay::{Checkpoint, SaveChange};

pub fn path() -> Option<PathBuf> {
	#[cfg(target_os = "windows")]
	let root = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
	#[cfg(target_os = "macos")]
	let root = std::env::home_dir().map(|home| home.join("Library/Application Support"));
	#[cfg(not(any(target_os = "windows", target_os = "macos")))]
	let root = std::env::var_os("XDG_DATA_HOME")
		.map(PathBuf::from)
		.filter(|path| path.is_absolute())
		.or_else(|| std::env::home_dir().map(|home| home.join(".local/share")));
	root.map(|root| root.join("tinyhero/save.json"))
}

pub fn load(path: &Path) -> Option<Checkpoint> {
	match fs::read(path) {
		Ok(bytes) => {
			let checkpoint = Checkpoint::decode(&bytes);
			if checkpoint.is_none() {
				eprintln!("Ignoring invalid save at {}", path.display());
			}
			checkpoint
		}
		Err(e) if e.kind() == io::ErrorKind::NotFound => None,
		Err(e) => {
			eprintln!("Could not read {}: {e}", path.display());
			None
		}
	}
}

pub fn update(path: &Path, change: SaveChange) -> io::Result<()> {
	match change {
		SaveChange::Write(data) => {
			// Replace the previous checkpoint only after writing the entire new one.
			fs::create_dir_all(path.parent().unwrap())?;
			let temp = path.with_extension(format!("{}.tmp", std::process::id()));
			fs::write(&temp, data)?;
			fs::rename(temp, path)
		}
		SaveChange::Clear => match fs::remove_file(path) {
			Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
			result => result,
		},
	}
}
