//! Tests of the app menu's Settings item, on real `NSMenu`s: where it goes,
//! that it is there once, that it takes no chord, and that choosing it runs
//! the app's callback and not About's.
use super::tests::{action, counting, item, menu, menu_bar, nest, receiver, serial};
use super::{
	OURS, SETTINGS, STANDARD, WAKE, WAKE_SETTINGS, add_settings, redirect, set_wake, settings_target,
	target,
};
use crate::objc::{Object, Raw, Sel, sel, text};
use std::sync::{
	Arc,
	atomic::{AtomicUsize, Ordering},
};

/// The app menu: the submenu of the bar's first item.
fn app_menu(bar: &Object) -> Object {
	// SAFETY: the bar has a first item, which has a submenu.
	unsafe {
		let first = Object::retained(bar.send(c"itemAtIndex:", (0isize,))).unwrap();
		Object::retained(first.send(c"submenu", ())).unwrap()
	}
}

fn items(menu: &Object) -> Vec<Object> {
	// SAFETY: an `NSMenu` returns an item for each index below its count.
	unsafe {
		(0..menu.send::<isize>(c"numberOfItems", ()))
			.map(|index| Object::retained(menu.send(c"itemAtIndex:", (index,))).unwrap())
			.collect()
	}
}

/// The titles in `menu`, with a dash for a separating line.
fn titles(menu: &Object) -> Vec<String> {
	let title = |item: &Object| {
		// SAFETY: `isSeparatorItem` returns a `BOOL` and `title` a string.
		unsafe {
			if item.send::<crate::objc::Bool>(c"isSeparatorItem", ()) != 0 {
				return "-".to_owned();
			}
			text(&Object::retained(item.send(c"title", ())).unwrap())
		}
	};
	items(menu).iter().map(title).collect()
}

fn settings_item(menu: &Object) -> Object {
	let found = |item: &Object| action(item) == Some(sel(SETTINGS));
	items(menu).into_iter().find(found).unwrap()
}

fn add(bar: &Object) -> bool {
	// SAFETY: every test passes an `NSMenu`.
	unsafe { add_settings(bar) }
}

/// Chooses `item` as AppKit does: its action, sent to its target.
fn choose(item: &Object) {
	// SAFETY: the target lives for the whole process, and its action takes
	// the sender, an object.
	unsafe {
		let target = Object::retained(receiver(item)).unwrap();
		let _: Raw = target.send(
			c"performSelector:withObject:",
			(action(item).unwrap(), item.raw()),
		);
	}
}

#[test]
fn settings_goes_below_about_between_lines() {
	let (bar, _about) = menu_bar();
	assert!(add(&bar));
	assert_eq!(
		titles(&app_menu(&bar)),
		[
			"About arara",
			"-",
			"Settings…",
			"-",
			"Hide arara",
			"Quit arara"
		]
	);
}

#[test]
fn the_order_of_pointing_about_at_us_does_not_matter() {
	let (bar, about) = menu_bar();
	// SAFETY: an `NSMenu`.
	assert!(unsafe { redirect(&bar) });
	assert!(add(&bar));
	assert_eq!(titles(&app_menu(&bar))[2], "Settings…");
	assert_eq!(action(&about), Some(sel(OURS)));

	let (bar, about) = menu_bar();
	assert!(add(&bar));
	assert_eq!(action(&about), Some(sel(STANDARD)));
	// SAFETY: an `NSMenu`.
	assert!(unsafe { redirect(&bar) });
	assert_eq!(receiver(&about), target().unwrap());
	let settings = settings_item(&app_menu(&bar));
	assert_eq!(receiver(&settings), settings_target().unwrap());
}

#[test]
fn it_is_added_only_once() {
	let (bar, _about) = menu_bar();
	assert!(add(&bar));
	let once = titles(&app_menu(&bar));
	assert!(add(&bar));
	assert_eq!(titles(&app_menu(&bar)), once);
}

#[test]
fn without_about_it_comes_first() {
	let (bar, app) = (menu(), menu());
	nest(&item(&bar, "", None), &app);
	item(&app, "Quit arara", Some(sel(c"terminate:")));
	assert!(add(&bar));
	assert_eq!(titles(&app), ["Settings…", "Quit arara"]);
}

#[test]
fn an_empty_app_menu_gets_it_too() {
	let (bar, app) = (menu(), menu());
	nest(&item(&bar, "", None), &app);
	assert!(add(&bar));
	assert_eq!(titles(&app), ["Settings…"]);
}

#[test]
fn a_bar_without_an_app_menu_is_left_alone() {
	let bar = menu();
	assert!(!add(&bar));
	assert!(titles(&bar).is_empty());
	item(&bar, "Lonely", None);
	assert!(!add(&bar));
	assert_eq!(titles(&bar), ["Lonely"]);
}

#[test]
fn only_the_first_menu_of_the_bar_gets_it() {
	let (bar, _about) = menu_bar();
	let window = menu();
	nest(&item(&bar, "Window", None), &window);
	item(&window, "Minimize", Some(sel(c"performMiniaturize:")));
	assert!(add(&bar));
	assert_eq!(titles(&window), ["Minimize"]);
}

#[test]
fn it_takes_no_chord_from_the_window() {
	// With one, AppKit would keep it from the shortcuts, and from Settings
	// while it records a new one.
	let (bar, _about) = menu_bar();
	assert!(add(&bar));
	let settings = settings_item(&app_menu(&bar));
	// SAFETY: `keyEquivalent` returns a string and `isEnabled` a `BOOL`.
	unsafe {
		let chord = Object::retained(settings.send(c"keyEquivalent", ())).unwrap();
		assert_eq!(text(&chord), "");
		assert_ne!(settings.send::<crate::objc::Bool>(c"isEnabled", ()), 0);
	}
}

