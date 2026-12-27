//! Tests that every key a chord can be recorded with is one macOS can be
//! asked for, and that what is asked is the chord shown in Settings.
use crate::{
	input::{
		keys::Modifiers,
		shortcuts::{SUMMONS, Shortcut, ShortcutAction},
	},
	mac_hotkey::{HotKey, Problem},
	mac_layout::code,
};
use winit::keyboard::{Key, NamedKey};

const CTRL_ALT: Modifiers = Modifiers {
	ctrl: true,
	shift: false,
	alt: true,
	super_key: false,
};

/// Each key with a name of its own, what the config calls it, and its
/// number on every Mac keyboard.
const KEYS: [(NamedKey, &str, u16); 11] = [
	(NamedKey::Enter, "enter", 36),
	(NamedKey::Tab, "tab", 48),
	(NamedKey::Space, "space", 49),
	(NamedKey::Home, "home", 115),
	(NamedKey::PageUp, "pageup", 116),
	(NamedKey::End, "end", 119),
	(NamedKey::PageDown, "pagedown", 121),
	(NamedKey::ArrowLeft, "left", 123),
	(NamedKey::ArrowRight, "right", 124),
	(NamedKey::ArrowDown, "down", 125),
	(NamedKey::ArrowUp, "up", 126),
];

#[test]
fn every_named_key_that_can_be_recorded_can_be_registered() {
	for (key, name, number) in KEYS {
		let chord = Shortcut::from_event(&Key::Named(key), CTRL_ALT)
			.unwrap_or_else(|| panic!("{name} is not recorded"));
		assert_eq!(chord.key(), name);
		assert_eq!(chord.mods(), CTRL_ALT);
		assert_eq!(code(chord.key()), Some(number), "{name}");
	}
}

#[test]
fn a_recorded_chord_reads_back_from_the_config_as_itself() {
	for (key, name, _) in KEYS {
		let chord = Shortcut::from_event(&Key::Named(key), CTRL_ALT).unwrap();
		assert_eq!(chord.binding(), format!("ctrl+alt+{name}"));
		assert_eq!(Shortcut::parse(&chord.binding()), Some(chord));
	}
	for text in ["k", "7", "+", "-", "/"] {
		let chord = Shortcut::from_event(&Key::Character(text.into()), CTRL_ALT).unwrap();
		assert_eq!(Shortcut::parse(&chord.binding()), Some(chord), "{text}");
	}
}

#[test]
fn a_letter_is_the_same_key_however_it_is_written() {
	for (upper, lower) in [("K", "k"), ("Q", "q")] {
		let [a, b] = [upper, lower].map(|text| {
			let key = Key::Character(text.into());
			Shortcut::from_event(&key, CTRL_ALT).unwrap()
		});
		assert_eq!(a, b);
		assert_eq!(code(a.key()), code(lower));
		assert!(code(lower).is_some());
	}
}

#[test]
fn digits_and_letters_never_share_a_key_with_a_named_one() {
	let named: Vec<u16> = KEYS.iter().map(|key| key.2).collect();
	for text in ('a'..='z').chain('0'..='9') {
		let code = code(&text.to_string()).unwrap();
		assert!(!named.contains(&code), "{text}");
	}
}

/// Held for a moment, with all four modifiers so nobody's own is taken.
#[test]
fn two_chords_can_be_held_at_once_and_each_is_given_back() {
	let chord = |key: &str| Shortcut::parse(&format!("ctrl+alt+shift+super+{key}")).unwrap();
	let (first, second) = (chord("home"), chord("end"));
	let held = HotKey::register(&first).expect("a free chord");
	drop(HotKey::register(&second).expect("another"));
	drop(held);
	drop(HotKey::register(&first).expect("free again"));
}

#[test]
fn a_chord_no_key_types_is_refused_before_the_system_is_asked() {
	for key in ["f99", "dead", "ctrl"] {
		let Some(chord) = Shortcut::parse(&format!("super+{key}")) else {
			continue;
		};
		let refused = HotKey::register(&chord).map(drop);
		assert_eq!(refused, Err(Problem::NoKey), "{key}");
	}
	assert_eq!(
		Problem::NoKey.to_string(),
		"this keyboard has no such key",
		"a sentence for Settings"
	);
}

#[test]
fn summoning_is_offered_first_and_only_here() {
	const { assert!(SUMMONS) };
	assert_eq!(ShortcutAction::TABS[0], ShortcutAction::Summon);
	assert_eq!(ShortcutAction::ALL[0], ShortcutAction::Summon);
	assert_eq!(ShortcutAction::Summon.label(), "Summon Arara");
	assert_eq!(ShortcutAction::Summon.config_key(), "shortcut_summon");
	let count = |all: &[ShortcutAction]| {
		all
			.iter()
			.filter(|action| **action == ShortcutAction::Summon)
			.count()
	};
	assert_eq!(count(&ShortcutAction::ALL), 1);
}
