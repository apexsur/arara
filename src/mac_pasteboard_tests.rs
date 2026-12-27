//! Tests of reading files from a pasteboard, on one of their own that no
//! other program sees: the user's clipboard is never read or written.
use super::files_on;
use crate::objc::{Object, Pool, Raw, class, string};
use std::path::{Path, PathBuf};

/// A pasteboard of this test's own, let go when dropped.
struct Board(Object);

impl Board {
	/// One holding an item for each of `items`, a type and its text.
	fn holding(items: &[(&str, &str)]) -> Self {
		let list = new(c"NSMutableArray");
		for (kind, content) in items {
			let item = new(c"NSPasteboardItem");
			let (kind, content) = (string(kind).unwrap(), string(content).unwrap());
			// SAFETY: takes the text and its type's name, returns a BOOL.
			let set: i8 = unsafe { item.send(c"setString:forType:", (content.raw(), kind.raw())) };
			assert_ne!(set, 0);
			// SAFETY: a mutable array takes any object.
			let () = unsafe { list.send(c"addObject:", (item.raw(),)) };
		}
		let class = class(c"NSPasteboard").unwrap();
		// SAFETY: takes nothing and returns a new pasteboard.
		let board: Raw = unsafe { class.send(c"pasteboardWithUniqueName", ()) };
		// SAFETY: an object.
		let board = unsafe { Object::retained(board) }.unwrap();
		// SAFETY: takes nothing and returns the change count.
		let _: isize = unsafe { board.send(c"clearContents", ()) };
		// SAFETY: takes an array of pasteboard items, returns a BOOL.
		let written: i8 = unsafe { board.send(c"writeObjects:", (list.raw(),)) };
		assert!(written != 0 || items.is_empty());
		Self(board)
	}

	fn files(&self) -> Vec<PathBuf> {
		// SAFETY: an `NSPasteboard`.
		unsafe { files_on(&self.0) }
	}
}

impl Drop for Board {
	fn drop(&mut self) {
		// SAFETY: takes nothing; the pasteboard is not used again.
		let () = unsafe { self.0.send(c"releaseGlobally", ()) };
	}
}

fn new(name: &'static std::ffi::CStr) -> Object {
	// SAFETY: both classes used descend from `NSObject` and need no arguments.
	unsafe { class(name).unwrap().instance() }.unwrap()
}

/// The address of `path`; by the file's number if `numbered`, as Finder's.
fn address(path: &Path, numbered: bool) -> String {
	let path = string(path.to_str().unwrap()).unwrap();
	let class = class(c"NSURL").unwrap();
	// SAFETY: takes a string and returns an `NSURL`.
	let url: Raw = unsafe { class.send(c"fileURLWithPath:", (path.raw(),)) };
	// SAFETY: an object.
	let mut url = unsafe { Object::retained(url) }.unwrap();
	if numbered {
		// SAFETY: takes nothing and returns an `NSURL` for a file that exists.
		let other: Raw = unsafe { url.send(c"fileReferenceURL", ()) };
		// SAFETY: an object.
		url = unsafe { Object::retained(other) }.unwrap();
	}
	// SAFETY: takes nothing and returns an `NSString`.
	let text: Raw = unsafe { url.send(c"absoluteString", ()) };
	// SAFETY: an object.
	let text = unsafe { Object::retained(text) }.unwrap();
	// SAFETY: an `NSString`.
	unsafe { crate::objc::text(&text) }
}

#[test]
fn copied_files_give_their_whole_paths_in_order() {
	let _pool = Pool::new();
	let names = ["/tmp/one.txt", "/tmp/my photo e\u{301}.png", "/tmp/50%.txt"];
	let addresses = names.map(|name| address(Path::new(name), false));
	let items: Vec<_> = (addresses.iter())
		.map(|one| ("public.file-url", one.as_str()))
		.collect();
	assert_eq!(Board::holding(&items).files(), names.map(PathBuf::from));
}

#[test]
fn a_file_named_by_its_number_gives_its_path_too() {
	let _pool = Pool::new();
	let file = std::env::temp_dir().join(format!("arara numbered {}", std::process::id()));
	std::fs::write(&file, "x").unwrap();
	let address = address(&file, true);
	assert!(address.contains("/.file/id="), "{address}");
	let found = Board::holding(&[("public.file-url", &address)]).files();
	let real = std::fs::canonicalize(&file).unwrap();
	std::fs::remove_file(&file).unwrap();
	assert_eq!(found.len(), 1);
	assert!(found[0] == real || found[0] == file, "{found:?}");
}

#[test]
fn text_links_and_an_empty_pasteboard_hold_no_files() {
	let _pool = Pool::new();
	for items in [
		&[][..],
		&[("public.utf8-plain-text", "/etc/hosts")],
		&[("public.url", "https://example.com/a")],
		&[("public.file-url", "https://example.com/a")],
		&[("public.file-url", "")],
	] {
		assert_eq!(
			Board::holding(items).files(),
			Vec::<PathBuf>::new(),
			"{items:?}"
		);
	}
}

#[test]
fn what_is_no_file_among_files_is_passed_over() {
	let _pool = Pool::new();
	let items = [
		("public.utf8-plain-text", "note"),
		("public.file-url", "file:///tmp/a"),
	];
	assert_eq!(Board::holding(&items).files(), [PathBuf::from("/tmp/a")]);
}
