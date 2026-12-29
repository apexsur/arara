//! The macOS app menu's About item, pointed at our own About page instead
//! of AppKit's generic panel, so both show the same name, version,
//! codename, notices and links; and the Settings item, which winit's menu
//! lacks, so Settings stays in reach with the menu button hidden.
// Calls into C or the kernel; docs/unsafe.md lists each block.
#![allow(unsafe_code)]
// Messages still share blocks until the Metal renderer work wraps each.
#![expect(clippy::multiple_unsafe_ops_per_block)]
use crate::objc::{self, Object, Raw, Sel, sel};
use std::{
	ffi::CStr,
	sync::{Mutex, OnceLock},
};

/// What winit's About item sends to show AppKit's panel.
const STANDARD: &CStr = c"orderFrontStandardAboutPanel:";
/// What it sends once it is ours.
const OURS: &CStr = c"araraShowAbout:";

/// What the Settings item sends.
const SETTINGS: &CStr = c"araraShowSettings:";

/// What choosing the item runs: the app's request to show its page.
type Wake = Box<dyn Fn() + Send>;

static WAKE: Mutex<Option<Wake>> = Mutex::new(None);
static WAKE_SETTINGS: Mutex<Option<Wake>> = Mutex::new(None);

fn set_wake(slot: &Mutex<Option<Wake>>, wake: Option<Wake>) {
	*slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = wake;
}

/// Runs the callback installed in `slot`, if any.
fn run(slot: &Mutex<Option<Wake>>) {
	if let Some(wake) = &*slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) {
		wake();
	}
}

/// Our action for About.
extern "C" fn show_about(_receiver: Raw, _selector: Sel, _sender: Raw) {
	run(&WAKE);
}

/// Our action for Settings.
extern "C" fn show_settings(_receiver: Raw, _selector: Sel, _sender: Raw) {
	run(&WAKE_SETTINGS);
}

/// The object the item sends our action to, made once. Menu items do not
/// retain their targets, so it lives for the whole process.
fn target() -> Option<Raw> {
	static TARGET: OnceLock<Option<usize>> = OnceLock::new();
	kept(&TARGET, c"AraraAboutTarget", OURS, show_about)
}

/// The same for the Settings item.
fn settings_target() -> Option<Raw> {
	static TARGET: OnceLock<Option<usize>> = OnceLock::new();
	kept(&TARGET, c"AraraSettingsTarget", SETTINGS, show_settings)
}

/// The object in `kept`, made on first use: one of a class called `name`
/// that answers `selector` with `action`.
fn kept(
	kept: &OnceLock<Option<usize>>,
	name: &'static CStr,
	selector: &CStr,
	action: objc::Action,
) -> Option<Raw> {
	let made = kept.get_or_init(|| {
		let class = objc::action_class(name, selector, action).ok()?;
		// SAFETY: the class descends from `NSObject` and `init` takes nothing.
		let target = unsafe { class.instance() }?;
		let raw = target.raw();
		std::mem::forget(target);
		Some(raw as usize)
	});
	made.map(|address| address as Raw)
}

/// Points every item of `menu` and its submenus that shows AppKit's About
/// panel, or already ours, at our page; whether there was one.
///
/// # Safety
///
/// `menu` is an `NSMenu`.
unsafe fn redirect(menu: &Object) -> bool {
	let Some(target) = target() else {
		return false;
	};
	let (standard, ours) = (sel(STANDARD), sel(OURS));
	// SAFETY: an `NSMenu` answers `numberOfItems` with an `NSInteger`.
	let count: isize = unsafe { menu.send(c"numberOfItems", ()) };
	let mut found = false;
	for index in 0..count {
		// SAFETY: `itemAtIndex:` takes an index below the count and returns
		// an `NSMenuItem`, which answers `action`, `submenu`, `setTarget:`
		// and `setAction:` as called.
		unsafe {
			let Some(item) = Object::retained(menu.send(c"itemAtIndex:", (index,))) else {
				continue;
			};
			let action: Sel = item.send(c"action", ());
			if action == standard || action == ours {
				let () = item.send(c"setTarget:", (target,));
				let () = item.send(c"setAction:", (ours,));
				found = true;
			}
			if let Some(submenu) = Object::retained(item.send(c"submenu", ())) {
				found |= redirect(&submenu);
			}
		}
	}
	found
}

