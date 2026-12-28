//! Tests of the app in the Applications folder, against a Homebrew prefix
//! made of small files.
use super::{APP, BINARY, ID, PLIST, SOURCE, copy, homebrew_app, install, refreshed};
use crate::scratch_tests::Scratch;
use std::{
	fs,
	os::unix::fs::{PermissionsExt, symlink},
	path::{Path, PathBuf},
};

/// A Homebrew prefix and an Applications folder.
struct Mac {
	root: Scratch,
}

impl Mac {
	fn new(name: &str) -> Self {
		let mac = Self {
			root: Scratch::new("mac-install", name),
		};
		mac.upgrade("1.0");
		mac
	}

	fn cellar(&self) -> PathBuf {
		self.root.join("brew/Cellar/arara")
	}

	fn applications(&self) -> PathBuf {
		self.root.join("home/Applications")
	}

	fn app(&self) -> PathBuf {
		self.applications().join(APP)
	}

	/// What `brew upgrade` does: a new version, `opt` leads there, and the
	/// old one is gone.
	fn upgrade(&self, version: &str) {
		let _ = fs::remove_dir_all(self.cellar());
		let keg = self.cellar().join(version);
		let app = keg.join(APP);
		for dir in ["Contents/MacOS", "Contents/Resources"] {
			fs::create_dir_all(app.join(dir)).unwrap();
		}
		fs::create_dir_all(keg.join("bin")).unwrap();
		for binary in [app.join(BINARY), keg.join("bin/ara")] {
			fs::write(&binary, format!("binary {version}")).unwrap();
			fs::set_permissions(binary, fs::Permissions::from_mode(0o755)).unwrap();
		}
		fs::write(app.join(PLIST), format!("{ID} {version}")).unwrap();
		fs::write(app.join("Contents/Resources/Arara.icns"), "icon").unwrap();
		let opt = self.root.join("brew/opt");
		fs::create_dir_all(&opt).unwrap();
		let _ = fs::remove_file(opt.join("arara"));
		symlink(keg, opt.join("arara")).unwrap();
	}

	/// The command as a shell finds it: a link in the prefix's `bin`.
	fn command(&self) -> PathBuf {
		let bin = self.root.join("brew/bin");
		fs::create_dir_all(&bin).unwrap();
		let command = bin.join("ara");
		let _ = fs::remove_file(&command);
		symlink("../opt/arara/bin/ara", &command).unwrap();
		command
	}

	fn install(&self) -> Result<PathBuf, String> {
		install(&self.command(), &self.applications())
	}

	fn installed(&self) -> String {
		fs::read_to_string(self.app().join(BINARY)).unwrap()
	}

	/// The names in the Applications folder, where nothing may be left over.
	fn listing(&self) -> Vec<String> {
		let mut names: Vec<_> = fs::read_dir(self.applications())
			.unwrap()
			.map(|entry| entry.unwrap().file_name().into_string().unwrap())
			.collect();
		names.sort();
		names
	}
}

#[test]
fn homebrews_app_is_found_whatever_the_version_and_the_prefix() {
	for (exe, app) in [
		(
			"/opt/homebrew/Cellar/arara/26.12.8/bin/ara",
			"/opt/homebrew/opt/arara/Arara.app",
		),
		(
			"/usr/local/Cellar/arara/27.1.0_1/Arara.app/Contents/MacOS/Arara",
			"/usr/local/opt/arara/Arara.app",
		),
	] {
		assert_eq!(homebrew_app(Path::new(exe)), Some(app.into()), "{exe}");
	}
	for elsewhere in [
		"/usr/local/bin/ara",
		"/src/arara/target/release/ara",
		"/Cellar",
		"",
	] {
		assert_eq!(homebrew_app(Path::new(elsewhere)), None, "{elsewhere}");
	}
}

#[test]
fn the_app_is_a_real_copy_that_names_no_version() {
	let mac = Mac::new("copy");
	assert_eq!(mac.install(), Ok(mac.app()));
	assert_eq!(mac.listing(), [APP]);
	// Nothing in it leads into Homebrew's directory: the Dock would follow.
	for part in ["", "Contents", BINARY, PLIST] {
		assert!(!mac.app().join(part).is_symlink(), "{part}");
	}
	assert_eq!(mac.installed(), "binary 1.0");
	let mode = fs::metadata(mac.app().join(BINARY))
		.unwrap()
		.permissions()
		.mode();
	assert_eq!(mode & 0o777, 0o755);
	let icon = mac.app().join("Contents/Resources/Arara.icns");
	assert_eq!(fs::read_to_string(icon).unwrap(), "icon");
	let source = fs::read_to_string(mac.app().join(SOURCE)).unwrap();
	assert!(source.ends_with("/brew/opt/arara/Arara.app"), "{source}");
}

