//! Tests of exactly where the Theme page's parts are, on a window's page
//! and on a phone's, and of what the picker reads at its edges.
use super::{Part, Places, Rect, places};
use crate::{
	theme_custom::{NAMED, SLOTS},
	ui::{hsv::Hsv, settings_layout::NARROW},
};

fn center((x, y, w, h): Rect) -> (usize, usize) {
	(x + w / 2, y + h / 2)
}

fn fixed(at: &Places) -> [(&'static str, Rect); 7] {
	[
		("shade", at.shade),
		("hue", at.hue),
		("hex", at.hex),
		("sample", at.sample),
		("back", at.back),
		("start", at.start),
		("on", at.on),
	]
}

#[test]
fn a_windows_page_has_the_picker_beside_the_sample() {
	assert_eq!(
		fixed(&places(760, 1)),
		[
			("shade", (24, 108, 264, 164)),
			("hue", (24, 284, 264, 18)),
			("hex", (184, 314, 104, 30)),
			("sample", (304, 108, 432, 236)),
			("back", (484, 24, 32, 30)),
			("start", (520, 24, 180, 30)),
			("on", (704, 24, 32, 30)),
		]
	);
}

#[test]
fn a_phones_page_has_the_picker_over_the_sample_across_its_width() {
	assert_eq!(
		fixed(&places(375, 1)),
		[
			("shade", (24, 108, 327, 110)),
			("hue", (24, 228, 327, 18)),
			("hex", (247, 254, 104, 30)),
			("sample", (24, 292, 327, 84)),
			("back", (99, 24, 32, 30)),
			("start", (135, 24, 180, 30)),
			("on", (319, 24, 32, 30)),
		]
	);
}

#[test]
fn the_page_changes_shape_at_the_width_every_page_does() {
	let (under, from) = (places(NARROW - 1, 1), places(NARROW, 1));
	assert!(!under.named && from.named);
	assert!(under.sample.1 > under.hue.1, "the sample is below");
	assert_eq!(from.sample.1, from.shade.1, "the sample is beside");
	assert_eq!(under.cards, [(95, 384), (388, 524)]);
	assert_eq!(from.cards, [(95, 356), (366, 524)]);
}

#[test]
fn swatches_stand_in_three_rows_named_ones_first() {
	for (width, tops, height) in [
		(760, [378, 430, 476], [30, 34]),
		(375, [396, 438, 480], [30, 34]),
	] {
		let at = places(width, 1);
		for (index, &(_, y, _, h)) in at.slots.iter().enumerate() {
			let row = match index {
				0..NAMED => 0,
				_ => 1 + (index - NAMED) / 8,
			};
			assert_eq!(y, tops[row], "slot {index} on {width}");
			assert_eq!(h, height[row.min(1)], "slot {index} on {width}");
		}
	}
}

#[test]
fn a_bright_color_is_right_under_its_normal_one() {
	for width in [320, 375, 430, 700, 760, 1200] {
		let at = places(width, 1);
		for index in 0..8 {
			let (normal, bright) = (at.slots[NAMED + index], at.slots[NAMED + 8 + index]);
			assert_eq!((normal.0, normal.2), (bright.0, bright.2), "{index}");
			assert!(normal.1 + normal.3 < bright.1, "{index}");
		}
	}
}

#[test]
fn swatches_of_a_row_are_evenly_apart_and_alike() {
	for width in [320, 375, 430, 700, 760, 1200] {
		let at = places(width, 1);
		let rows = [0..NAMED, NAMED..NAMED + 8, NAMED + 8..SLOTS.len()];
		for row in rows {
			let row = &at.slots[row];
			let step = row[1].0 - row[0].0;
			for pair in row.windows(2) {
				assert_eq!(pair[1].0 - pair[0].0, step, "on {width}");
				assert_eq!(pair[0].2, pair[1].2, "on {width}");
			}
			assert!(step > row[0].2, "with room between them on {width}");
		}
	}
}

#[test]
fn a_phones_swatches_are_wide_enough_to_touch() {
	for width in [360, 375, 390, 430] {
		for (index, (_, _, w, h)) in places(width, 1).slots.into_iter().enumerate() {
			assert!(w >= 32 && h >= 30, "slot {index} is {w}x{h} on {width}");
		}
	}
}

#[test]
fn every_place_grows_with_the_scale() {
	for width in [375, 760] {
		let one = places(width, 1);
		for scale in [2, 3] {
			let grown = places(width * scale, scale);
			let by = |(x, y, w, h): Rect| (x * scale, y * scale, w * scale, h * scale);
			for ((name, a), (_, b)) in fixed(&one).into_iter().zip(fixed(&grown)) {
				assert_eq!(by(a), b, "{name} at {scale}");
			}
			for (a, b) in one.slots.into_iter().zip(grown.slots) {
				assert_eq!(by(a), b);
			}
			assert_eq!(one.cards, grown.cards, "cards are in logical pixels");
		}
	}
}

#[test]
fn a_page_with_no_room_at_all_is_laid_out_without_a_panic() {
	for width in [0, 1, 20, 47, 48, 49, 100, 250] {
		for scale in [0, 1, 2, 3] {
			let at = places(width, scale);
			assert!(!at.named);
			assert_eq!(at.part((usize::MAX, 0), scale), None);
		}
	}
}

#[test]
fn a_press_in_the_middle_of_each_part_is_on_it() {
	for (width, scale) in [(760, 1), (1520, 2), (375, 1), (1125, 3)] {
		let at = places(width, scale);
		for (rect, part) in [
			(at.shade, Part::Shade),
			(at.hue, Part::Hue),
			(at.hex, Part::Hex),
			(at.back, Part::Base(-1)),
			(at.start, Part::Start),
			(at.on, Part::Base(1)),
		] {
			assert_eq!(at.part(center(rect), scale), Some(part), "on {width}");
		}
		for (index, &slot) in at.slots.iter().enumerate() {
			let found = at.part(center(slot), scale);
			assert_eq!(found, Some(Part::Slot(index)), "on {width}");
		}
		assert_eq!(at.part(center(at.sample), scale), None, "only a picture");
	}
}

#[test]
fn the_names_beside_swatches_end_before_the_next_one() {
	for width in [NARROW, 700, 760, 1000] {
		let at = places(width, 1);
		for index in 0..NAMED {
			let (x, y, w, _) = at.slots[index];
			let name = (x + w + 20, y + 10);
			assert_eq!(at.part(name, 1), Some(Part::Slot(index)), "on {width}");
		}
		// The sixteen numbered ones have none.
		let (x, y, w, h) = at.slots[SLOTS.len() - 1];
		assert_eq!(at.part((x + w + 1, y + h / 2), 1), None);
	}
	let narrow = places(375, 1);
	let (x, y, w, _) = narrow.slots[NAMED - 1];
	assert_eq!(narrow.part((x + w + 1, y), 1), None, "no name, no press");
}

const TEAL: Hsv = Hsv {
	hue: 0.5,
	saturation: 0.6,
	value: 0.4,
};

#[test]
fn the_squares_corners_are_the_ends_of_saturation_and_value() {
	for width in [375, 760] {
		let at = places(width, 1);
		let (x, y, w, h) = at.shade;
		let (left, top) = (x as f64, y as f64);
		let (right, bottom) = ((x + w - 1) as f64, (y + h - 1) as f64);
		for (point, saturation, value) in [
			((left, top), 0.0, 1.0),
			((right, top), 1.0, 1.0),
			((left, bottom), 0.0, 0.0),
			((right, bottom), 1.0, 0.0),
		] {
			let picked = at.picked(Part::Shade, point, TEAL);
			assert_eq!((picked.saturation, picked.value), (saturation, value));
			assert_eq!(picked.hue, TEAL.hue, "the hue is the strip's to change");
		}
	}
}

#[test]
fn the_strip_runs_once_round_the_wheel() {
	let at = places(760, 1);
	let (x, y, w, _) = at.hue;
	let mut before = -1.0;
	for step in 0..w {
		let picked = at.picked(Part::Hue, ((x + step) as f64, y as f64), TEAL);
		assert!(picked.hue > before, "always onward");
		assert!(picked.hue < 1.0, "never back at the start");
		assert_eq!((picked.saturation, picked.value), (0.6, 0.4));
		before = picked.hue;
	}
	let hue = |share: f64| {
		let point = (x as f64 + share * (w - 1) as f64, y as f64);
		let pure = Hsv {
			saturation: 1.0,
			value: 1.0,
			..at.picked(Part::Hue, point, TEAL)
		};
		pure.rgb()
	};
	for (share, color) in [
		(0.0, 0xff0000),
		(1.0 / 3.0, 0x00ff00),
		(2.0 / 3.0, 0x0000ff),
	] {
		assert_eq!(hue(share), color, "{share}");
	}
}

#[test]
fn holding_anything_else_picks_nothing() {
	let at = places(760, 1);
	for part in [
		Part::Hex,
		Part::Start,
		Part::Base(1),
		Part::Base(-1),
		Part::Slot(3),
	] {
		assert_eq!(at.picked(part, (100.0, 150.0), TEAL), TEAL, "{part:?}");
	}
}

#[test]
fn marks_stay_on_the_picker_for_every_color() {
	for width in [320, 375, 760] {
		let at = places(width, 1);
		let within = |(x, y, w, h): Rect, (px, py): (usize, usize)| {
			(x..x + w).contains(&px) && (y..y + h).contains(&py)
		};
		for step in 0..=20 {
			let share = step as f32 / 20.0;
			let color = Hsv {
				hue: share.min(0.9999),
				saturation: 1.0 - share,
				value: share,
			};
			let [shade, hue] = at.marks(color);
			assert!(within(at.shade, shade), "{color:?} on {width}");
			assert!(within(at.hue, hue), "{color:?} on {width}");
		}
	}
}