/// Adds "Settings…" to the app menu, the first of the menu bar `bar`: where
/// Mac apps have it, below About and a line, or at the top without About.
/// Whether the menu has it now; it is added only once.
///
/// The item shows no shortcut: AppKit would take that chord before the
/// window sees it, also once it is bound to something else.
///
/// # Safety
///
/// `bar` is an `NSMenu`.
unsafe fn add_settings(bar: &Object) -> bool {
	let (standard, ours, settings) = (sel(STANDARD), sel(OURS), sel(SETTINGS));
	// SAFETY: the bar and its first submenu are `NSMenu`s, which answer
	// `numberOfItems` with an `NSInteger` and return an `NSMenuItem` for an
	// index below it. `alloc` returns an item the caller owns, which
	// `initWithTitle:action:keyEquivalent:` initializes from two strings
	// and a selector. `separatorItem` returns an autoreleased item, and
	// `insertItem:atIndex:` retains an item put at an index up to the count.
	unsafe {
		if bar.send::<isize>(c"numberOfItems", ()) == 0 {
			return false;
		}
		let Some(menu) = Object::retained(bar.send(c"itemAtIndex:", (0isize,)))
			.and_then(|first| Object::retained(first.send(c"submenu", ())))
		else {
			return false;
		};
		let mut about = None;
		for index in 0..menu.send::<isize>(c"numberOfItems", ()) {
			let Some(item) = Object::retained(menu.send(c"itemAtIndex:", (index,))) else {
				continue;
			};
			let action: Sel = item.send(c"action", ());
			if action == settings {
				return true;
			}
			if action == standard || action == ours {
				about = Some(index);
			}
		}
		let (Some(target), Some(title), Some(none), Ok(class)) = (
			settings_target(),
			objc::string("Settings…"),
			objc::string(""),
			objc::class(c"NSMenuItem"),
		) else {
			return false;
		};
		let Some(item) = Object::owned(objc::Arguments::send(
			(title.raw(), settings, none.raw()),
			class.send(c"alloc", ()),
			sel(c"initWithTitle:action:keyEquivalent:"),
		)) else {
			return false;
		};
		let () = item.send(c"setTarget:", (target,));
		let place = about.map_or(0, |about| {
			let line: Raw = class.send(c"separatorItem", ());
			let () = menu.send(c"insertItem:atIndex:", (line, about + 1));
			about + 2
		});
		let () = menu.send(c"insertItem:atIndex:", (item.raw(), place));
	}
	true
}

/// The application's menu bar, once it launched. Call it on the main thread.
fn menu_bar() -> Option<Object> {
	let application = objc::class(c"NSApplication").ok()?;
	// SAFETY: `sharedApplication` returns the application, on the main
	// thread as the caller vouches, and `mainMenu` its `NSMenu` or nil.
	unsafe {
		let application: Raw = application.send(c"sharedApplication", ());
		let menu: Raw = objc::Arguments::send((), application, sel(c"mainMenu"));
		Object::retained(menu)
	}
}

/// Points the app menu's About item at `show`, which should open our
/// About page; whether the menu had one. Call it on the main thread once
/// the application has launched and built its menu.
pub(crate) fn show_about_with(show: impl Fn() + Send + 'static) -> bool {
	set_wake(&WAKE, Some(Box::new(show)));
	// SAFETY: the menu bar is an `NSMenu`.
	menu_bar().is_some_and(|bar| unsafe { redirect(&bar) })
}

/// Gives the app menu a Settings item that runs `show`, which should open
/// Settings; whether it has one now. Call it as [`show_about_with`].
pub(crate) fn show_settings_with(show: impl Fn() + Send + 'static) -> bool {
	set_wake(&WAKE_SETTINGS, Some(Box::new(show)));
	// SAFETY: the menu bar is an `NSMenu`.
	menu_bar().is_some_and(|bar| unsafe { add_settings(&bar) })
}

#[cfg(test)]
#[path = "about_menu_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "settings_menu_tests.rs"]
mod settings_tests;
