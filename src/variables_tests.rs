//! The variables a user sets, by their new name and the one before it.
use super::variables::find;
#[cfg(unix)]
use super::variables::{os, text};
use std::collections::BTreeMap;
#[cfg(unix)]
use std::ffi::OsString;

/// Every variable a user can set. What the shell scripts do with
/// `ARARA_SSH_KEEP_TERM` is in their tests; the app looks for the old name.
const ALL: [&str; 12] = [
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
	"ARARA_SSH_KEEP_TERM",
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
/// would race with other tests. Gives what they read, and the warnings.
#[cfg(unix)]
fn child(set: &[(&str, OsString)]) -> (String, String) {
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
	let read = read.unwrap_or_else(|| panic!("{stdout}")).0.to_owned();
	let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
	(read, stderr)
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
	assert_eq!(child(&[]).0, "None None");
	for name in ["ARARA_THEME", "POOPTERM_THEME"] {
		assert_eq!(
			child(&[(name, "nord".into())]).0,
			r#"Some("nord") Some("nord")"#
		);
	}
	let both = [
		("ARARA_THEME", "nord".into()),
		("POOPTERM_THEME", "bark".into()),
	];
	assert_eq!(child(&both).0, r#"Some("nord") Some("nord")"#);
}

/// The child reads the variable twice; an old name is worth one line.
#[cfg(unix)]
#[test]
fn an_old_name_is_warned_about_once() {
	let old = ("POOPTERM_THEME", OsString::from("nord"));
	assert_eq!(
		child(std::slice::from_ref(&old)).1,
		"arara: POOPTERM_THEME is now ARARA_THEME; the old name still works\n"
	);
	// Emptied is set, too.
	let emptied = ("POOPTERM_THEME", OsString::new());
	assert_eq!(child(&[emptied]).1.lines().count(), 1);
	// Whoever set the new name has read the news, and may share the rest of
	// their environment with an older release.
	assert_eq!(child(&[old, ("ARARA_THEME", "bark".into())]).1, "");
	assert_eq!(child(&[("ARARA_THEME", "nord".into())]).1, "");
	assert_eq!(child(&[]).1, "");
}

/// Each old name gets its own line, also when a shell's variables and not
/// the process's are looked through.
#[test]
fn every_old_name_is_warned_about_by_itself() {
	for name in ["ARARA_TEST_ONE", "ARARA_TEST_TWO"] {
		let old = name.replace("ARARA_", "POOPTERM_");
		for _ in 0..3 {
			assert_eq!(found(name, &[(&old, "x")]).as_deref(), Some("x"));
		}
		assert_eq!(found(name, &[(name, "x")]).as_deref(), Some("x"));
		let line = format!("{old} is now {name}; the old name still works");
		let kept = crate::warnings::recent().0;
		assert_eq!(kept.iter().filter(|kept| kept.text == line).count(), 1);
	}
	assert_eq!(found("ARARA_TEST_THREE", &[]), None);
	let kept = crate::warnings::recent().0;
	assert!(!kept.iter().any(|kept| kept.text.contains("TEST_THREE")));
}

/// A value that is not UTF-8 is a path's bytes to `os` and nothing to
/// `text`, which does not turn to the old name for it either.
#[cfg(unix)]
#[test]
fn a_value_that_is_not_text_is_no_text() {
	use std::os::unix::ffi::OsStringExt;
	let bytes = OsString::from_vec(b"\xff".to_vec());
	let set = [("ARARA_THEME", bytes), ("POOPTERM_THEME", "bark".into())];
	assert_eq!(child(&set).0, r#"Some("\xFF") None"#);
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
