//! Harpia's surfaces drawn on a [`Scene`]: bars, tabs and popovers in the
//! steel `ui::harpia` works out, with hairlines a point's half thick.
use super::{
	bevel,
	header::{Badge, HeaderColors, HeaderTab, Rect, Style},
	painter::ButtonStyle,
	popover::{Popover, PopoverButton, PopoverRow},
	scene::Scene,
};
use crate::ui::{
	bevel::{Relief, linear, panel, shadow_layers},
	contrast::{TEXT, readable},
	harpia::{CHIP, Finish, Lift, PANEL, PLATE, groove, ink, lit, plate, quiet, shadow, sky, text},
	metrics::concentric,
};

/// How thick a hairline is at `scale`.
pub(crate) fn hairline(scale: usize) -> usize {
	scale.div_ceil(2)
}

/// Draws `relief` over `rect`, rounded by `radius`, edged in hairlines.
pub(crate) fn surface(p: &mut Scene, rect: Rect, radius: usize, relief: Relief, scale: usize) {
	let finish = p.finish;
	let line = if finish == Finish::Contrast {
		scale
	} else {
		hairline(scale)
	};
	let radius = finish.radius(radius, rect.3);
	bevel::relief(p, rect, radius, finish.of(relief), line);
}

/// Which side of a bar faces the terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Facing {
	Below,
	Above,
	Right,
}

/// Draws a bar of the chrome, engraved where it meets the terminal.
pub(crate) fn bar(p: &mut Scene, (x, y, w, h): Rect, color: u32, scale: usize, facing: Facing) {
	let line = hairline(scale);
	let (cut, light) = p.finish.rule(color);
	p.rect(x, y, w, h, color);
	match facing {
		Facing::Below => {
			p.rect(x, (y + h).saturating_sub(2 * line), w, line, cut);
			p.rect(x, (y + h).saturating_sub(line), w, line, light);
		}
		Facing::Above => {
			p.rect(x, y, w, line, cut);
			p.rect(x, y + line, w, line, light);
		}
		Facing::Right => {
			p.rect((x + w).saturating_sub(2 * line), y, line, h, cut);
			p.rect((x + w).saturating_sub(line), y, line, h, light);
		}
	}
}

/// Draws the header: the terminal's own ground, lit from the window's top
/// edge and with no line under it. Other finishes are flat, and all but the
/// soft one ruled off.
pub(crate) fn header(p: &mut Scene, rect: Rect, colors: HeaderColors, scale: usize) {
	if p.finish != Finish::Steel {
		return bar(p, rect, colors.bar, scale, Facing::Below);
	}
	let top = sky(colors.bar, colors.accent);
	bevel::ramp(p, rect, 0, |row, rows| linear(top, colors.bar, row, rows));
}

/// The plate of a tab filled with `fill`: the open tab's own steel, or
/// steel in the color a program gave it.
pub(crate) fn tab_plate(colors: HeaderColors, fill: u32) -> Relief {
	if fill == colors.raised {
		plate(colors.bar, Lift::Rest)
	} else {
		crate::ui::harpia::over(fill, colors.bar)
	}
}

/// `colors` and `tab` with all that is written on the tab moved until it
/// reads on `steel`: a program may tint its tab any color.
pub(crate) fn tab_ink<'a>(
	mut colors: HeaderColors,
	mut tab: HeaderTab<'a>,
	steel: Relief,
) -> (HeaderColors, HeaderTab<'a>) {
	let fg = text(steel, colors.fg);
	let reads = |color| readable(color, fg, &[steel.top, steel.bottom], TEXT);
	(colors.fg, colors.dim) = (fg, reads(colors.dim));
	tab.label.colors = (reads(tab.label.colors.0), reads(tab.label.colors.1));
	tab.panes = tab.panes.map(reads);
	if let Some(Badge::Bell(color)) = &mut tab.badge {
		*color = reads(*color);
	}
	(colors, tab)
}

/// The middle color of `relief`'s face, which marks drawn over it blend
/// from.
pub(crate) fn middle(relief: Relief) -> u32 {
	linear(relief.top, relief.bottom, 1, 3)
}

