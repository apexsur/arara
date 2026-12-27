//! The keys above a phone's on-screen keyboard, recorded on a [`Scene`].
use super::{
	glyphs::FontSet,
	harpia::{Facing, bar, toggle},
	header::centered_text,
	painter::ButtonStyle,
	scene::{Rect, Scene},
};
use crate::ui::{
	bevel::Look,
	key_bar::{BarKey, KEYS, key_rects},
};

/// Draws the keys in `strip` in `style`, on its background, labeled at `px`
/// in `fg`; Ctrl is lit while it is `held`.
pub(crate) fn draw_keys(
	p: &mut Scene,
	fonts: &mut FontSet,
	strip: Rect,
	style: ButtonStyle,
	(px, fg): (f32, u32),
	held: bool,
) {
	let (x, y, w, h) = strip;
	let steel = style.look == Look::Harpia;
	if steel {
		bar(p, strip, style.background, style.scale, Facing::Above);
	} else {
		p.rect(x, y, w, h, style.background);
	}
	for (rect, key) in key_rects((x, y), w, style.scale) {
		let lit = held && key == BarKey::Ctrl;
		let mut color = fg;
		if steel {
			color = toggle(p, style, rect, (lit, false, false), fg);
		} else {
			p.button(rect, style, lit);
		}
		let label = KEYS.iter().find(|(k, _)| *k == key).map_or("", |(_, l)| l);
		let center = (rect.0 + rect.2 / 2, rect.1 + rect.3 / 2);
		centered_text(p, fonts, label, center, px, color);
	}
}

#[cfg(test)]
#[path = "key_bar_tests.rs"]
mod tests;
