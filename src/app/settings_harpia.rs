//! Harpia's Settings: cards of steel behind each page's rows, and the
//! controls set into them. Each control draws where the other looks draw
//! theirs or inside it, so clicks land the same.
use super::{settings_pen::Pen, settings_view::ROW_HEIGHT};
use crate::{
	render::{
		blend::blend,
		harpia::{choices, hairline, middle, surface},
		painter::ButtonStyle,
		scene::{Rect, Scene},
	},
	ui::{
		bevel::Look,
		harpia::{CHIP, Lift, PANEL, PLATE, groove, ink, lit, plate, quiet, text},
	},
};

/// The room between a card and the page's edges, and between a card's
/// edge and the text on it, in logical pixels.
const SIDE: usize = 12;

/// The color of a card lying on `page`.
pub(super) fn card_ground(page: u32) -> u32 {
	middle(plate(page, Lift::Low))
}

/// Draws a card on `page` from row `top` to `bottom`, `width` physical
/// pixels across, engraved with a line at each of `rules`.
pub(super) fn card(
	p: &mut Scene,
	(page, s): (u32, usize),
	(top, bottom, width): (usize, usize, usize),
	rules: &[usize],
) {
	let rect = (SIDE * s, top * s, width, bottom.saturating_sub(top) * s);
	surface(p, rect, PANEL * s, plate(page, Lift::Low), s);
	let ((cut, light), line) = (p.finish.rule(card_ground(page)), hairline(s));
	for rule in rules {
		let (x, y, w) = (2 * SIDE * s, rule * s, width.saturating_sub(2 * SIDE * s));
		p.rect(x, y, w, line, cut);
		p.rect(x, y + line, w, line, light);
	}
}

/// Lays the cards `spans`, each a top, a bottom and its rules, under a page
/// drawn in Harpia and returns the style of what lies on them; any other
/// look gets no cards and its own `style` back.
pub(super) fn cards(
	p: &mut Scene,
	style: ButtonStyle,
	spans: &[(usize, usize, &[usize])],
) -> ButtonStyle {
	if style.look != Look::Harpia {
		return style;
	}
	let width = p.width.saturating_sub(2 * SIDE * style.scale);
	for &(top, bottom, rules) in spans {
		card(
			p,
			(style.background, style.scale),
			(top, bottom, width),
			rules,
		);
	}
	ButtonStyle {
		background: card_ground(style.background),
		..style
	}
}

/// Text that steps back on `style`'s ground and still reads there.
pub(super) fn muted(style: ButtonStyle, fg: u32) -> u32 {
	quiet(style.background, blend(fg, style.background, 100), fg)
}

/// The binding of a shortcut `row`: a key as wide as its label at the right
/// end of the room `(x, width)` a click answers in, lit while it records.
pub(super) fn key(
	pen: &mut Pen,
	p: &mut Scene,
	style: ButtonStyle,
	(row, (x, width)): (usize, (usize, usize)),
	(label, recording, hovered): (&str, bool, bool),
) {
	const SIZE: f32 = 0.74;
	let (s, high) = (pen.scale, 28 * pen.scale);
	p.focusable((x, row * s, width, ROW_HEIGHT * s));
	let shown = pen.fit(label, width.saturating_sub(24 * s), SIZE);
	let wide = (pen.width(&shown, SIZE) + 24 * s).clamp((44 * s).min(width), width);
	let rect = (x + width - wide, (row + 6) * s, wide, high);
	let (ground, fg) = (style.background, pen.color);
	let (face, color) = if recording {
		(lit(ground, fg, false), ink(ground, fg))
	} else {
		let face = plate(ground, if hovered { Lift::High } else { Lift::Rest });
		(face, text(face, fg))
	};
	surface(p, rect, PLATE * s, face, s);
	pen.label(p, rect, &shown, SIZE, color);
}

/// A stepper from `left` to `right`: a groove holding `value`, with a plate
/// to press at each end.
pub(super) fn stepper(
	pen: &mut Pen,
	p: &mut Scene,
	style: ButtonStyle,
	(row, left, right): (usize, usize, usize),
	value: &str,
) {
	let s = pen.scale;
	let (y, high, end) = ((row + 5) * s, 30 * s, 44 * s);
	let track = (left, y, right.saturating_sub(left), high);
	surface(p, track, PLATE * s, groove(style.background), s);
	let (inner, face) = (high - 4 * s, plate(style.background, Lift::High));
	for (x, sign) in [
		(left + 2 * s, "−"),
		(right.saturating_sub(end + 2 * s), "+"),
	] {
		let rect = (x, y + 2 * s, end, inner);
		p.focusable((x, row * s, end, ROW_HEIGHT * s));
		surface(p, rect, CHIP * s, face, s);
		pen.label(p, rect, sign, 0.9, text(face, pen.color));
	}
	pen.label(p, track, value, 0.78, pen.color);
}

/// A choice among `labels` in `track`, each in its rectangle of `parts`,
/// the `selected` one on a plate, written `size` times the base size.
pub(super) fn segmented(
	pen: &mut Pen,
	p: &mut Scene,
	style: ButtonStyle,
	(track, parts): (Rect, &[Rect]),
	(labels, selected, size): (&[&str], usize, f32),
) {
	let (ground, fg) = (style.background, pen.color);
	let chosen = parts.get(selected).copied();
	choices(p, (track, chosen), ground, pen.scale);
	let (full, muted) = (text(plate(ground, Lift::High), fg), muted(style, fg));
	for (index, (&rect, label)) in parts.iter().zip(labels).enumerate() {
		p.focusable(rect);
		let color = if index == selected { full } else { muted };
		pen.label(p, rect, label, size, color);
	}
}

/// The page's main action in `rect`, in lit steel.
pub(super) fn primary(
	pen: &mut Pen,
	p: &mut Scene,
	rect: Rect,
	page: u32,
	label: &str,
	hovered: bool,
) {
	let s = pen.scale;
	p.focusable(rect);
	surface(p, rect, (PLATE + 2) * s, lit(page, pen.color, hovered), s);
	pen.label(p, rect, label, 0.8, ink(page, pen.color));
}

#[cfg(test)]
#[path = "settings_harpia_tests.rs"]
mod tests;
