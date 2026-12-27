//! Tests of finding copied files through clipboard helpers, on what the
//! helpers print for file managers, browsers and text editors.
use super::{files, local_files};
use std::{cell::RefCell, io, path::PathBuf};

/// A clipboard helper that offers `types` with their contents, or is not
/// installed; and every command asked of it.
struct Helper {
	name: &'static str,
	types: Vec<(&'static str, &'static str)>,
	asked: RefCell<Vec<String>>,
}

impl Helper {
	fn new(name: &'static str, types: &[(&'static str, &'static str)]) -> Self {
		Self {
			name,
			types: types.to_vec(),
			asked: RefCell::default(),
		}
	}

	fn run(&self, program: &str, args: &[&str]) -> io::Result<String> {
		let asked = format!("{program} {}", args.join(" "));
		self.asked.borrow_mut().push(asked);
		if program != self.name {
			return Err(io::ErrorKind::NotFound.into());
		}
		let kind = args.last().unwrap();
		if matches!(*kind, "--list-types" | "TARGETS") {
			let names: Vec<&str> = self.types.iter().map(|one| one.0).collect();
			return Ok(names.join("\n") + "\n");
		}
		let found = self.types.iter().find(|one| one.0 == *kind);
		found
			.map(|one| one.1.to_owned())
			.ok_or_else(|| io::Error::other("no such type"))
	}

	fn files(&self, wayland: bool) -> Vec<PathBuf> {
		files(wayland, &|program, args| self.run(program, args))
	}
}

fn paths(names: &[&str]) -> Vec<PathBuf> {
	names.iter().map(PathBuf::from).collect()
}

#[cfg(unix)]
#[test]
fn a_file_managers_list_gives_whole_paths_on_wayland_and_x11() {
	let types = [
		("text/plain;charset=utf-8", "notes.txt\nmy photo.png"),
		(
			"text/uri-list",
			"file:///home/ana/notes.txt\r\nfile:///home/ana/my%20photo.png\r\n",
		),
	];
	let expected = paths(&["/home/ana/notes.txt", "/home/ana/my photo.png"]);
	assert_eq!(Helper::new("wl-paste", &types).files(true), expected);
	assert_eq!(Helper::new("xclip", &types).files(false), expected);
	// Wayland without its helper, as under Xwayland, asks xclip.
	assert_eq!(Helper::new("xclip", &types).files(true), expected);
}

#[cfg(unix)]
#[test]
fn gnomes_own_list_is_read_when_it_is_the_only_one() {
	for first in ["copy", "cut"] {
		let list: &'static str = format!("{first}\nfile:///srv/a\nfile:///srv/b").leak();
		let helper = Helper::new("wl-paste", &[("x-special/gnome-copied-files", list)]);
		assert_eq!(helper.files(true), paths(&["/srv/a", "/srv/b"]), "{first}");
	}
}

#[test]
fn text_is_left_to_the_text_paste_and_asked_for_only_once() {
	let text = [("text/plain", "file:///etc/hosts"), ("UTF8_STRING", "x")];
	for (name, wayland) in [("wl-paste", true), ("xclip", false)] {
		let helper = Helper::new(name, &text);
		assert_eq!(helper.files(wayland), paths(&[]), "{name}");
		assert_eq!(helper.asked.borrow().len(), 1, "only the list of types");
	}
}

#[test]
fn no_helper_or_an_empty_clipboard_has_no_files() {
	for wayland in [true, false] {
		assert_eq!(Helper::new("xsel", &[]).files(wayland), paths(&[]));
		assert_eq!(Helper::new("wl-paste", &[]).files(wayland), paths(&[]));
		// Offered, then gone before it was read.
		let gone = |_: &str, args: &[&str]| match args.last() {
			Some(&"--list-types" | &"TARGETS") => Ok("text/uri-list".to_owned()),
			_ => Err(io::Error::other("gone")),
		};
		assert_eq!(files(wayland, &gone), paths(&[]));
	}
}

#[cfg(unix)]
#[test]
fn addresses_of_this_machine_are_files_and_all_others_are_not() {
	for (list, found) in [
		("file:///a", &["/a"][..]),
		("file:/a", &["/a"]),
		("file://localhost/a", &["/a"]),
		("file://zeta/a", &["/a"]),
		("file://zeta.example.com/a", &["/a"]),
		("file:///caf%C3%A9/%25", &["/café/%"]),
		("# a comment\n\nfile:///a\n", &["/a"]),
		("file://other/a", &[]),
		("https://example.com/a", &[]),
		("file://a", &[]),
		("file:a", &[]),
		("file:///bad%2", &[]),
		("file:///not%FFutf8", &[]),
		("/a", &[]),
		("", &[]),
	] {
		assert_eq!(local_files(list, "zeta"), paths(found), "{list}");
	}
}

#[test]
fn a_list_with_anything_but_local_files_is_not_pasted_in_part() {
	for other in ["https://example.com", "file://server/share", "trash:///x"] {
		for list in [format!("file:///a\n{other}"), format!("{other}\nfile:///a")] {
			assert_eq!(local_files(&list, "zeta"), paths(&[]), "{list}");
		}
	}
}
