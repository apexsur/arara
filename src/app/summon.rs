//! Summoning Arara from any app by a chord of the user's (macOS): keeps it
//! registered as the settings say, and brings the window forward or, when
//! Arara is in front already, puts it away.
use super::*;
use crate::{
	input::shortcuts::Shortcut,
	mac_hotkey::{HotKey, Problem},
};

impl App {
	/// Has the presses of a summoning chord wake this app, and registers
	/// the one in the settings.
	pub(super) fn start_summoning(&mut self) {
		let proxy = self.proxy.clone();
		crate::mac_hotkey::wake_with(move || {
			let _ = proxy.send_event(UserEvent::Summon);
		});
		if let Some(problem) = self.register_summon() {
			crate::warnings::warning!("{problem}");
		}
	}

	/// Registers the chord in the settings instead of the one before; what
	/// went wrong, if it could not be.
	pub(super) fn register_summon(&mut self) -> Option<String> {
		let chord = &self.shortcuts.summon;
		// The old one first: it may be the same chord.
		self.summon = None;
		let (key, problem) = registered(chord, HotKey::register);
		self.summon = key;
		problem
	}

	/// A press of the chord: recorded while Settings waits for one, since
	/// it never reaches the window as a key, else it shows or hides Arara.
	pub(super) fn summoned(&mut self) {
		if let Some(action) = self.settings_editor.recording_shortcut {
			let chord = self.shortcuts.summon.clone();
			self.settings_editor.record(action, Some(chord));
			return self.redraw_settings();
		}
		// pr-check: window glue: only a real window can come forward
		if let Some(window) = &self.window {
			crate::platform::summon(window);
		}
		// pr-check: end window glue
	}
}

/// What `register` makes of `chord`, with a sentence on what went wrong;
/// nothing at all for no chord.
fn registered<K>(
	chord: &Shortcut,
	register: impl FnOnce(&Shortcut) -> Result<K, Problem>,
) -> (Option<K>, Option<String>) {
	if chord.is_unbound() {
		return (None, None);
	}
	match register(chord) {
		Ok(key) => (Some(key), None),
		Err(problem) => {
			let said = format!("{} cannot summon Arara: {problem}.", chord.display(true));
			(None, Some(said))
		}
	}
}

#[cfg(test)]
#[path = "summon_tests.rs"]
mod tests;
