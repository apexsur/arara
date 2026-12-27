//! The user's own theme: the colors picked on the Settings window's Theme
//! page, and the `custom_…` keys of `config.toml` that keep them. They are
//! used by the Custom theme alone, so trying another theme loses nothing.
use crate::{
	config,
	theme::{Theme, ThemeKind, parse_color},
	ui::contrast::{ratio, selection_colors},
};

/// Every color's key in `config.toml` and its name in Settings.
pub(crate) const SLOTS: [(&str, &str); 21] = [
	("custom_background", "Background"),
	("custom_foreground", "Text"),
	("custom_cursor", "Cursor"),
	("custom_selection", "Selection"),
	("custom_border", "Border"),
	("custom_color0", "Black"),
	("custom_color1", "Red"),
	("custom_color2", "Green"),
	("custom_color3", "Yellow"),
	("custom_color4", "Blue"),
	("custom_color5", "Magenta"),
	("custom_color6", "Cyan"),
	("custom_color7", "White"),
	("custom_color8", "Bright black"),
	("custom_color9", "Bright red"),
	("custom_color10", "Bright green"),
	("custom_color11", "Bright yellow"),
	("custom_color12", "Bright blue"),
	("custom_color13", "Bright magenta"),
	("custom_color14", "Bright cyan"),
	("custom_color15", "Bright white"),
];
/// How many of them come before the sixteen numbered colors.
pub(crate) const NAMED: usize = 5;

/// A color for each of [`SLOTS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Colors(pub(crate) [u32; SLOTS.len()]);

impl Colors {
	/// The colors `theme` is drawn in, those it leaves out included.
	pub(crate) fn of(theme: &Theme) -> Self {
		let selection = theme.selection.unwrap_or(selection_colors(theme.bg)).1;
		let cursor = theme.cursor.unwrap_or(theme.fg);
		let mut colors = [theme.bg, theme.fg, cursor, selection, theme.border, 0, 0, 0]
			.into_iter()
			.take(NAMED)
			.chain(theme.palette)
			.chain(theme.bright_colors());
		Self(std::array::from_fn(|_| colors.next().unwrap_or(0)))
	}

	/// The colors kept in config `text`, over `theme`'s where one is missing
	/// or no color; `None` when there are none at all.
	pub(crate) fn saved(text: &str, theme: &Theme) -> Option<Self> {
		let kept = SLOTS.map(|(key, _)| config::value(text, key).and_then(|value| parse_color(&value)));
		if kept.iter().all(Option::is_none) {
			return None;
		}
		let own = Self::of(theme);
		Some(Self(std::array::from_fn(|slot| {
			kept[slot].unwrap_or(own.0[slot])
		})))
	}

	/// The Custom theme in these colors. Selected text is drawn in whichever
	/// of the text and background colors reads better on the selection.
	pub(crate) fn theme(&self) -> Theme {
		let [bg, fg, cursor, selection, border, ..] = self.0;
		let ink = if ratio(fg, selection) >= ratio(bg, selection) {
			fg
		} else {
			bg
		};
		Theme {
			kind: ThemeKind::Custom,
			fg,
			bg,
			border,
			palette: std::array::from_fn(|index| self.0[NAMED + index]),
			bright: Some(std::array::from_fn(|index| self.0[NAMED + 8 + index])),
			cursor: Some(cursor),
			selection: Some((ink, selection)),
		}
	}

	/// The config keys Save writes, and their values.
	pub(crate) fn values(&self) -> impl Iterator<Item = (&'static str, String)> {
		let written = |((key, _), color): ((&'static str, _), u32)| (key, format!("\"#{color:06x}\""));
		SLOTS.into_iter().zip(self.0).map(written)
	}
}

#[cfg(test)]
#[path = "theme_custom_tests.rs"]
mod tests;
