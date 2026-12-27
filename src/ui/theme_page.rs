//! Where the Settings window's Theme page puts its color picker, sample and
//! swatches, in physical pixels, and what a press on them does. The page
//! draws and hit-tests against the same rectangles.
use super::{hsv::Hsv, settings_layout::NARROW};
use crate::theme_custom::{NAMED, SLOTS};

pub(crate) type Rect = (usize, usize, usize, usize);

/// The room at the page's sides, in logical pixels.
const SIDE: usize = 24;
/// The picker's width beside the sample.
const PICKER: usize = 264;

/// What is under a press on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
	/// The square of the chosen hue: whiter to the left, darker down.
	Shade,
	/// The strip of hues.
	Hue,
	/// The field with the color's hex digits.
	Hex,
	/// A color of the theme, by its place in [`SLOTS`].
	Slot(usize),
	/// An arrow beside the theme to start from: -1 or +1.
	Base(isize),
	/// Takes that theme's colors.
	Start,
}

/// The page's places for a page `width` physical pixels wide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Places {
	pub shade: Rect,
	pub hue: Rect,
	pub hex: Rect,
	pub sample: Rect,
	/// The arrows and, between them, the theme to start from.
	pub back: Rect,
	pub start: Rect,
	pub on: Rect,
	pub slots: [Rect; SLOTS.len()],
	/// The two cards' tops and bottoms, in logical pixels.
	pub cards: [(usize, usize); 2],
	/// Whether the swatches' names fit beside them.
	pub named: bool,
}

/// Lays the page out: the picker beside the sample, or over it on a page
/// as narrow as a phone's.
pub(crate) fn places(width: usize, s: usize) -> Places {
	let page = width / s.max(1);
	let room = page.saturating_sub(2 * SIDE);
	let wide = page >= NARROW;
	let picker = if wide { PICKER } else { room };
	let end = SIDE + room;
	// Tops, heights: the square, the strip, the field and the sample.
	let (shade, hue, field, sample, rows, cards) = if wide {
		let sample = (
			SIDE + PICKER + 16,
			108,
			room.saturating_sub(PICKER + 16),
			236,
		);
		let rows = [378, 430, 476];
		((108, 164), 284, 314, sample, rows, [(95, 356), (366, 524)])
	} else {
		let sample = (SIDE, 292, room, 84);
		let rows = [396, 438, 480];
		((108, 110), 228, 254, sample, rows, [(95, 384), (388, 524)])
	};
	let label = if wide { 72 } else { 0 };
	let slot = |index: usize| {
		if index < NAMED {
			let each = (room + 8) / NAMED;
			let w = if wide { 30 } else { each.saturating_sub(8) };
			return (SIDE + index * each, rows[0], w, 30);
		}
		let (column, row) = ((index - NAMED) % 8, (index - NAMED) / 8);
		let each = (room + 6).saturating_sub(label) / 8;
		let left = SIDE + label + column * each;
		(left, rows[1 + row], each.saturating_sub(6), 34)
	};
	let scaled = |(x, y, w, h): Rect| (x * s, y * s, w * s, h * s);
	Places {
		shade: scaled((SIDE, shade.0, picker, shade.1)),
		hue: scaled((SIDE, hue, picker, 18)),
		hex: scaled(((SIDE + picker).saturating_sub(104), field, 104, 30)),
		sample: scaled(sample),
		back: scaled((end.saturating_sub(252), 24, 32, 30)),
		start: scaled((end.saturating_sub(216), 24, 180, 30)),
		on: scaled((end.saturating_sub(32), 24, 32, 30)),
		slots: std::array::from_fn(|index| scaled(slot(index))),
		cards,
		named: wide,
	}
}

fn holds((x, y, w, h): Rect, (px, py): (usize, usize)) -> bool {
	(x..x + w).contains(&px) && (y..y + h).contains(&py)
}

impl Places {
	/// What a press at `point` is on. A named color's name counts as it.
	pub(crate) fn part(&self, point: (usize, usize), s: usize) -> Option<Part> {
		let fixed = [
			(self.shade, Part::Shade),
			(self.hue, Part::Hue),
			(self.hex, Part::Hex),
			(self.back, Part::Base(-1)),
			(self.start, Part::Start),
			(self.on, Part::Base(1)),
		];
		let slot = |index: usize| {
			let (x, y, w, h) = self.slots[index];
			let named = self.named && index < NAMED;
			let w = if named { w + 80 * s } else { w };
			holds((x, y, w, h), point)
		};
		let found = fixed.into_iter().find(|&(rect, _)| holds(rect, point));
		found
			.map(|(_, part)| part)
			.or_else(|| (0..SLOTS.len()).find(|&index| slot(index)).map(Part::Slot))
	}

	/// `color` with what the pointer at `point` picks while `held` on the
	/// square or the strip; past their edges it stays at the edge.
	pub(crate) fn picked(&self, held: Part, (px, py): (f64, f64), color: Hsv) -> Hsv {
		let along = |at: f64, from: usize, length: usize| {
			let share = (at - from as f64) / length.saturating_sub(1).max(1) as f64;
			share.clamp(0.0, 1.0) as f32
		};
		match held {
			Part::Shade => {
				let (x, y, w, h) = self.shade;
				Hsv {
					saturation: along(px, x, w),
					value: 1.0 - along(py, y, h),
					..color
				}
			}
			// The strip's end is its start again, a hue that would jump back.
			Part::Hue => Hsv {
				hue: along(px, self.hue.0, self.hue.2).min(0.9999),
				..color
			},
			_ => color,
		}
	}

	/// The centers of the marks that show `color` on the square and the strip.
	pub(crate) fn marks(&self, color: Hsv) -> [(usize, usize); 2] {
		let at = |from: usize, length: usize, share: f32| {
			from + (length.saturating_sub(1) as f32 * share).round() as usize
		};
		let ((x, y, w, h), hue) = (self.shade, self.hue);
		[
			(at(x, w, color.saturation), at(y, h, 1.0 - color.value)),
			(at(hue.0, hue.2, color.hue), hue.1 + hue.3 / 2),
		]
	}
}

/// The pixels of a picker's area `(width, height)` large with corners cut
/// to `radius`, each `0xAARRGGBB` in what `color` says for its share of the
/// way across and down.
pub(crate) fn pixels(
	(width, height): (usize, usize),
	radius: usize,
	color: impl Fn(f32, f32) -> u32,
) -> Vec<u32> {
	let share = |at: usize, length: usize| at as f32 / length.saturating_sub(1).max(1) as f32;
	// How far a pixel's middle is past the last one before a corner.
	let past = |at: usize, length: usize| {
		let (middle, radius) = (at as f32 + 0.5, radius as f32);
		(radius - middle)
			.max(middle - (length as f32 - radius))
			.max(0.0)
	};
	let mut pixels = Vec::with_capacity(width * height);
	for y in 0..height {
		for x in 0..width {
			let (across, down) = (past(x, width), past(y, height));
			let corner = across > 0.0 && down > 0.0;
			let out = across.hypot(down) - radius as f32;
			let cover = if corner {
				(0.5 - out).clamp(0.0, 1.0)
			} else {
				1.0
			};
			let alpha = (cover * 255.0).round() as u32;
			pixels.push(alpha << 24 | color(share(x, width), share(y, height)));
		}
	}
	pixels
}

#[cfg(test)]
#[path = "theme_page_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "theme_page_places_tests.rs"]
mod places_tests;
