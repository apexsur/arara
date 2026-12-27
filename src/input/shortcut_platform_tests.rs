//! Tests of the default shortcuts on macOS and elsewhere, and of a Mac
//! config saved when they still used Ctrl.
use super::shortcuts::{ShortcutAction, Shortcuts};

/// The bindings a Mac reads from config `text`.
fn mac(text: &str) -> Shortcuts {
	Shortcuts::for_platform(text, true)
}

#[test]
fn each_old_ctrl_default_alone_becomes_its_cmd_one() {
	let (old, new) = (Shortcuts::for_platform("", false), mac(""));
	for action in ShortcutAction::ALL {
		let was = old.get(action);
		if was.is_unbound() {
			continue;
		}
		let text = format!("{} = \"{}\"\n", action.config_key(), was.binding());
		assert_eq!(mac(&text).get(action), new.get(action), "{action:?}");
		let kept = format!("{text}shortcut_defaults = 2\n");
		assert_eq!(mac(&kept).get(action), was, "{action:?} once saved");
	}
}

#[test]
fn no_mac_default_needs_ctrl_but_moving_between_tabs() {
	for action in ShortcutAction::ALL {
		let binding = mac("").get(action).binding();
		let tabs = matches!(
			action,
			ShortcutAction::NextTab | ShortcutAction::PreviousTab
		);
		assert!(tabs || !binding.contains("ctrl"), "{action:?}: {binding}");
	}
}

#[test]
fn no_two_defaults_share_a_chord_on_any_platform() {
	for mac in [true, false] {
		let read = Shortcuts::for_platform("", mac);
		for action in ShortcutAction::ALL {
			let chord = read.get(action);
			if !chord.is_unbound() {
				assert_eq!(read.conflict(action, chord), None, "{action:?}");
			}
		}
	}
}

#[test]
fn only_a_binding_that_is_its_own_actions_old_default_is_changed() {
	for (line, kept) in [
		("shortcut_new_tab = \"ctrl+alt+n\"", "ctrl+alt+n"),
		("shortcut_new_tab = \"ctrl+shift+w\"", "ctrl+shift+w"),
		("shortcut_new_tab = \"alt+n\"", "alt+n"),
		("shortcut_new_tab = \"super+y\"", "super+y"),
	] {
		for text in [
			format!("{line}\n"),
			format!("# mine\n{line}\ntheme = \"nord\"\n"),
			format!("theme = \"nord\"\n\n{line}"),
		] {
			assert_eq!(mac(&text).new_tab.binding(), kept, "{text}");
		}
	}
}

#[test]
fn an_old_default_in_a_comment_or_under_another_key_says_nothing() {
	let fresh = mac("").new_tab.binding();
	for text in [
		"# shortcut_new_tab = \"ctrl+alt+n\"\n",
		"shortcut_newer_tab = \"ctrl+alt+n\"\n",
		"shortcut_new_tab = \"\"\n",
		"theme = \"shortcut_new_tab\"\n",
		"shortcut_new_tab =\n",
		"shortcut_new_tab\n",
		"\n\n",
	] {
		assert_eq!(mac(text).new_tab.binding(), fresh, "{text}");
	}
}

#[test]
fn summoning_is_never_bound_unasked() {
	for on_mac in [true, false] {
		assert!(Shortcuts::for_platform("", on_mac).summon.is_unbound());
		let text = "shortcut_summon = \"alt+space\"\n";
		let read = Shortcuts::for_platform(text, on_mac);
		assert_eq!(read.summon.binding(), "alt+space");
	}
}
