//! Which key of the keyboard types a character on the current macOS
//! keyboard layout: hot keys are registered by the key's own number.
// Calls into C or the kernel; docs/unsafe.md lists each block.
#![allow(unsafe_code)]
use std::{
	ffi::c_void,
	ptr,
	sync::{Mutex, MutexGuard, PoisonError},
};

/// The input source calls are not made for several threads at once.
static ALONE: Mutex<()> = Mutex::new(());

type Ref = *const c_void;

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
	static kTISPropertyUnicodeKeyLayoutData: Ref;
	safe fn TISCopyCurrentASCIICapableKeyboardLayoutInputSource() -> Ref;
	fn TISGetInputSourceProperty(source: Ref, property: Ref) -> Ref;
	safe fn LMGetKbdType() -> u8;
	fn UCKeyTranslate(
		layout: *const u8,
		code: u16,
		action: u16,
		mods: u32,
		keyboard: u32,
		options: u32,
		dead: *mut u32,
		room: usize,
		length: *mut usize,
		text: *mut u16,
	) -> i32;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
	fn CFDataGetBytePtr(data: Ref) -> *const u8;
	fn CFRelease(object: Ref);
}

/// Keys with the same number on every layout, by their names in bindings.
const NAMED: [(&str, u16); 11] = [
	("enter", 36),
	("tab", 48),
	("space", 49),
	("home", 115),
	("pageup", 116),
	("end", 119),
	("pagedown", 121),
	("left", 123),
	("right", 124),
	("down", 125),
	("up", 126),
];

/// The keys that type characters are numbered below this.
const LETTERS: u16 = 51;
/// `UCKeyTranslate` for a key being displayed, without dead keys.
const DISPLAY: u16 = 3;
const NO_DEAD_KEYS: u32 = 1;

/// The number of the key that a binding calls `name`: a key's name, or the
/// character it types alone or, failing that, with Shift.
pub(crate) fn code(name: &str) -> Option<u16> {
	if let Some(&(_, code)) = NAMED.iter().find(|named| named.0 == name) {
		return Some(code);
	}
	let wanted = if name == "plus" { "+" } else { name };
	let layout = Layout::current()?;
	let typing = |shift| (0..LETTERS).find(|&code| layout.types(code, shift) == wanted);
	typing(false).or_else(|| typing(true))
}

/// A keyboard layout and its table, which lives as long as it does.
struct Layout {
	source: Ref,
	table: *const u8,
	_alone: MutexGuard<'static, ()>,
}

impl Layout {
	/// The layout in use, or the one last used that types Latin letters.
	fn current() -> Option<Self> {
		let alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
		let source = TISCopyCurrentASCIICapableKeyboardLayoutInputSource();
		if source.is_null() {
			return None;
		}
		let mut layout = Self {
			source,
			table: ptr::null(),
			_alone: alone,
		};
		// SAFETY: a constant of the framework.
		let property = unsafe { kTISPropertyUnicodeKeyLayoutData };
		// SAFETY: a live input source; returns a `CFData` it owns, or null.
		let data = unsafe { TISGetInputSourceProperty(source, property) };
		if !data.is_null() {
			// SAFETY: a live `CFData`, checked above.
			layout.table = unsafe { CFDataGetBytePtr(data) };
		}
		(!layout.table.is_null()).then_some(layout)
	}

	/// What key `code` types, in lower case; empty for nothing.
	fn types(&self, code: u16, shift: bool) -> String {
		let mut text = [0_u16; 4];
		let (mut dead, mut length) = (0, 0);
		// SAFETY: the table is the layout's own, alive while `source` is; the
		// state, the length and the text are ours, `text` as long as said.
		let status = unsafe {
			UCKeyTranslate(
				self.table,
				code,
				DISPLAY,
				if shift { 2 } else { 0 },
				u32::from(LMGetKbdType()),
				NO_DEAD_KEYS,
				&mut dead,
				text.len(),
				&mut length,
				text.as_mut_ptr(),
			)
		};
		let typed = text.get(..length).filter(|_| status == 0);
		String::from_utf16_lossy(typed.unwrap_or_default()).to_lowercase()
	}
}

impl Drop for Layout {
	fn drop(&mut self) {
		// SAFETY: a copy we own, released only here.
		unsafe { CFRelease(self.source) };
	}
}

#[cfg(test)]
#[path = "mac_layout_tests.rs"]
mod tests;