#[test]
fn an_upgrade_is_taken_over_in_place_the_next_time_it_starts() {
	let mac = Mac::new("upgrade");
	mac.install().unwrap();
	let exe = mac.app().join(BINARY);
	assert!(!refreshed(&exe).unwrap(), "the same version");
	mac.upgrade("1.1");
	assert_eq!(mac.installed(), "binary 1.0", "it still opens before that");
	assert!(refreshed(&exe).unwrap());
	assert_eq!(mac.installed(), "binary 1.1");
	assert_eq!(mac.listing(), [APP]);
	// The new one has nothing to do, so starting it does not go in circles.
	assert!(!refreshed(&exe).unwrap());
	// The next upgrade is found too, and so is going back.
	for version in ["2.0", "1.1"] {
		mac.upgrade(version);
		assert!(refreshed(&exe).unwrap(), "{version}");
		assert_eq!(mac.installed(), format!("binary {version}"));
	}
}

#[test]
fn the_app_stays_when_homebrews_is_gone() {
	let mac = Mac::new("uninstalled");
	mac.install().unwrap();
	fs::remove_dir_all(mac.root.join("brew")).unwrap();
	assert!(!refreshed(&mac.app().join(BINARY)).unwrap());
	assert_eq!(mac.installed(), "binary 1.0");
}

#[test]
fn an_app_that_cannot_be_copied_leaves_the_old_one() {
	let mac = Mac::new("broken");
	mac.install().unwrap();
	mac.upgrade("1.1");
	let binary = mac.cellar().join("1.1").join(APP).join(BINARY);
	fs::set_permissions(&binary, fs::Permissions::from_mode(0o000)).unwrap();
	assert!(refreshed(&mac.app().join(BINARY)).is_err());
	assert_eq!(mac.installed(), "binary 1.0");
	assert_eq!(mac.listing(), [APP]);
}

#[test]
fn only_an_installed_copy_replaces_itself() {
	let mac = Mac::new("others");
	mac.install().unwrap();
	let keg = mac.cellar().join("1.0");
	// Homebrew's own app and command, a build, and an odd place.
	for exe in [
		keg.join(APP).join(BINARY),
		keg.join("bin/ara"),
		PathBuf::from("/src/arara/target/release/ara"),
		mac.app().join("Contents/Resources/Arara"),
		PathBuf::from("ara"),
	] {
		assert!(!refreshed(&exe).unwrap(), "{exe:?}");
	}
}

#[test]
fn the_link_the_readme_used_to_suggest_becomes_an_app() {
	let mac = Mac::new("link");
	fs::create_dir_all(mac.applications()).unwrap();
	symlink(mac.root.join("brew/opt/arara").join(APP), mac.app()).unwrap();
	mac.install().unwrap();
	assert!(!mac.app().is_symlink());
	// Homebrew's app, where the link led, is untouched.
	assert!(mac.cellar().join("1.0").join(APP).join(BINARY).is_file());
	// A link to a version that is gone is replaced as well.
	fs::remove_dir_all(mac.app()).unwrap();
	symlink("/nowhere/Arara.app", mac.app()).unwrap();
	mac.install().unwrap();
	assert_eq!(mac.installed(), "binary 1.0");
}

#[test]
fn installing_again_is_an_update() {
	let mac = Mac::new("again");
	mac.install().unwrap();
	fs::write(mac.app().join("Contents/Resources/old"), "x").unwrap();
	mac.upgrade("1.1");
	mac.install().unwrap();
	assert_eq!(mac.installed(), "binary 1.1");
	assert!(!mac.app().join("Contents/Resources/old").exists());
	assert_eq!(mac.listing(), [APP]);
}

#[test]
fn another_app_of_that_name_is_left_alone() {
	let mac = Mac::new("foreign");
	fs::create_dir_all(mac.app().join("Contents")).unwrap();
	for plist in [None, Some("org.example.parrots")] {
		if let Some(id) = plist {
			fs::write(mac.app().join(PLIST), id).unwrap();
		}
		let error = mac.install().unwrap_err();
		assert!(error.contains("is another app"), "{error}");
	}
	assert_eq!(
		fs::read_to_string(mac.app().join(PLIST)).unwrap(),
		"org.example.parrots"
	);
}

#[test]
fn a_build_outside_homebrew_says_what_is_needed() {
	let mac = Mac::new("no-homebrew");
	let error = install(Path::new("/src/target/release/ara"), &mac.applications()).unwrap_err();
	assert!(error.contains("Homebrew"), "{error}");
	// A formula that installed the command alone has no app to copy.
	fs::remove_dir_all(mac.cellar().join("1.0").join(APP)).unwrap();
	assert!(mac.install().unwrap_err().contains("Homebrew"));
	assert!(!mac.applications().exists(), "nothing was made");
}

#[test]
fn a_folder_that_cannot_be_written_is_named() {
	let mac = Mac::new("read-only");
	fs::create_dir_all(mac.root.join("home")).unwrap();
	fs::write(mac.applications(), "a file").unwrap();
	let error = mac.install().unwrap_err();
	assert!(error.starts_with("cannot write "), "{error}");
	assert!(error.contains("Applications/Arara.app"), "{error}");
}

#[test]
fn a_copy_does_not_mix_with_what_is_there() {
	let root = Scratch::new("mac-install", "mix");
	fs::create_dir_all(root.join("from/a/b")).unwrap();
	fs::write(root.join("from/a/b/file"), "x").unwrap();
	copy(&root.join("from"), &root.join("to")).unwrap();
	assert_eq!(fs::read_to_string(root.join("to/a/b/file")).unwrap(), "x");
	assert!(copy(&root.join("from"), &root.join("to")).is_err());
}
