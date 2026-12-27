//! The names of the user's directories. Each has two: today's, and the one
//! from before the rename. The app gives an old one its new name when it
//! starts ([`rename_old`]); one that cannot be renamed stays in use.
//!
//! Config, data, state and cache are one directory on macOS and iOS, so all
//! of them follow the same rule: anything created under the new name alone
//! would hide the settings kept under the old one.
use std::{
	fs, io,
	path::{Path, PathBuf},
};

/// A directory's two names.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Names {
	new: &'static str,
	old: &'static str,
}

/// Config, data and, except on Windows, state and cache.
pub(crate) const USER: Names = Names {
	new: "arara",
	old: "poopterm",
};
/// State on Windows, where it is beside the data.
#[cfg(any(windows, test))]
pub(crate) const STATE: Names = Names {
	new: "arara-state",
	old: "poopterm-state",
};
/// The cache on Windows.
#[cfg(any(windows, test))]
pub(crate) const CACHE: Names = Names {
	new: "arara-cache",
	old: "poopterm-cache",
};
/// In an iOS app's `Library/Application Support`.
pub(crate) const IOS_SUPPORT: Names = Names {
	new: "Arara",
	old: "Poopterm",
};
/// In `Library`: the in-process shell's packages and ssh host key.
#[cfg(unix)]
pub(crate) const IOS_LIBRARY: Names = USER;

impl Names {
	/// The directory to use inside `base`: the one with the old name where
	/// only it exists, else the new one.
	pub(crate) fn inside(self, base: &Path) -> PathBuf {
		let (new, old) = (base.join(self.new), base.join(self.old));
		if new.is_dir() || !old.is_dir() {
			new
		} else {
			old
		}
	}
}

/// Gives `dir` its new name if it still has the old one, and returns that.
/// A directory is renamed as it is, a link to one too; anything already
/// there under the new name, even a file, is left alone and `dir` with it.
pub(crate) fn rename_old(dir: &Path) -> io::Result<Option<PathBuf>> {
	let name = dir.file_name().and_then(|name| name.to_str());
	let Some(kind) = name.and_then(|name| name.strip_prefix(USER.old)) else {
		return Ok(None);
	};
	let new = dir.with_file_name(format!("{}{kind}", USER.new));
	if !dir.is_dir() || fs::symlink_metadata(&new).is_ok() {
		return Ok(None);
	}
	fs::rename(dir, &new)?;
	Ok(Some(new))
}
