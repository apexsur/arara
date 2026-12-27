//! Tests of recording a chord in Settings: what is taken, refused, kept
//! and cleared, for ordinary shortcuts and for summoning.
use super::{SettingsEditor, settings_rows_tests::editor};
use crate::input::{
	keys::Modifiers,
	shortcuts::{Shortcut, ShortcutAction},
};
use winit::keyboard::{Key, NamedKey};

fn recording(action: ShortcutAction) -> SettingsEditor {
	let mut editor = editor();
	editor.recording_shortcut = Some(action);
	editor
}

const ALT: Modifiers = Modifiers {
	ctrl: false,
	shift: false,
	alt: true,
	super_key: false,
};

#[test]
fn a_chord_pressed_is_the_actions_from_then_on() {
	for action in [ShortcutAction::Summon, ShortcutAction::Search] {
		let mut editor = recording(action);
		editor.record_key(action, &Key::Named(NamedKey::Space), ALT);
		assert_eq!(editor.shortcuts.get(action).binding(), "alt+space");
		assert_eq!(editor.recording_shortcut, None);
		assert!(editor.status.contains("Save"), "{}", editor.status);
	}
}

#[test]
fn a_key_alone_or_a_chord_in_use_is_refused_and_waits_for_another() {
	let action = ShortcutAction::Summon;
	let mut editor = recording(action);
	editor.record_key(action, &Key::Character("k".into()), Modifiers::default());
	assert_eq!(editor.recording_shortcut, Some(action));
	assert!(editor.status.contains("modifier"), "{}", editor.status);
	let taken = editor.shortcuts.new_tab.clone();
	editor.record(action, Some(taken));
	assert_eq!(editor.recording_shortcut, Some(action));
	assert!(editor.status.contains("New tab"), "{}", editor.status);
	assert!(editor.shortcuts.summon.is_unbound());
}

#[test]
fn escape_keeps_the_old_chord() {
	let action = ShortcutAction::Summon;
	let mut editor = recording(action);
	let old = Shortcut::parse("alt+space").unwrap();
	editor.shortcuts.set(action, old.clone());
	editor.record_key(action, &Key::Named(NamedKey::Escape), Modifiers::default());
	assert_eq!(editor.shortcuts.get(action), &old);
	assert_eq!(editor.recording_shortcut, None);
}

#[test]
fn backspace_clears_summoning_and_nothing_else() {
	for (action, clears) in [
		(ShortcutAction::Summon, true),
		(ShortcutAction::Search, false),
	] {
		let mut editor = recording(action);
		let old = Shortcut::parse("alt+space").unwrap();
		editor.shortcuts.set(action, old);
		let key = Key::Named(NamedKey::Backspace);
		editor.record_key(action, &key, Modifiers::default());
		assert_eq!(editor.shortcuts.get(action).is_unbound(), clears);
		assert_eq!(editor.recording_shortcut.is_none(), clears);
	}
}

/// Pressing the chord already registered reaches the app as a summons, not
/// a key, and is recorded all the same.
#[test]
fn the_chord_it_has_already_can_be_recorded_again() {
	let action = ShortcutAction::Summon;
	let mut editor = recording(action);
	let old = Shortcut::parse("alt+space").unwrap();
	editor.shortcuts.set(action, old.clone());
	editor.record(action, Some(old.clone()));
	assert_eq!(editor.shortcuts.get(action), &old);
	assert_eq!(editor.recording_shortcut, None);
}

#[cfg(target_os = "macos")]
#[test]
fn save_writes_the_summoning_chord_and_the_mark() {
	let mut editor = editor();
	let read = |editor: &SettingsEditor| crate::config::updated("", &editor.saved_values());
	assert!(read(&editor).contains("shortcut_summon = \"\"\n"));
	let chord = Shortcut::parse("super+alt+a").unwrap();
	editor.shortcuts.set(ShortcutAction::Summon, chord);
	let text = read(&editor);
	assert!(
		text.contains("shortcut_summon = \"alt+super+a\"\n"),
		"{text}"
	);
	assert!(text.contains("shortcut_defaults = 2\n"), "{text}");
}
