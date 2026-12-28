//! `ara --install-app` and what the installed app does after an upgrade,
//! run as the real program in a Homebrew prefix and a home of its own.
//! Nothing here opens a window: the upgraded app is a script.
use std::{
	path::Path,
	process::{Command, Output},
};

fn ara(program: &Path, home: &Path, args: &[&str]) -> Command {
	let mut command = Command::new(program);
	command.args(args).env("HOME", home).env("NO_COLOR", "1");
	command
}

fn text(output: &Output) -> (String, String) {
	let text = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).unwrap();
	(text(&output.stdout), text(&output.stderr))
}

#[cfg(not(target_os = "macos"))]
#[test]
fn other_systems_say_that_it_is_for_macos() {
	let home = std::env::temp_dir();
	let program = Path::new(env!("CARGO_BIN_EXE_ara"));
	let output = ara(program, &home, &["--install-app"]).output().unwrap();
	assert_eq!(output.status.code(), Some(1));
	let (out, err) = text(&output);
	assert_eq!(out, "");
	assert!(err.contains("--install-app is for macOS"), "{err}");
}

#[cfg(target_os = "macos")]
mod macos {
	use super::{ara, text};
	use std::{
		fs,
		os::unix::fs::{PermissionsExt, symlink},
		path::{Path, PathBuf},
	};

	/// Removed with everything in it when dropped.
	struct Mac(PathBuf);

	impl Drop for Mac {
		fn drop(&mut self) {
			let _ = fs::remove_dir_all(&self.0);
		}
	}

	impl Mac {
		/// A Mac on which Homebrew installed this build as version 1.
		fn new(name: &str) -> Self {
			let root = std::env::temp_dir().join(format!("arara-mac-app-{}-{name}", std::process::id()));
			let _ = fs::remove_dir_all(&root);
			fs::create_dir_all(root.join("home")).unwrap();
			let mac = Self(root);
			mac.brew("1", |to| {
				fs::copy(env!("CARGO_BIN_EXE_ara"), to).unwrap();
			});
			mac
		}

		/// Homebrew installs `version`, whose programs `write` makes, and
		/// deletes the one before.
		fn brew(&self, version: &str, write: impl Fn(&Path)) {
			let cellar = self.0.join("brew/Cellar/arara");
			let _ = fs::remove_dir_all(&cellar);
			let contents = cellar.join(version).join("Arara.app/Contents");
			let bin = cellar.join(version).join("bin");
			for dir in [&contents.join("MacOS"), &contents.join("Resources"), &bin] {
				fs::create_dir_all(dir).unwrap();
			}
			write(&contents.join("MacOS/Arara"));
			write(&bin.join("ara"));
			fs::write(
				contents.join("Info.plist"),
				format!("labs.poopterm.app {version}"),
			)
			.unwrap();
			let opt = self.0.join("brew/opt");
			fs::create_dir_all(&opt).unwrap();
			let _ = fs::remove_file(opt.join("arara"));
			symlink(cellar.join(version), opt.join("arara")).unwrap();
		}

		/// An upgrade to a program that prints its process id, where it is
		/// and what it was given.
		fn upgrade_to_a_script(&self) {
			self.brew("2", |to| {
				fs::write(to, "#!/bin/sh\necho \"$$|$0|$*\"\n").unwrap();
				fs::set_permissions(to, fs::Permissions::from_mode(0o755)).unwrap();
			});
		}

		fn home(&self) -> PathBuf {
			self.0.join("home")
		}

		fn installed(&self) -> PathBuf {
			self
				.home()
				.join("Applications/Arara.app/Contents/MacOS/Arara")
		}

		fn install(&self) {
			let command = self.0.join("brew/opt/arara/bin/ara");
			let output = ara(&command, &self.home(), &["--install-app"])
				.output()
				.unwrap();
			let (out, err) = text(&output);
			assert!(output.status.success(), "{err}");
			assert!(out.contains("home/Applications/Arara.app"), "{out}");
		}
	}

	#[test]
	fn the_installed_app_becomes_the_new_version_with_its_arguments() {
		let mac = Mac::new("upgrade");
		mac.install();
		mac.upgrade_to_a_script();
		for round in ["takes the upgrade over", "is the new version"] {
			let child = ara(&mac.installed(), &mac.home(), &["--app-id", "dropdown"])
				.stdout(std::process::Stdio::piped())
				.spawn()
				.unwrap();
			// The process the Dock started has to be the one that goes on.
			let pid = child.id();
			let (out, err) = text(&child.wait_with_output().unwrap());
			let expected = format!("{pid}|{}|--app-id dropdown\n", mac.installed().display());
			assert_eq!(out, expected, "{round}: {err}");
		}
	}

	#[test]
	fn printing_something_does_not_replace_the_app() {
		let mac = Mac::new("prints");
		mac.install();
		mac.upgrade_to_a_script();
		let output = ara(&mac.installed(), &mac.home(), &["--version"])
			.output()
			.unwrap();
		assert_eq!(
			text(&output).0,
			format!("arara {}\n", env!("CARGO_PKG_VERSION"))
		);
	}

	#[test]
	fn the_app_runs_without_homebrew() {
		let mac = Mac::new("alone");
		mac.install();
		fs::remove_dir_all(mac.0.join("brew")).unwrap();
		let output = ara(&mac.installed(), &mac.home(), &["--version"])
			.output()
			.unwrap();
		assert!(output.status.success());
	}

	#[test]
	fn a_build_of_your_own_is_refused_and_nothing_is_written() {
		let mac = Mac::new("refused");
		let program = Path::new(env!("CARGO_BIN_EXE_ara"));
		let output = ara(program, &mac.home(), &["--install-app"])
			.output()
			.unwrap();
		assert_eq!(output.status.code(), Some(1));
		let (out, err) = text(&output);
		assert_eq!(out, "");
		assert!(err.contains("an Arara that Homebrew installed"), "{err}");
		assert_eq!(fs::read_dir(mac.home()).unwrap().count(), 0);
	}
}
