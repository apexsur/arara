//! A key chord that works while another app is in front, for summoning
//! Arara: Carbon's hot keys, which need no permission, unlike watching the
//! keyboard, and take the chord away from the app in front.
// Calls into C or the kernel; docs/unsafe.md lists each block.
#![allow(unsafe_code)]
use crate::input::{keys::Modifiers, shortcuts::Shortcut};
use std::{
	ffi::c_void,
	ptr::{self, NonNull},
	sync::{Mutex, OnceLock},
};

type Ref = *mut c_void;
type Handler = extern "C" fn(Ref, Ref, Ref) -> i32;

#[repr(C)]
struct EventType {
	class: u32,
	kind: u32,
}

#[repr(C)]
struct HotKeyId {
	signature: u32,
	id: u32,
}

/// The class of keyboard events, `keyb`, and the kind for a hot key's press.
const PRESSED: EventType = EventType {
	class: u32::from_be_bytes(*b"keyb"),
	kind: 5,
};
/// `RegisterEventHotKey`'s error for a chord that is registered already.
const TAKEN: i32 = -9878;

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
	safe fn GetApplicationEventTarget() -> Ref;
	fn InstallEventHandler(
		target: Ref,
		handler: Handler,
		count: usize,
		list: *const EventType,
		data: Ref,
		made: *mut Ref,
	) -> i32;
	fn RegisterEventHotKey(
		code: u32,
		mods: u32,
		id: HotKeyId,
		target: Ref,
		options: u32,
		made: *mut Ref,
	) -> i32;
	fn UnregisterEventHotKey(key: Ref) -> i32;
}

/// What a press runs: the app's request to come forward.
type Wake = Box<dyn Fn() + Send>;

static WAKE: Mutex<Option<Wake>> = Mutex::new(None);

/// Runs `wake` at each press of a registered chord, instead of what ran
/// before.
pub(crate) fn wake_with(wake: impl Fn() + Send + 'static) {
	*WAKE.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(Box::new(wake));
}

extern "C" fn pressed(_next: Ref, _event: Ref, _data: Ref) -> i32 {
	if let Some(wake) = &*WAKE.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) {
		wake();
	}
	0
}

/// Has the application's events call [`pressed`], once.
fn listen() -> bool {
	static LISTENING: OnceLock<bool> = OnceLock::new();
	*LISTENING.get_or_init(|| {
		// SAFETY: the target is the application's own; one event type is
		// passed and read before the call returns; the handler has the type
		// asked for and lives as long as the process, no handle is wanted.
		let status = unsafe {
			InstallEventHandler(
				GetApplicationEventTarget(),
				pressed,
				1,
				&PRESSED,
				ptr::null_mut(),
				ptr::null_mut(),
			)
		};
		status == 0
	})
}

/// Why a chord could not be registered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Problem {
	/// The current keyboard layout has no such key.
	NoKey,
	/// Another app has it.
	Taken,
	/// The system said no, with this error.
	Refused(i32),
}

impl std::fmt::Display for Problem {
	fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
		match self {
			Self::NoKey => f.write_str("this keyboard has no such key"),
			Self::Taken => f.write_str("another app uses it"),
			Self::Refused(error) => write!(f, "macOS refused it ({error})"),
		}
	}
}

/// A registered chord, given back when dropped.
#[derive(Debug)]
pub(crate) struct HotKey(NonNull<c_void>);

impl HotKey {
	/// Registers `chord` on the current keyboard layout. Call it on the
	/// main thread, where its presses arrive.
	pub(crate) fn register(chord: &Shortcut) -> Result<Self, Problem> {
		let code = crate::mac_layout::code(chord.key()).ok_or(Problem::NoKey)?;
		if !listen() {
			return Err(Problem::Refused(0));
		}
		let id = HotKeyId {
			signature: u32::from_be_bytes(*b"arar"),
			id: 1,
		};
		let mut made = ptr::null_mut();
		// SAFETY: takes plain numbers and the application's event target, and
		// writes the new key into a pointer of ours.
		let status = unsafe {
			RegisterEventHotKey(
				u32::from(code),
				mask(chord.mods()),
				id,
				GetApplicationEventTarget(),
				0,
				&mut made,
			)
		};
		match (status, NonNull::new(made)) {
			(0, Some(key)) => Ok(Self(key)),
			(TAKEN, _) => Err(Problem::Taken),
			(error, _) => Err(Problem::Refused(error)),
		}
	}
}

impl Drop for HotKey {
	fn drop(&mut self) {
		// SAFETY: registered by `register`, and unregistered only here.
		unsafe { UnregisterEventHotKey(self.0.as_ptr()) };
	}
}

/// `mods` as Carbon counts them.
fn mask(mods: Modifiers) -> u32 {
	let bit = |held: bool, bit: u32| u32::from(held) << bit;
	bit(mods.super_key, 8) | bit(mods.shift, 9) | bit(mods.alt, 11) | bit(mods.ctrl, 12)
}

#[cfg(test)]
#[path = "mac_hotkey_tests.rs"]
mod tests;
