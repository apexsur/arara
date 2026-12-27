//! Tests from end to end of what changed for people's files: pasting ones
//! copied in a file manager, and a folder that gets Arara's name.
use crate::{
	clipboard_files::files,
	config::{Preferences, value},
	input::paste::{copied_files, paste_bytes},
	scratch_tests::Scratch,
	user_dirs::{USER, rename_old},
};
use std::{cell::Cell, fs, io, path::PathBuf};

/// What Paste types with `list` on a Wayland clipboard as addresses.
fn pasted(list: &str) -> Option<String> {
	let helper = |program: &str, args: &[&str]| match (program, args.last()) {
		("wl-paste", Some(&"--list-types")) => Ok("text/plain\ntext/uri-list\n".to_owned()),
		("wl-paste", Some(&"text/uri-list")) => Ok(list.to_owned()),
		_ => Err(io::Error::from(io::ErrorKind::NotFound)),
	};
	copied_files(&files(true, &helper))
}

#[test]
fn copied_files_are_pasted_as_whole_quoted_paths() {
	for (list, typed) in [
		("file:///home/ana/a.txt", "'/home/ana/a.txt' "),
		(
			"file:///home/ana/my%20photo.png",
			"'/home/ana/my photo.png' ",
		),
		("file:///a\r\nfile:///b\r\n", "'/a' '/b' "),
		("file:///it%27s", "'/it'\\''s' "),
		("file:///a%5Cb", "'/a'\\\\'b' "),
		("file:///$(reboot)", "'/$(reboot)' "),
		("file:///caf%C3%A9;ls", "'/café;ls' "),
	] {
		assert_eq!(pasted(list).as_deref(), Some(typed), "{list}");
	}
}

#[test]
fn a_name_that_would_press_a_key_is_never_typed() {
	for list in [
		"file:///a%0Arm%20-rf",
		"file:///a%0D",
		"file:///a%1B%5B201~",
		"file:///a%00b",
		"file:///a%7F",
	] {
		assert_eq!(pasted(list), None, "{list}");
	}
	// The others copied with it still are.
	assert_eq!(pasted("file:///a%0A\nfile:///b").as_deref(), Some("'/b' "));
}

#[test]
fn what_is_no_file_leaves_the_clipboards_text_to_be_pasted() {
	for list in ["", "\r\n", "https://example.com/", "file://server/share/x"] {
		assert_eq!(pasted(list), None, "{list:?}");
	}
	assert_eq!(copied_files(&[]), None);
	assert_eq!(copied_files(&[PathBuf::from("relative")]), None);
}

#[test]
fn pasted_paths_go_to_the_shell_as_one_paste() {
	let typed = pasted("file:///a\nfile:///b%20c").unwrap();
	assert_eq!(paste_bytes(&typed, false), b"'/a' '/b c' ");
	assert_eq!(paste_bytes(&typed, true), b"\x1b[200~'/a' '/b c' \x1b[201~");
}

#[test]
fn the_clipboard_is_asked_for_its_types_before_any_file() {
	let asked = Cell::new(0);
	let helper = |_: &str, args: &[&str]| {
		asked.set(asked.get() + 1);
		match args.last() {
			Some(&"--list-types") => Ok("image/png\n".to_owned()),
			other => panic!("asked for {other:?}"),
		}
	};
	assert!(files(true, &helper).is_empty());
	assert_eq!(asked.get(), 1, "a picture is not fetched");
}

#[test]
fn a_real_file_copied_can_be_opened_by_the_path_pasted() {
	let base = Scratch::new("paste", "real");
	let file = base.join("it's a \"test\" 100%.txt");
	fs::write(&file, b"here").unwrap();
	let address: String = file
		.to_str()
		.unwrap()
		.bytes()
		.map(|byte| match byte {
			b'/' | b'.' | b'-' | b'_' => (byte as char).to_string(),
			byte if byte.is_ascii_alphanumeric() => (byte as char).to_string(),
			byte => format!("%{byte:02X}"),
		})
		.collect();
	let typed = pasted(&format!("file://{address}")).unwrap();
	let shell = std::process::Command::new("sh")
		.args(["-c", &format!("cat {typed}")])
		.output()
		.unwrap();
	assert_eq!(shell.stdout, b"here", "{typed}");
}

#[test]
fn an_old_folder_is_found_renamed_and_found_again() {
	let base = Scratch::new("folders", "found");
	let old = base.join("poopterm");
	fs::create_dir(&old).unwrap();
	fs::write(old.join("config.toml"), "theme = \"nord\"\n").unwrap();
	assert_eq!(USER.inside(&base), old, "in use until it is renamed");
	let new = rename_old(&USER.inside(&base)).unwrap().unwrap();
	assert_eq!(USER.inside(&base), new);
	assert_eq!(new, base.join("arara"));
	let text = fs::read_to_string(new.join("config.toml")).unwrap();
	assert_eq!(value(&text, "theme").as_deref(), Some("nord"));
	assert_eq!(rename_old(&USER.inside(&base)).unwrap(), None, "once");
}

#[test]
fn a_folder_that_cannot_be_renamed_stays_in_use() {
	use std::os::unix::fs::PermissionsExt;
	let base = Scratch::new("folders", "locked");
	let old = base.join("poopterm");
	fs::create_dir(&old).unwrap();
	let mode = |mode| fs::set_permissions(&*base, fs::Permissions::from_mode(mode)).unwrap();
	mode(0o500);
	let renamed = rename_old(&old);
	mode(0o700);
	// Root may write anywhere.
	if renamed.is_err() {
		assert_eq!(USER.inside(&base), old);
		assert!(old.is_dir());
	}
}

#[test]
fn an_old_config_opens_in_harpia_with_its_own_choices_kept() {
	for (text, style) in [
		("", "harpia"),
		("chrome_style = \"flat\"\n", "harpia"),
		("chrome_style = \"bevel\"\n", "harpia"),
		("chrome_style = \"minimal\"\n", "minimal"),
	] {
		let read = Preferences::parse(&format!("{text}padding = 4\nshow_tabs = false\n"));
		assert_eq!(read.chrome_style.name(), style, "{text}");
		assert_eq!(read.padding, 4, "{text}");
		assert!(!read.show_tabs, "{text}");
		assert!(!read.blocks, "{text}");
	}
}