/// The surface, fields and rows of `popover`; its text is the caller's.
/// Returns the style its text goes on in.
pub(crate) fn popover(p: &mut Scene, popover: &Popover) -> Style {
	let mut style = popover.style;
	let (scale, ground) = (style.scale, style.colors.raised);
	let radius = PANEL * scale;
	for (layer, (rect, _)) in shadow_layers(ground, popover.rect, scale)
		.into_iter()
		.enumerate()
	{
		p.round_rect(
			rect.0,
			rect.1,
			rect.2,
			rect.3,
			radius,
			shadow(ground, layer),
		);
	}
	let sheet = plate(ground, Lift::Low);
	surface(p, panel(popover.rect, scale), radius, sheet, scale);
	style.colors.bar = middle(sheet);
	style.colors.dim = quiet(style.colors.bar, style.colors.dim, style.colors.fg);
	let well = groove(style.colors.bar);
	surface(p, popover.field.rect, PLATE * scale, well, scale);
	style
}

/// Draws the lit steel under a selected row and returns the color its text
/// is written in, or the plain text color of any other row.
pub(crate) fn row(p: &mut Scene, style: Style, row: &PopoverRow) -> u32 {
	let (scale, colors) = (style.scale, style.colors);
	if !row.selected {
		return colors.fg;
	}
	let steel = lit(colors.bar, colors.fg, false);
	surface(p, row.rect, PLATE * scale, steel, scale);
	ink(colors.bar, colors.fg)
}

/// The keycap a row's hint is written on: cut into the sheet, or into the
/// lit steel of a `selected` row.
pub(crate) fn keycap(p: &mut Scene, rect: Rect, style: Style, selected: bool) {
	let (scale, colors) = (style.scale, style.colors);
	let ground = if selected {
		middle(lit(colors.bar, colors.fg, false))
	} else {
		colors.bar
	};
	let mut cap = groove(ground);
	if selected {
		cap = Relief {
			top: ground,
			bottom: ground,
			..cap
		};
	}
	surface(p, rect, CHIP * scale, cap, scale);
}

/// A popover's square button: a plate under the pointer, lit when on.
/// Returns the color its glyph is drawn in.
pub(crate) fn popover_button(p: &mut Scene, style: Style, button: &PopoverButton) -> u32 {
	let (scale, colors) = (style.scale, style.colors);
	if button.active {
		let steel = lit(colors.bar, colors.fg, button.hovered);
		surface(p, button.rect, PLATE * scale, steel, scale);
		return ink(colors.bar, colors.fg);
	}
	if button.hovered {
		let face = plate(colors.bar, Lift::High);
		surface(p, button.rect, PLATE * scale, face, scale);
		return text(face, colors.fg);
	}
	colors.dim
}

/// A button that stays down, or a row of a list: lit when `on`, a plate
/// under the pointer or when it is a button, and `bare` otherwise. Returns
/// the color of its label.
pub(crate) fn toggle(
	p: &mut Scene,
	style: ButtonStyle,
	rect: Rect,
	(on, hovered, bare): (bool, bool, bool),
	fg: u32,
) -> u32 {
	let (scale, ground) = (style.scale, style.background);
	p.focusable(rect);
	if on {
		surface(p, rect, PLATE * scale, lit(ground, fg, hovered), scale);
		return ink(ground, fg);
	}
	if bare && !hovered {
		return fg;
	}
	let lift = if hovered && !bare {
		Lift::High
	} else {
		Lift::Rest
	};
	let face = plate(ground, lift);
	surface(p, rect, PLATE * scale, face, scale);
	text(face, fg)
}

/// Draws a switch's `track` and `knob` on `ground`.
pub(crate) fn switch(
	p: &mut Scene,
	(track, knob): (Rect, Rect),
	(ground, fg): (u32, u32),
	on: bool,
	scale: usize,
) {
	let (well, face) = crate::ui::harpia::switch(ground, fg, on);
	surface(p, track, track.3 / 2, well, scale);
	// The knob keeps its own outline: it is what tells it from the track.
	bevel::relief(p, knob, knob.3 / 2, face, hairline(scale));
}

/// Draws a groove holding choices on `ground`, the `chosen` one, if any, a
/// plate in it.
pub(crate) fn choices(
	p: &mut Scene,
	(track, chosen): (Rect, Option<Rect>),
	ground: u32,
	scale: usize,
) {
	let radius = PLATE * scale;
	surface(p, track, radius, groove(ground), scale);
	if let Some(chosen) = chosen {
		let inner = concentric(radius, 2 * scale);
		surface(p, chosen, inner, plate(ground, Lift::High), scale);
	}
}

#[cfg(test)]
#[path = "harpia_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "finish_tests.rs"]
mod finish_tests;

#[cfg(test)]
#[path = "harpia_record_tests.rs"]
mod record_tests;
