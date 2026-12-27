//! The Settings window's Theme page: picking the colors of the user's own
//! theme on a square of shades and a strip of hues or as hex digits,
//! starting from any built-in theme, with a sample of the result.
use super::{
	SettingsEditor, settings_harpia,
	settings_pen::Pen,
	settings_view::{step_theme, theme_label},
};
use crate::{
	graphics::Bitmap,
	render::{
		blend::blend,
		harpia::surface,
		optical::label_top,
		painter::ButtonStyle,
		scene::{Rect, Scene},
	},
	theme::{Theme, ThemeKind},
	theme_custom::{Colors, NAMED, SLOTS},
	ui::{
		contrast::ratio,
		harpia::{PLATE, groove},
		hsv::{Hsv, from_hex},
		metrics::Corner,
		theme_page::{Part, Places, pixels, places},
	},
};
use std::sync::Arc;

/// The theme being made.
#[derive(Debug)]
pub(crate) struct ThemeMaker {
	pub(crate) colors: Colors,
	/// Whether they are the user's: picked here, or in the config already.
	pub(crate) own: bool,
	/// The color being changed, by its place in [`SLOTS`].
	pub(crate) slot: usize,
	/// Where the picker is: a gray keeps the hue it came from.
	pub(crate) shade: Hsv,
	/// The hex digits typed so far, until there are six.
	pub(crate) typed: String,
	/// The built-in theme Start takes the colors of.
	pub(crate) base: ThemeKind,
	/// What the pointer holds, from its press to its release.
	pub(crate) held: Option<Part>,
	pictures: Option<Pictures>,
}

/// The square and the strip as drawn last, and what they were drawn for.
#[derive(Debug)]
struct Pictures {
	key: (u32, Rect, Rect),
	shade: Arc<Bitmap>,
	hue: Arc<Bitmap>,
}

impl ThemeMaker {
	/// The user's colors in config `text`, else those of `current`, the
	/// theme it chooses.
	pub(crate) fn load(text: &str, current: &Theme) -> Self {
		let saved = Colors::saved(text, current);
		let base = match current.kind {
			ThemeKind::Custom => ThemeKind::Arara,
			kind => kind,
		};
		let mut maker = Self {
			colors: saved.unwrap_or(Colors::of(current)),
			own: saved.is_some(),
			slot: 0,
			shade: Hsv::default(),
			typed: String::new(),
			base,
			held: None,
			pictures: None,
		};
		maker.select(0);
		maker
	}

	/// Shows the color at `slot` in the picker.
	pub(crate) fn select(&mut self, slot: usize) {
		self.slot = slot.min(SLOTS.len() - 1);
		self.typed.clear();
		self.shade = Hsv::of(self.colors.0[self.slot], self.shade);
	}

	/// Moves to the slot `step` places on, round the ends.
	pub(crate) fn step(&mut self, step: isize) {
		let count = SLOTS.len() as isize;
		self.select((self.slot as isize + step).rem_euclid(count) as usize);
	}

	/// Makes the chosen color `rgb`.
	fn set(&mut self, rgb: u32, shade: Hsv) {
		self.colors.0[self.slot] = rgb;
		(self.own, self.shade) = (true, shade);
		self.typed.clear();
	}

	/// Takes a press on `part`, with the pointer at `at` on the page's
	/// `places`; whether it changed the colors.
	pub(crate) fn press(&mut self, part: Part, at: (f64, f64), places: &Places) -> bool {
		match part {
			Part::Shade | Part::Hue => {
				self.held = Some(part);
				return self.drag(at, places);
			}
			Part::Slot(slot) => self.select(slot),
			Part::Hex => self.typed.clear(),
			Part::Base(step) => {
				self.base = step_theme(self.base, step);
				if self.base == ThemeKind::Custom {
					self.base = step_theme(self.base, step);
				}
			}
			Part::Start => {
				self.colors = Colors::of(&Theme::from_kind(self.base));
				self.own = true;
				self.select(self.slot);
				return true;
			}
		}
		false
	}

	/// Follows the pointer to `at` while it holds the square or the strip;
	/// whether it does.
	pub(crate) fn drag(&mut self, at: (f64, f64), places: &Places) -> bool {
		let Some(held) = self.held else {
			return false;
		};
		let shade = places.picked(held, at, self.shade);
		self.set(shade.rgb(), shade);
		true
	}

	/// Takes typed or pasted `text` into the hex field; whether it made a
	/// color. A whole color pasted takes the place of what was typed.
	pub(crate) fn write(&mut self, text: &str) -> bool {
		let whole = from_hex(text);
		if whole.is_none() {
			let digits = text.chars().filter(char::is_ascii_hexdigit);
			let room = 6 - self.typed.len();
			self.typed.extend(digits.take(room));
		}
		let Some(rgb) = whole.or_else(|| from_hex(&self.typed)) else {
			return false;
		};
		self.set(rgb, Hsv::of(rgb, self.shade));
		true
	}

