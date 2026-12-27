//! Tests of hot keys: their modifiers as Carbon counts them, registering
//! and giving back a chord nobody uses, and what a press runs.
use super::{EventType, HotKey, PRESSED, Problem, mask, pressed, wake_with};
use crate::input::{keys::Modifiers, shortcuts::Shortcut};
use std::{
	ptr,
	sync::{
		Arc,
		atomic::{AtomicUsize, Ordering},
	},
};

#[test]
fn modifiers_are_carbons_bits() {
	for (binding, bits) in [
		("super+a", 0x100),
		("shift+a", 0x200),
		("alt+a", 0x800),
		("ctrl+a", 0x1000),
		("ctrl+alt+shift+super+a", 0x1b00),
	] {
		let chord = Shortcut::parse(binding).unwrap();
		assert_eq!(mask(chord.mods()), bits, "{binding}");
	}
	assert_eq!(mask(Modifiers::default()), 0);
}

#[test]
fn the_event_asked_for_is_a_hot_keys_press() {
	let EventType { class, kind } = PRESSED;
	assert_eq!((class, kind), (0x6b65_7962, 5));
}

/// All four modifiers with a key few programs bind: held for a moment.
#[test]
fn a_chord_can_be_registered_given_back_and_registered_again() {
	let chord = Shortcut::parse("ctrl+alt+shift+super+pagedown").unwrap();
	for _ in 0..2 {
		drop(HotKey::register(&chord).expect("a free chord"));
	}
}

#[test]
fn a_key_the_keyboard_lacks_is_refused() {
	for binding in ["super+nokey", "super+漢"] {
		let chord = Shortcut::parse(binding).unwrap();
		let refused = HotKey::register(&chord).unwrap_err();
		assert_eq!(refused, Problem::NoKey, "{binding}");
	}
}

#[test]
fn problems_say_what_is_wrong() {
	for (problem, words) in [
		(Problem::NoKey, "no such key"),
		(Problem::Taken, "another app"),
		(Problem::Refused(-50), "-50"),
	] {
		assert!(problem.to_string().contains(words), "{problem}");
	}
}

#[test]
fn a_press_runs_only_the_wake_installed_last() {
	let press = || pressed(ptr::null_mut(), ptr::null_mut(), ptr::null_mut());
	let counts = [(); 2].map(|()| Arc::new(AtomicUsize::new(0)));
	for (index, count) in counts.iter().enumerate() {
		let count = count.clone();
		wake_with(move || {
			count.fetch_add(1, Ordering::Relaxed);
		});
		for _ in 0..=index {
			assert_eq!(press(), 0, "the press is taken");
		}
	}
	assert_eq!(counts.map(|count| count.load(Ordering::Relaxed)), [1, 2]);
}
