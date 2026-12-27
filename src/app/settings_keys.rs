//! Keyboard input in the Settings window: shortcut recording, saving,
//! closing, the theme arrows and the font list.
use super::{
	settings_focus::{center, step_focus},
	settings_hit::{SettingsPage, font_list_rows},
	settings_view::step_theme,
	*,
};
use crate::input::shortcuts::{Shortcut, ShortcutAction, primary};
use crate::ui::hsv::from_hex;
use winit::event::KeyEvent;

impl SettingsEditor {
	/// Takes `key` pressed with `mods` while a chord for `action` is being
	/// recorded: Escape keeps the old one, and Backspace alone leaves
	/// summoning, which needs none, without one.
	pub(super) fn record_key(&mut self, action: ShortcutAction, key: &Key, mods: Modifiers) {
		let clears = action == ShortcutAction::Summon && mods == Modifiers::default();
		match key {
			Key::Named(NamedKey::Escape) => {
				self.recording_shortcut = None;
				self.status = "Shortcut change cancelled.".into();
			}
			Key::Named(NamedKey::Backspace) if clears => {
				self.shortcuts.set(action, Shortcut::unbound());
				self.recording_shortcut = None;
				self.status = "Shortcut cleared. Click Save to apply.".into();
			}
			_ => self.record(action, Shortcut::from_event(key, mods)),
		}
	}

	/// Binds `action` to `chord` unless another action has it, and goes on
	/// waiting for one otherwise.
	pub(super) fn record(&mut self, action: ShortcutAction, chord: Option<Shortcut>) {
		let Some(chord) = chord else {
			self.status =
				"Use a character or supported navigation key with at least one modifier.".into();
			return;
		};
		if let Some(conflict) = self.shortcuts.conflict(action, &chord) {
			self.status = format!("That shortcut is already assigned to {}.", conflict.label());
			return;
		}
		self.shortcuts.set(action, chord);
		self.recording_shortcut = None;
		self.status = "Shortcut changed. Click Save to apply.".into();
	}
}

impl SettingsEditor {
	/// Takes `key` on the Theme page: hex digits, taking them back and the
	/// arrows between colors; whether it was one of those.
	pub(super) fn color_key(&mut self, key: &Key, mods: Modifiers) -> bool {
		let plain = !(mods.ctrl || mods.alt || mods.super_key);
		let digit = |text: &str| text == "#" || text.bytes().all(|byte| byte.is_ascii_hexdigit());
		match key {
			Key::Character(text) if plain && digit(text) => {
				if self.maker.write(text) {
					self.recolored();
				}
			}
			Key::Named(NamedKey::Backspace) => drop(self.maker.typed.pop()),
			Key::Named(NamedKey::Escape) if !self.maker.typed.is_empty() => self.maker.typed.clear(),
			Key::Named(NamedKey::ArrowLeft) => self.maker.step(-1),
			Key::Named(NamedKey::ArrowRight) => self.maker.step(1),
			_ => return false,
		}
		true
	}
}

impl App {
	/// Takes `key` on the Theme page, pasting a color included.
	fn theme_key(&mut self, key: &Key) -> bool {
		let mods = self.settings_mods;
		let pastes = self.shortcuts.paste.matches(key, mods)
			|| (primary(mods, cfg!(target_os = "macos"))
				&& matches!(key, Key::Character(text) if text.eq_ignore_ascii_case("v")));
		if !pastes {
			return self.settings_editor.color_key(key, mods);
		}
		let editor = &mut self.settings_editor;
		match clipboard_read() {
			Ok(text) if from_hex(&text).is_some_and(|rgb| editor.maker.write(&format!("{rgb:06x}"))) => {
				editor.recolored()
			}
			_ => editor.status = "The clipboard holds no color such as #4f8fdc.".into(),
		}
		true
	}

	pub(super) fn settings_key(&mut self, event: &KeyEvent) {
		let key = &event.logical_key;
		if let Some(action) = self.settings_editor.recording_shortcut {
			// Option turns keys into other characters: a summoning chord is
			// registered by the key, so it is the key that is recorded.
			#[cfg(target_os = "macos")]
			let bare = {
				use winit::platform::modifier_supplement::KeyEventExtModifierSupplement as _;
				event.key_without_modifiers()
			};
			#[cfg(target_os = "macos")]
			let key = if action == ShortcutAction::Summon {
				&bare
			} else {
				key
			};
			self
				.settings_editor
				.record_key(action, key, self.settings_mods);
			return self.redraw_settings();
		}
		if self.settings_editor.page == SettingsPage::Theme && self.theme_key(key) {
			return self.redraw_settings();
		}
		let is_save = primary(self.settings_mods, cfg!(target_os = "macos"))
			&& matches!(key, Key::Character(s) if s.eq_ignore_ascii_case("s"));
		match key {
			_ if is_save => return self.save_settings_config(),
			Key::Named(NamedKey::Tab) => {
				// pr-check: window glue: steps the tested focus order by Tab's direction
				let step = if self.settings_mods.shift { -1 } else { 1 };
				let count = self.settings_focus_rects().len();
				self.settings_focus = step_focus(self.settings_focus, count, step);
				// pr-check: end window glue
			}
			Key::Named(NamedKey::Enter | NamedKey::Space) if self.settings_focus.is_some() => {
				// pr-check: window glue: Enter or Space clicks the center of the focused control
				let focused = self
					.settings_focus
					.and_then(|at| self.settings_focus_rects().get(at).copied());
				if let Some(rect) = focused {
					self.settings_press(center(rect));
				}
				// pr-check: end window glue
			}
			Key::Named(NamedKey::Enter) => return self.save_settings_config(),
			Key::Named(NamedKey::Escape) if self.settings_editor.page != SettingsPage::Main => {
				self.settings_editor.page = SettingsPage::Main
			}
			Key::Named(NamedKey::Escape) => return self.close_settings_window(),
			Key::Named(key @ (NamedKey::ArrowUp | NamedKey::ArrowDown))
				if self.settings_editor.page == SettingsPage::Fonts =>
			{
				let visible = font_list_rows(self.settings_height as usize, self.settings_scale());
				let step = if *key == NamedKey::ArrowUp { -1 } else { 1 };
				self.settings_editor.fonts.step(step, visible);
				self.settings_editor.status = "Font selected. Click Save to apply.".into();
			}
			Key::Named(NamedKey::ArrowLeft) => {
				self.settings_editor.theme = step_theme(self.settings_editor.theme, -1)
			}
			Key::Named(NamedKey::ArrowRight) => {
				self.settings_editor.theme = step_theme(self.settings_editor.theme, 1)
			}
			_ => {}
		}
		self.redraw_settings();
	}
}
