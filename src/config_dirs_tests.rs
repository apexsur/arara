//! `config.rs`'s own directories under both names, as each platform builds
//! them: XDG and Application Support, Windows' known folders, and the iOS
//! container.
use super::*;
use crate::scratch_tests::Scratch;
use crate::user_dirs::{CACHE, STATE};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Asserts what `find` names in a fresh folder: `new` with neither
/// directory there, `old` with only that one, and `new` once it exists.
fn follows_the_rule(new: &str, old: &str, find: &dyn Fn(&Path) -> PathBuf) {
	// Tests run at once, and several ask about the same two names.
	static CALLS: AtomicUsize = AtomicUsize::new(0);
	let call = CALLS.fetch_add(1, Ordering::Relaxed);
	let base = Scratch::new("config-dirs", &call.to_string());
	assert_eq!(find(&base), base.join(new), "neither exists");
	fs::create_dir_all(base.join(old)).unwrap();
	assert_eq!(find(&base), base.join(old), "only the old one exists");
	fs::create_dir_all(base.join(new)).unwrap();
	assert_eq!(find(&base), base.join(new), "both exist");
	fs::remove_dir_all(base.join(old)).unwrap();
	assert_eq!(find(&base), base.join(new), "only the new one exists");
}

#[cfg(not(windows))]
#[test]
fn unix_directories_follow_the_rule_under_home() {
	for default in [".config", ".local/share", ".local/state", ".cache"] {
		let (new, old) = (format!("{default}/arara"), format!("{default}/poopterm"));
		follows_the_rule(&new, &old, &|home| {
			unix_dir(None, Some(home), default).unwrap()
		});
	}
}

#[cfg(not(windows))]
#[test]
fn unix_directories_follow_the_rule_under_an_xdg_variable() {
	follows_the_rule("arara", "poopterm", &|base| {
		unix_dir(Some(base.into()), Some(Path::new("/nowhere")), ".config").unwrap()
	});
	// The specification says to ignore a relative value.
	follows_the_rule(".config/arara", ".config/poopterm", &|home| {
		unix_dir(Some("relative".into()), Some(home), ".config").unwrap()
	});
	assert_eq!(
		unix_dir(None, None, ".config"),
		None,
		"no home, no directory"
	);
}

/// On macOS every kind is in Application Support, spaces and all.
#[cfg(not(windows))]
#[test]
fn application_support_follows_the_rule() {
	let support = "Library/Application Support";
	follows_the_rule(
		&format!("{support}/arara"),
		&format!("{support}/poopterm"),
		&|home| unix_dir(None, Some(home), support).unwrap(),
	);
}

#[test]
fn windows_directories_follow_the_rule_under_their_variables() {
	for (variable, names, new, old) in [
		("APPDATA", USER, "arara", "poopterm"),
		("LOCALAPPDATA", USER, "arara", "poopterm"),
		("LOCALAPPDATA", STATE, "arara-state", "poopterm-state"),
		("LOCALAPPDATA", CACHE, "arara-cache", "poopterm-cache"),
	] {
		follows_the_rule(new, old, &|base| {
			let lookup = |name: &str| (name == variable).then(|| base.into());
			windows_dir(variable, names, || None, lookup).unwrap()
		});
	}
}

#[test]
fn the_ios_container_follows_the_rule() {
	let support = "Library/Application Support";
	follows_the_rule(
		&format!("{support}/Arara"),
		&format!("{support}/Poopterm"),
		&|home| ios_user_dir(home, None),
	);
	follows_the_rule("arara", "poopterm", &|base| {
		ios_user_dir(Path::new("/nowhere"), Some(base.to_owned()))
	});
}

/// The config file is in the directory chosen, not beside it.
#[test]
fn the_ios_config_file_is_in_the_directory_chosen() {
	let home = Scratch::new("config-dirs", "ios-file");
	let support = home.join("Library/Application Support");
	fs::create_dir_all(support.join("Poopterm")).unwrap();
	assert_eq!(ios_config_path(&home), support.join("Poopterm/config.toml"));
	fs::create_dir_all(support.join("Arara")).unwrap();
	assert_eq!(ios_config_path(&home), support.join("Arara/config.toml"));
}
