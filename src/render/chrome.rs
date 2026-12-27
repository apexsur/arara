//! Window chrome drawn with any [`Pen`]: bordered buttons and lines of UI
//! text, laid out once for the software painter and the GPU's quads alike.
use super::{
	blend::blend,
	glyphs::FontSet,
	painter::{ButtonStyle, glyph_top},
	pen::{Ink, Pen},
};
use crate::ui::{
	bevel::{Look, Relief, bands, dark, linear, raised},
	harpia::{self, Lift},
	metrics::{Corner, concentric},
};

/// A rounded button at `(x, y, w, h)`: an outline, and a face inside it
/// tinted by the accent when `hovered`.
pub(crate) fn button(
	pen: &mut impl Pen,
	(x, y, w, h): (usize, usize, usize, usize),
	style: ButtonStyle,
	hovered: bool,
) {
	let s = style.scale;
	if style.look == Look::Harpia {
		let lift = if hovered { Lift::High } else { Lift::Rest };
		let (radius, line) = (harpia::PLATE * s, super::harpia::hairline(s));
		return relief(
			pen,
			(x, y, w, h),
			radius,
			harpia::plate(style.background, lift),
			line,
		);
	}
	if style.look == Look::Bevel {
		let share = if hovered {
			(style.accent, 70)
		} else {
			(style.border, 38)
		};
		let face = raised(
			blend(style.background, share.0, share.1),
			dark(style.background),
		);
		return relief(pen, (x, y, w, h), Corner::Button.radius(s), face, s);
	}
	let (outline, face) = if hovered {
		(style.accent, blend(style.background, style.accent, 52))
	} else {
		(
			blend(style.background, style.border, 90),
			blend(style.background, style.border, 38),
		)
	};
	pen.round_rect((x, y, w, h), Corner::Button.radius(s), outline);
	let inner = (
		x + s,
		y + s,
		w.saturating_sub(2 * s),
		h.saturating_sub(2 * s),
	);
	pen.round_rect(inner, concentric(Corner::Button.radius(s), s), face);
}

/// A button lit from above in the layers of `render::bevel::relief`,
/// through any pen, its lines `s` thick.
fn relief(
	pen: &mut impl Pen,
	rect: (usize, usize, usize, usize),
	radius: usize,
	lit: Relief,
	s: usize,
) {
	let (x, y, w, h) = rect;
	pen.round_rect(rect, radius, lit.edge);
	if w <= 2 * s || h <= 3 * s {
		return;
	}
	let inner = concentric(radius, s);
	let (ix, iy, iw, ih) = (x + s, y + s, w - 2 * s, h - 2 * s);
	pen.round_rect((ix, iy, iw, ih), inner, lit.shade);
	pen.round_rect((ix, iy, iw, ih - s), inner, lit.light);
	let face_rect = (ix, iy + s, iw, ih - 2 * s);
	pen.round_rect(face_rect, inner, blend(lit.top, lit.bottom, 128));
	let shade = |row, rows| linear(lit.top, lit.bottom, row, rows);
	for ((bx, by, bw, bh), color) in bands(face_rect, inner, shade) {
		pen.rect(bx, by, bw, bh, color);
	}
}

/// A line of `text` from the UI `fonts` whose top edge is `y`, its baseline
/// `ascent` below, clipped to `(x, y, width, height)` and the pen's surface.
#[allow(clippy::too_many_arguments)]
pub(crate) fn text_clipped(
	pen: &mut impl Pen,
	fonts: &mut FontSet,
	at: (usize, usize),
	text: &str,
	px: f32,
	ascent: i32,
	color: u32,
	clip: (usize, usize, usize, usize),
) {
	line(pen, fonts, at, text, (px, ascent, color), clip, false);
}

/// A line of `text` as [`text_clipped`] draws it, in the fonts' monospace
/// face.
#[allow(clippy::too_many_arguments)]
pub(crate) fn mono_clipped(
	pen: &mut impl Pen,
	fonts: &mut FontSet,
	at: (usize, usize),
	text: &str,
	px: f32,
	ascent: i32,
	color: u32,
	clip: (usize, usize, usize, usize),
) {
	line(pen, fonts, at, text, (px, ascent, color), clip, true);
}

/// A line of `text`, from the monospace face when `mono`.
fn line(
	pen: &mut impl Pen,
	fonts: &mut FontSet,
	(x, y): (usize, usize),
	text: &str,
	(px, ascent, color): (f32, i32, u32),
	(clip_x, clip_y, clip_width, clip_height): (usize, usize, usize, usize),
	mono: bool,
) {
	let (width, height) = pen.size();
	let clip_right = clip_x.saturating_add(clip_width).min(width) as i32;
	let clip_bottom = clip_y.saturating_add(clip_height).min(height) as i32;
	let clip = (clip_x as i32, clip_y as i32, clip_right, clip_bottom);
	let mut cursor_x = x as i32;
	for ch in text.chars() {
		let (glyph, ink) = if mono {
			(fonts.mono_glyph(ch, px), Ink::Mono(ch, px))
		} else {
			(fonts.glyph(ch, px), Ink::Ui(ch, px))
		};
		let origin = (cursor_x + glyph.metrics.xmin, glyph_top(glyph, y, ascent));
		pen.glyph(glyph, ink, origin, clip, color);
		cursor_x += glyph.metrics.advance_width.ceil() as i32;
		if cursor_x >= clip_right {
			break;
		}
	}
}