#[test]
fn choosing_it_opens_settings_and_not_about() {
	let _serial = serial();
	let (bar, about) = menu_bar();
	// SAFETY: an `NSMenu`.
	assert!(unsafe { redirect(&bar) });
	assert!(add(&bar));
	let settings = settings_item(&app_menu(&bar));
	// Before the app installs a callback, choosing it does nothing.
	set_wake(&WAKE, None);
	set_wake(&WAKE_SETTINGS, None);
	choose(&settings);
	let (opened, abouts) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
	set_wake(&WAKE_SETTINGS, Some(counting(&opened)));
	set_wake(&WAKE, Some(counting(&abouts)));
	choose(&settings);
	choose(&settings);
	let counts = || {
		(
			opened.load(Ordering::Relaxed),
			abouts.load(Ordering::Relaxed),
		)
	};
	assert_eq!(counts(), (2, 0));
	choose(&about);
	assert_eq!(counts(), (2, 1));
	set_wake(&WAKE, None);
	set_wake(&WAKE_SETTINGS, None);
}

#[test]
fn its_target_is_one_object_that_answers_only_its_action() {
	let raw = settings_target().unwrap();
	assert_eq!(settings_target(), Some(raw));
	assert_ne!(target(), Some(raw));
	// SAFETY: the target lives for the whole process.
	let object = unsafe { Object::retained(raw) }.unwrap();
	assert!(object.responds(SETTINGS));
	assert!(!object.responds(OURS));
	assert_ne!(sel(SETTINGS), Sel::NULL);
}

#[test]
fn it_follows_about_wherever_that_is_and_moves_nothing_else() {
	for others in 0..6usize {
		for place in 0..=others {
			let (bar, app) = (menu(), menu());
			nest(&item(&bar, "", None), &app);
			let mut expected = Vec::new();
			for index in 0..=others {
				if index == place {
					item(&app, "About arara", Some(sel(STANDARD)));
					expected.extend(["About arara", "-", "Settings…"].map(str::to_owned));
				} else {
					let title = format!("Item {index}");
					item(&app, &title, Some(sel(c"copy:")));
					expected.push(title);
				}
			}
			assert!(add(&bar));
			assert_eq!(titles(&app), expected, "About at {place} of {others}");
		}
	}
}

#[test]
fn of_two_about_items_it_follows_the_last() {
	let (bar, app) = (menu(), menu());
	nest(&item(&bar, "", None), &app);
	for title in ["About", "About arara"] {
		item(&app, title, Some(sel(STANDARD)));
	}
	assert!(add(&bar));
	assert_eq!(titles(&app), ["About", "About arara", "-", "Settings…"]);
	// SAFETY: an `NSMenu`.
	assert!(unsafe { redirect(&bar) });
	let abouts = items(&app).into_iter().take(2);
	assert!(
		abouts
			.map(|item| action(&item))
			.all(|sent| sent == Some(sel(OURS)))
	);
	assert_eq!(action(&settings_item(&app)), Some(sel(SETTINGS)));
}

#[test]
fn an_about_item_in_a_submenu_does_not_place_it() {
	let (bar, app, nested) = (menu(), menu(), menu());
	nest(&item(&bar, "", None), &app);
	nest(&item(&app, "More", None), &nested);
	item(&nested, "About arara", Some(sel(STANDARD)));
	assert!(add(&bar));
	assert_eq!(titles(&app), ["Settings…", "More"]);
	assert_eq!(titles(&nested), ["About arara"]);
}

#[test]
fn an_item_only_called_settings_is_not_taken_for_ours() {
	let (bar, app) = (menu(), menu());
	nest(&item(&bar, "", None), &app);
	let other = item(&app, "Settings…", Some(sel(c"showHelp:")));
	assert!(add(&bar));
	assert_eq!(titles(&app), ["Settings…", "Settings…"]);
	assert_eq!(action(&other), Some(sel(c"showHelp:")));
	assert_eq!(receiver(&other), crate::objc::NIL);
}

#[test]
fn it_still_works_once_the_menu_it_came_from_is_gone() {
	let _serial = serial();
	let (bar, about) = menu_bar();
	assert!(add(&bar));
	let settings = settings_item(&app_menu(&bar));
	// Items do not retain their targets, so ours must not go with the menu.
	drop((bar, about));
	let opened = Arc::new(AtomicUsize::new(0));
	set_wake(&WAKE_SETTINGS, Some(counting(&opened)));
	choose(&settings);
	assert_eq!(opened.load(Ordering::Relaxed), 1);
	set_wake(&WAKE_SETTINGS, None);
}

#[test]
fn a_callback_that_panicked_elsewhere_does_not_stop_it() {
	let _serial = serial();
	// A thread that panics holding the lock poisons it.
	let poisoner = std::thread::spawn(|| {
		let _held = WAKE_SETTINGS.lock();
		panic!("poison the callback's lock");
	});
	assert!(poisoner.join().is_err());
	let (bar, _about) = menu_bar();
	assert!(add(&bar));
	let opened = Arc::new(AtomicUsize::new(0));
	set_wake(&WAKE_SETTINGS, Some(counting(&opened)));
	choose(&settings_item(&app_menu(&bar)));
	assert_eq!(opened.load(Ordering::Relaxed), 1);
	set_wake(&WAKE_SETTINGS, None);
}
