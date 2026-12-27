//! The variables a user sets, by their new name and the one before it.
use super::variables::find;
#[cfg(unix)]
use super::variables::{os, text};
use std::collections::BTreeMap;
#[cfg(unix)]
use std::ffi::OsString;

/// Every variable a user can set that the app itself reads. The shell
/// scripts read `ARARA_SSH_KEEP_TERM`; their tests cover it.
const ALL: [&str; 11] = [
	"ARARA_CONFIG",
	"ARARA_THEME",
	"ARARA_RENDERER",
	"ARARA_FONT",
	"ARARA_FULL_REDRAW",
	"ARARA_FRAME_STATS",
	"ARARA_VULKAN_DISABLE",
	"ARARA_COMMANDS",
	"ARARA_LOADER",
	"ARARA_IN_PROCESS",
	"ARARA_PKG_SOURCE",
];

/// `name` looked up in an environment of `set`.
fn found(name: &str, set: &[(&str, &str)]) -> Option<String> {
	let environment: BTreeMap<_, _> = set.iter().copied().collect();
	find(name, |name| {
		environment.get(name).map(|value| (*value).to_owned())
	})
}

#[test]
fn every_variable_is_read_by_its_new_name() {
	for name in ALL {
		assert_eq!(
			found(name, &[(name, "new")]).as_deref(),
			Some("new"),
			"{name}"
		);
	}
}

#[test]
fn every_variable_is_still_read_by_its_old_name() {
	for name in ALL {
		let old = name.replace("ARARA_", "POOPTERM_");
		assert_eq!(
			found(name, &[(&old, "old")]).as_deref(),
			Some("old"),
			"{old}"
		);
	}
}

#[test]
fn the_new_name_wins_over_the_old_one() {
	for name in ALL {
		let old = name.replace("ARARA_", "POOPTERM_");
		let both = [(old.as_str(), "old"), (name, "new")];
		assert_eq!(found(name, &both).as_deref(), Some("new"), "{name}");
		// Set to nothing is set: it turns off what a parent process asked for.
		let emptied = [(old.as_str(), "old"), (name, "")];
		assert_eq!(found(name, &emptied).as_deref(), Some(""), "{name}");
	}
}

#[test]
fn only_these_two_names_are_read() {
	let near = [
		("ARARA_CONFIGS", "x"),
		("ARARA", "x"),
		("CONFIG", "x"),
		("XARARA_CONFIG", "x"),
		("POOPTERM_CONFIG_PATH", "x"),
		("arara_config", "x"),
	];
	assert_eq!(found("ARARA_CONFIG", &near), None);
	assert_eq!(found("ARARA_CONFIG", &[]), None);
}

#[test]
fn the_new_name_is_looked_up_first_and_the_old_one_only_without_it() {
	let asked = std::cell::RefCell::new(Vec::new());
	let look = |set: &'static str| {
		asked.borrow_mut().clear();
		let _ = find("ARARA_FONT", |name| {
			asked.borrow_mut().push(name.to_owned());
			(name == set).then_some(())
		});
		asked.borrow().clone()
	};
	assert_eq!(look("ARARA_FONT"), ["ARARA_FONT"]);
	assert_eq!(look("POOPTERM_FONT"), ["ARARA_FONT", "POOPTERM_FONT"]);
	assert_eq!(look("neither"), ["ARARA_FONT", "POOPTERM_FONT"]);
}

/// Runs this test binary's `child_reads_its_environment` with `set`, for the
/// functions that read the process's own environment: setting variables here
/// would race with other tests.
#[cfg(unix)]
fn child(set: &[(&str, OsString)]) -> String {
	let output = std::process::Command::new(std::env::current_exe().unwrap())
		.args(["--exact", "--nocapture", "--include-ignored"])
		.arg("variables_tests::child_reads_its_environment")
		.env_remove("ARARA_THEME")
		.env_remove("POOPTERM_THEME")
		.envs(set.iter().map(|(name, value)| (name, value)))
		.output()
		.unwrap();
	let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
	let read = stdout
		.split_once("read<")
		.and_then(|(_, rest)| rest.split_once('>'));
	read.unwrap_or_else(|| panic!("{stdout}")).0.to_owned()
}

#[cfg(unix)]
#[test]
#[ignore = "a child process of the tests below"]
fn child_reads_its_environment() {
	println!("read<{:?} {:?}>", os("ARARA_THEME"), text("ARARA_THEME"));
}

#[cfg(unix)]
#[test]
fn the_process_environment_is_read_by_either_name() {
	assert_eq!(child(&[]), "None None");
	for name in ["ARARA_THEME", "POOPTERM_THEME"] {
		assert_eq!(
			child(&[(name, "nord".into())]),
			r#"Some("nord") Some("nord")"#
		);
	}
	let both = [
		("ARARA_THEME", "nord".into()),
		("POOPTERM_THEME", "bark".into()),
	];
	assert_eq!(child(&both), r#"Some("nord") Some("nord")"#);
}

/// A value that is not UTF-8 is a path's bytes to `os` and nothing to
/// `text`, which does not turn to the old name for it either.
#[cfg(unix)]
#[test]
fn a_value_that_is_not_text_is_no_text() {
	use std::os::unix::ffi::OsStringExt;
	let bytes = OsString::from_vec(b"\xff".to_vec());
	let set = [("ARARA_THEME", bytes), ("POOPTERM_THEME", "bark".into())];
	assert_eq!(child(&set), r#"Some("\xFF") None"#);
}

/// The variables named in calls to this module, and in the constants passed
/// to it, across `src`; and the files that read one without it.
fn uses() -> (std::collections::BTreeSet<String>, Vec<String>) {
	let mut names = std::collections::BTreeSet::new();
	let mut direct = Vec::new();
	let mut folders = vec![std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
	while let Some(folder) = folders.pop() {
		for entry in std::fs::read_dir(folder).unwrap() {
			let path = entry.unwrap().path();
			if path.is_dir() {
				folders.push(path);
				continue;
			}
			let file = path.file_name().unwrap().to_string_lossy().into_owned();
			if !file.ends_with(".rs") || file.ends_with("tests.rs") {
				continue;
			}
			let text = std::fs::read_to_string(&path).unwrap();
			for (at, _) in text.match_indices("\"ARARA_") {
				let name = text[at + 1..].split('"').next().unwrap();
				let before = &text[..at];
				if before.ends_with("env::var(") || before.ends_with("env::var_os(") {
					direct.push(format!("{}: {name}", path.display()));
				}
				let ours = ["variables::os(", "variables::text(", "variables::find("];
				if ours.iter().any(|call| before.ends_with(call)) || before.ends_with("VARIABLE: &str = ") {
					names.insert(name.to_owned());
				}
			}
		}
	}
	(names, direct)
}

/// A variable read some other way would know one name only.
#[test]
fn every_variable_a_user_sets_is_read_through_this_module() {
	let (names, direct) = uses();
	assert_eq!(direct, [""; 0]);
	let all: std::collections::BTreeSet<_> = ALL.iter().map(|name| (*name).to_owned()).collect();
	assert_eq!(names, all);
}
