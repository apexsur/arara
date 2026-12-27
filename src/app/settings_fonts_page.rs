//! The Fonts page: the installed families at the left, and beside them a
//! preview of the chosen one with its optional features and its weights.
use super::{
	SettingsEditor,
	settings_font_preview::{FontPreview, compose_preview, rect as preview_rect},
	settings_fonts::{
		WEIGHT_LABEL_TOP, beside, feature_choices, feature_rect, selected_weight, weight_choices,
		weight_rect,
	},
	settings_harpia,
	settings_hit::font_list_rows,
	settings_pen::Pen,
	settings_view::{FONT_LIST_RIGHT, FONT_LIST_STRIDE, FONT_LIST_TOP, ROW_HEIGHT},
};
use crate::{
	render::{
		harpia,
		painter::ButtonStyle,
		scene::{Rect, Scene},
	},
	theme::Theme,
	ui::{bevel::Look, chrome_colors::chrome_colors, contrast::tab_text_colors},
};

/// Draws the page for `editor` with the `preview` of its chosen family.
pub(super) fn compose_fonts(
	(editor, preview): (&SettingsEditor, Option<&FontPreview>),
	(theme, style): (&Theme, ButtonStyle),
	p: &mut Scene,
	pen: &mut Pen,
	hovered: &dyn Fn(usize, usize, usize, usize) -> bool,
) {
	let (s, steel) = (pen.scale, style.look == Look::Harpia);
	let accent = tab_text_colors(theme).1;
	// A button that stays down, its label at `(x, row)`, or in Harpia in
	// its middle.
	let toggle = |p: &mut Scene, pen: &mut Pen, rect: Rect, on: bool, label: (&str, f32)| {
		let under = hovered(rect.0, rect.1, rect.2, rect.3);
		let (text, size) = label;
		if steel {
			let color = harpia::toggle(p, style, rect, (on, under, false), theme.fg);
			return pen.label(p, rect, text, size, color);
		}
		p.button(rect, style, on || under);
		let color = if on { accent } else { theme.fg };
		pen.tinted(p, rect.0 + 8 * s, rect.1 / s + 6, text, size, color);
	};
	pen.text(p, 24 * s, 28, "Fonts", 1.0);
	list(editor, style, p, pen, hovered);
	if !beside(p.width, s) {
		return;
	}
	let (px, _, pw, _) = preview_rect(p.width, s);
	pen.text(p, px, 84, "Preview", 0.78);
	compose_preview(p, preview, theme, s);
	pen.text(p, px, 270, "Features", 0.78);
	let available = preview.map_or(&[][..], |preview| preview.available.as_slice());
	let choices = feature_choices(available);
	let note = "More in config.toml";
	let note_width = pen.width(note, 0.62);
	if available.len() > choices.len() && pw > note_width {
		let muted = chrome_colors(theme).muted;
		pen.tinted(p, px + pw - note_width, 272, note, 0.62, muted);
	}
	if choices.is_empty() {
		pen.text(p, px, 292, "No optional features in this font.", 0.7);
	}
	for (shown, (_, tag)) in choices.iter().enumerate() {
		let Some(rect) = feature_rect(shown, p.width, s) else {
			break;
		};
		let (on, label) = (
			editor.font_features.contains(tag),
			String::from_utf8_lossy(tag),
		);
		toggle(p, pen, rect, on, (&label, 0.72));
	}
	let weights = preview.map_or_else(Vec::new, |preview| weight_choices(&preview.weights));
	if weights.is_empty() {
		return;
	}
	// Its letters end above the buttons.
	pen.text(p, px, WEIGHT_LABEL_TOP - 8, "Weight", 0.78);
	let selected = selected_weight(&weights, editor.font_weight);
	for (index, &weight) in weights.iter().enumerate() {
		let Some(rect) = weight_rect(index, p.width, s) else {
			break;
		};
		toggle(
			p,
			pen,
			rect,
			selected == Some(weight),
			(&weight.to_string(), 0.68),
		);
	}
}

/// The families, as many as fit, under a hint that says whether there are
/// more.
fn list(
	editor: &SettingsEditor,
	style: ButtonStyle,
	p: &mut Scene,
	pen: &mut Pen,
	hovered: &dyn Fn(usize, usize, usize, usize) -> bool,
) {
	let (s, fonts) = (pen.scale, &editor.fonts);
	let visible = font_list_rows(p.height, s);
	pen.hint(
		p,
		if fonts.len() > visible {
			"Monospace fonts on this system. Scroll or use ↑ ↓ for more."
		} else {
			"Monospace fonts installed on this system."
		},
	);
	let mut style = style;
	if style.look == Look::Harpia {
		let last = FONT_LIST_TOP + visible.min(fonts.len()) * FONT_LIST_STRIDE;
		let span = (FONT_LIST_TOP - 4, last, FONT_LIST_RIGHT * s);
		settings_harpia::card(p, (style.background, s), span, &[]);
		style.background = settings_harpia::card_ground(style.background);
	}
	for row in 0..visible {
		let Some(entry) = fonts.entry_at(row) else {
			break;
		};
		let top = FONT_LIST_TOP + row * FONT_LIST_STRIDE;
		let width = (FONT_LIST_RIGHT - 24) * s;
		let rect = (24 * s, top * s, width, ROW_HEIGHT * s);
		let on = fonts.selected() == Some(entry);
		let under = hovered(rect.0, rect.1, rect.2, rect.3);
		let label = pen.fit(fonts.label(entry), width.saturating_sub(32 * s), 0.82);
		let mut color = pen.color;
		if style.look == Look::Harpia {
			color = harpia::toggle(p, style, rect, (on, under, true), pen.color);
		} else {
			p.button(rect, style, on || under);
		}
		pen.tinted(p, 40 * s, top + 9, &label, 0.82, color);
	}
}

#[cfg(test)]
#[path = "settings_fonts_page_tests.rs"]
mod tests;