	/// Draws the square and the strip for `places` again if they changed.
	pub(crate) fn refresh(&mut self, places: &Places, s: usize) {
		let hue = self.shade.hue;
		let key = (hue.to_bits(), places.shade, places.hue);
		if self.pictures.as_ref().is_some_and(|had| had.key == key) {
			return;
		}
		let radius = Corner::Control.radius(s);
		let picture = |(_, _, w, h): Rect, color: &dyn Fn(f32, f32) -> Hsv| {
			let pixels = pixels((w, h), radius, |x, y| color(x, y).rgb());
			Arc::new(Bitmap::new(w, h, pixels))
		};
		let shade = |x: f32, y: f32| Hsv {
			hue,
			saturation: x,
			value: 1.0 - y,
		};
		let strip = |x: f32, _| Hsv {
			hue: x,
			saturation: 1.0,
			value: 1.0,
		};
		self.pictures = Some(Pictures {
			key,
			shade: picture(places.shade, &shade),
			hue: picture(places.hue, &strip),
		});
	}
}

impl SettingsEditor {
	/// Says what changing the theme's colors did: they are the Custom
	/// theme's, which Save turns on.
	pub(super) fn recolored(&mut self) {
		self.theme = ThemeKind::Custom;
		self.status = "Your theme changed. Click Save to use it.".into();
	}
}

/// The theme config `text` and the environment choose.
pub(super) fn chosen(text: &str) -> Theme {
	let env = crate::variables::text("ARARA_THEME");
	Theme::from_config(text, env.as_deref(), None)
}

/// Draws the page.
pub(super) fn compose_theme(
	maker: &ThemeMaker,
	style: ButtonStyle,
	p: &mut Scene,
	pen: &mut Pen,
	hovered: &dyn Fn(usize, usize, usize, usize) -> bool,
) {
	let s = pen.scale;
	let places = places(p.width, s);
	pen.text(p, 24 * s, 28, "Theme", 1.0);
	pen.hint(p, "Pick a color below, then drag or type to change it.");
	base(maker, style, p, pen, (&places, hovered));
	let spans = places.cards.map(|(top, bottom)| (top, bottom, &[][..]));
	let style = settings_harpia::cards(p, style, &spans);
	picker(maker, style, p, pen, &places);
	sample(&maker.colors, p, pen, places.sample);
	swatches(maker, style, p, pen, &places);
}

/// The built-in theme to start from, between its arrows.
fn base(
	maker: &ThemeMaker,
	style: ButtonStyle,
	p: &mut Scene,
	pen: &mut Pen,
	(places, hovered): (&Places, &dyn Fn(usize, usize, usize, usize) -> bool),
) {
	let label = format!("Start from {}", theme_label(maker.base));
	let label = pen.fit(&label, places.start.2.saturating_sub(16 * pen.scale), 0.68);
	for (rect, text) in [
		(places.back, "‹"),
		(places.start, label.as_str()),
		(places.on, "›"),
	] {
		p.button(rect, style, hovered(rect.0, rect.1, rect.2, rect.3));
		pen.label(p, rect, text, 0.68, pen.color);
	}
}

/// The square, the strip and the chosen color's name and hex digits.
fn picker(maker: &ThemeMaker, style: ButtonStyle, p: &mut Scene, pen: &mut Pen, places: &Places) {
	let s = pen.scale;
	if let Some(pictures) = &maker.pictures {
		for (rect, bitmap) in [(places.shade, &pictures.shade), (places.hue, &pictures.hue)] {
			let at = (rect.0 as isize, rect.1 as isize);
			p.image(bitmap.clone(), at, rect, (1, 1));
		}
	}
	let color = maker.colors.0[maker.slot];
	let pure = Hsv {
		hue: maker.shade.hue,
		saturation: 1.0,
		value: 1.0,
	};
	let [shade, hue] = places.marks(maker.shade);
	for ((x, y), fill) in [(shade, color), (hue, pure.rgb())] {
		// A white ring in a dark one shows on any color.
		for (size, ink) in [(18, 0x202020), (16, 0xffffff), (12, fill)] {
			let half = size * s / 2;
			let at = (x.saturating_sub(half), y.saturating_sub(half));
			p.round_rect(at.0, at.1, size * s, size * s, half, ink);
		}
	}
	p.focusable(places.hex);
	surface(p, places.hex, PLATE * s, groove(style.background), s);
	let (digits, ink) = if maker.typed.is_empty() {
		(format!("#{color:06x}"), pen.color)
	} else {
		let muted = settings_harpia::muted(style, pen.color);
		(format!("#{}", maker.typed), muted)
	};
	let (x, y, w, h) = places.hex;
	let left = x + w.saturating_sub(pen.mono_width("#000000", 0.76)) / 2;
	written(pen, p, (left, y, h), &digits, (0.76, ink), true);
	let (ink, name) = (pen.color, SLOTS[maker.slot].1);
	written(pen, p, (places.shade.0, y, h), name, (0.8, ink), false);
}

