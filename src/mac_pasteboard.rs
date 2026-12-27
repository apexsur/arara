//! The files on the macOS pasteboard. `pbpaste` gives only text, which for
//! files copied in Finder is their names, so their paths are asked of the
//! pasteboard itself.
// Calls into C or the kernel; docs/unsafe.md lists each block.
#![allow(unsafe_code)]
use crate::objc::{Missing, Object, Pool, Raw, class, string, text};
use std::path::PathBuf;

/// The files copied last, in order; none when it was anything else.
pub(crate) fn files() -> Vec<PathBuf> {
	let _pool = Pool::new();
	let Ok(pasteboard) = class(c"NSPasteboard") else {
		return Vec::new();
	};
	// SAFETY: a class method that takes nothing and returns the pasteboard.
	let general: Raw = unsafe { pasteboard.send(c"generalPasteboard", ()) };
	// SAFETY: an object, or nil.
	let general = unsafe { Object::retained(general) };
	// SAFETY: an `NSPasteboard`.
	general.map_or_else(Vec::new, |general| unsafe { files_on(&general) })
}

/// The files on `pasteboard`, one for each item that is a file.
///
/// # Safety
///
/// `pasteboard` is an `NSPasteboard`.
unsafe fn files_on(pasteboard: &Object) -> Vec<PathBuf> {
	// SAFETY: returns an array of the items, or nil when it cannot be read.
	let items: Raw = unsafe { pasteboard.send(c"pasteboardItems", ()) };
	// SAFETY: an object, or nil.
	let items = unsafe { Object::retained(items) };
	let (Some(items), Some(kind)) = (items, string("public.file-url")) else {
		return Vec::new();
	};
	// SAFETY: an `NSArray` answers `count` with an `NSUInteger`.
	let count: usize = unsafe { items.send(c"count", ()) };
	let path = |index: usize| {
		// SAFETY: `objectAtIndex:` takes an index below the count.
		let item: Raw = unsafe { items.send(c"objectAtIndex:", (index,)) };
		// SAFETY: an `NSPasteboardItem`.
		let item = unsafe { Object::retained(item) }?;
		// SAFETY: takes a type's name, returns the item as an `NSString` or nil.
		let address: Raw = unsafe { item.send(c"stringForType:", (kind.raw(),)) };
		// SAFETY: an object, or nil.
		let address = unsafe { Object::retained(address) }?;
		// SAFETY: an `NSString`.
		unsafe { path_of(&address) }.ok().flatten()
	};
	(0..count).filter_map(path).collect()
}

/// The path of the file at `address`. Finder's addresses can name a file by
/// its number (`file:///.file/id=…`), which only `NSURL` turns into a path.
///
/// # Safety
///
/// `address` is an `NSString`.
unsafe fn path_of(address: &Object) -> Result<Option<PathBuf>, Missing> {
	// SAFETY: `URLWithString:` takes a string and returns an `NSURL` or nil.
	let url: Raw = unsafe { class(c"NSURL")?.send(c"URLWithString:", (address.raw(),)) };
	// SAFETY: an object, or nil.
	let Some(url) = (unsafe { Object::retained(url) }) else {
		return Ok(None);
	};
	// SAFETY: an `NSURL` returns one with a path, or nil if it is no file's.
	let url: Raw = unsafe { url.send(c"filePathURL", ()) };
	// SAFETY: an object, or nil.
	let Some(url) = (unsafe { Object::retained(url) }) else {
		return Ok(None);
	};
	// SAFETY: returns an `NSString`, or nil.
	let path: Raw = unsafe { url.send(c"path", ()) };
	// SAFETY: an object, or nil.
	let path = unsafe { Object::retained(path) };
	// SAFETY: an `NSString`.
	Ok(path.map(|path| PathBuf::from(unsafe { text(&path) })))
}

#[cfg(test)]
#[path = "mac_pasteboard_tests.rs"]
mod tests;
