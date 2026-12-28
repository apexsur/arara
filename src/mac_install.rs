//! `Arara.app` in the user's Applications folder.
//!
//! Homebrew keeps the app in a directory named after its version and
//! deletes that on every upgrade. The Dock pins the directory a link leads
//! to, so an app linked from there turns into a question mark. A copy stays
//! where it is, and notes where Homebrew's current app is: when that has
//! changed, the copy replaces itself as it starts ([`refresh`]).
use std::{
	fs, io,
	os::unix::process::CommandExt,
	path::{Path, PathBuf},
	process::{self, Command},
};

const APP: &str = "Arara.app";
const PLIST: &str = "Contents/Info.plist";
const BINARY: &str = "Contents/MacOS/Arara";
/// In the copy: the path of the app it was made from.
const SOURCE: &str = "Contents/Resources/homebrew-app";
/// The bundle id, by which an app that may be replaced is known.
const ID: &str = "labs.poopterm.app";

/// Copies Homebrew's app to `applications` and returns where it is, given
/// the running program, `exe`.
pub(crate) fn install(exe: &Path, applications: &Path) -> Result<PathBuf, String> {
	let source = homebrew_app(&exe.canonicalize().unwrap_or_else(|_| exe.into()))
		.filter(|app| app.join(PLIST).is_file())
		.ok_or(
			"--install-app needs an Arara that Homebrew installed\n\
			 For example: `brew install arara`",
		)?;
	let app = applications.join(APP);
	// A link is what the README used to suggest.
	let ours = app.is_symlink()
		|| !app.exists()
		|| fs::read_to_string(app.join(PLIST)).is_ok_and(|plist| plist.contains(ID));
	if !ours {
		return Err(format!(
			"{} is another app; move it away first",
			app.display()
		));
	}
	fs::create_dir_all(applications)
		.and_then(|()| replace(&app, &source))
		.map_err(|error| format!("cannot write {}: {error}", app.display()))?;
	Ok(app)
}

/// Where Homebrew's current app is, whatever its version: `exe` is in
/// `PREFIX/Cellar/NAME/VERSION`, and `PREFIX/opt/NAME` leads to the newest.
fn homebrew_app(exe: &Path) -> Option<PathBuf> {
	let cellar = exe.ancestors().find(|dir| dir.ends_with("Cellar"))?;
	let name = exe.strip_prefix(cellar).ok()?.iter().next()?;
	Some(cellar.parent()?.join("opt").join(name).join(APP))
}

/// Brings the app `exe` runs from up to date with Homebrew's and starts it
/// in place of this process. Returns if there is nothing to do, or on an
/// error, which must not keep the terminal from opening.
pub(crate) fn refresh(exe: &Path) {
	match refreshed(exe) {
		Ok(false) => {}
		Ok(true) => {
			let error = Command::new(exe).args(std::env::args_os().skip(1)).exec();
			eprintln!("arara: cannot start the updated app: {error}");
		}
		Err(error) => eprintln!("arara: cannot update {}: {error}", exe.display()),
	}
}

/// Whether the app `exe` runs from was replaced by a different version.
fn refreshed(exe: &Path) -> io::Result<bool> {
	let Some(app) = exe.ancestors().nth(3).filter(|app| exe == app.join(BINARY)) else {
		return Ok(false);
	};
	let Ok(source) = fs::read_to_string(app.join(SOURCE)).map(PathBuf::from) else {
		return Ok(false);
	};
	// The version is in there. Without Homebrew's app, this one stays.
	let Ok(current) = fs::read(source.join(PLIST)) else {
		return Ok(false);
	};
	if current == fs::read(app.join(PLIST))? {
		return Ok(false);
	}
	replace(app, &source)?;
	Ok(true)
}

/// Puts a copy of `source` at `app`. What was there stays until the copy is
/// complete, and comes back if it cannot take its place.
fn replace(app: &Path, source: &Path) -> io::Result<()> {
	let beside = |what: &str| app.with_file_name(format!(".{APP}.{what}-{}", process::id()));
	let (new, old) = (beside("new"), beside("old"));
	let done = (|| {
		copy(source, &new)?;
		fs::write(new.join(SOURCE), source.as_os_str().as_encoded_bytes())?;
		if app.is_symlink() {
			fs::remove_file(app)?;
		} else if app.exists() {
			fs::rename(app, &old)?;
		}
		fs::rename(&new, app).inspect_err(|_| {
			let _ = fs::rename(&old, app);
		})
	})();
	for left in [new, old] {
		let _ = fs::remove_dir_all(left);
	}
	done
}

/// Copies a directory with everything in it.
fn copy(from: &Path, to: &Path) -> io::Result<()> {
	fs::create_dir(to)?;
	for entry in fs::read_dir(from)? {
		let entry = entry?;
		let to = to.join(entry.file_name());
		if entry.path().is_dir() {
			copy(&entry.path(), &to)?;
		} else {
			fs::copy(entry.path(), to)?;
		}
	}
	Ok(())
}

#[cfg(test)]
#[path = "mac_install_tests.rs"]
mod tests;