/// Writes `text` from `left`, its capitals in the middle of the `height`
/// under `top`; `mono` in the terminal's face.
fn written(
	pen: &mut Pen,
	p: &mut Scene,
	(left, top, height): (usize, usize, usize),
	text: &str,
	(size, color): (f32, u32),
	mono: bool,
) {
	let px = pen.px * size;
	let (top, ascent) = label_top(pen.fonts, px, (top, height));
	if mono {
		return p.mono_text(left, top, text, px, ascent, color);
	}
	p.text(pen.fonts, left, top, text, px, ascent, color);
}

/// A few lines of a terminal in `colors`.
fn sample(colors: &Colors, p: &mut Scene, pen: &mut Pen, (x, y, w, h): Rect) {
	const SIZE: f32 = 0.74;
	let s = pen.scale;
	let theme = colors.theme();
	let radius = Corner::Popover.radius(s);
	p.round_rect(x, y, w, h, radius, theme.border);
	p.round_rect(x + s, y + s, w - 2 * s, h - 2 * s, radius - s, theme.bg);
	let (ink, selection) = theme.selection.unwrap_or((theme.bg, theme.fg));
	let [_, red, green, yellow, blue, magenta, cyan, _] = theme.palette;
	let gray = colors.0[NAMED + 8];
	let lines: [&[(&str, u32)]; 8] = [
		&[
			("~/arara ", blue),
			("main ", magenta),
			("❯ ", green),
			("cargo test", theme.fg),
		],
		&[("running 3 tests", theme.fg)],
		&[("test colors ... ", theme.fg), ("ok", green)],
		&[("test shades ... ", theme.fg), ("FAILED", red)],
		&[("warning", yellow), (": unused hue", theme.fg)],
		&[("  --> ", cyan), ("src/theme.rs:12", theme.fg)],
		&[("// a quiet comment", gray)],
		&[("❯ ", green)],
	];
	// A short sample ends in the line with the cursor too.
	let (step, count) = if h < 200 * s {
		(22 * s, 3)
	} else {
		(27 * s, 8)
	};
	let first = y + h.saturating_sub(count * step) / 2;
	let shown = lines[..count - 1].iter().chain(&lines[7..]);
	let (left, end) = (x + 14 * s, x + w.saturating_sub(12 * s));
	for (row, line) in shown.enumerate() {
		let top = first + row * step;
		let mut at = left;
		for &(text, color) in *line {
			let text = pen.mono_fit(text, end.saturating_sub(at), SIZE);
			let wide = pen.mono_width(&text, SIZE);
			let mut color = color;
			if text == "src/theme.rs:12" {
				p.rect(at, top + 3 * s, wide, step - 6 * s, selection);
				color = ink;
			}
			written(pen, p, (at, top, step), &text, (SIZE, color), true);
			at += wide;
		}
		if row + 1 == count {
			let cell = pen.mono_width("0", SIZE);
			p.rect(at, top + 4 * s, cell, step - 8 * s, colors.0[2]);
		}
	}
}

/// Every color of the theme, the chosen one in a ring.
fn swatches(maker: &ThemeMaker, style: ButtonStyle, p: &mut Scene, pen: &mut Pen, places: &Places) {
	let s = pen.scale;
	let muted = settings_harpia::muted(style, pen.color);
	let radius = Corner::Control.radius(s);
	if places.named {
		for (row, name) in [(NAMED, "Normal"), (NAMED + 8, "Bright")] {
			let (_, y, _, h) = places.slots[row];
			written(pen, p, (24 * s, y, h), name, (0.7, muted), false);
		}
	}
	for (index, &rect) in places.slots.iter().enumerate() {
		let ((x, y, w, h), color) = (rect, maker.colors.0[index]);
		let chosen = index == maker.slot;
		p.focusable(rect);
		if chosen {
			p.round_rect(
				x - 3 * s,
				y - 3 * s,
				w + 6 * s,
				h + 6 * s,
				radius + 3 * s,
				pen.color,
			);
			let gap = (x - s, y - s, w + 2 * s, h + 2 * s);
			p.round_rect(gap.0, gap.1, gap.2, gap.3, radius + s, style.background);
		} else if ratio(color, style.background) < 1.3 {
			// A color close to the card's gets an edge to be seen by.
			let edge = blend(style.background, pen.color, 70);
			p.round_rect(x - s, y - s, w + 2 * s, h + 2 * s, radius + s, edge);
		}
		p.round_rect(x, y, w, h, radius, color);
		if places.named && index < NAMED {
			let ink = if chosen { pen.color } else { muted };
			let at = (x + w + 10 * s, y, h);
			written(pen, p, at, SLOTS[index].1, (0.7, ink), false);
		}
	}
}

#[cfg(test)]
#[path = "settings_theme_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "settings_theme_draw_tests.rs"]
mod draw_tests;
