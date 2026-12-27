//! Tests of the Theme page's places: that its parts keep apart and answer
//! where they are drawn, on a desktop's page and a phone's, and that the
//! picker's marks and the pointer agree.
use super::{NARROW, Part, Places, Rect, pixels, places};
use crate::{
	theme_custom::{NAMED, SLOTS},
	ui::hsv::Hsv,
};

const PAGES: [usize; 5] = [320, 375, 430, 680, 1100];

fn parts(at: &Places) -> Vec<(Part, Rect)> {
	let fixed = [
		(Part::Shade, at.shade),
		(Part::Hue, at.hue),
		(Part::Hex, at.hex),
		(Part::Base(-1), at.back),
		(Part::Start, at.start),
		(Part::Base(1), at.on),
	];
	let slots = at.slots.iter().enumerate();
	fixed
		.into_iter()
		.chain(slots.map(|(index, &rect)| (Part::Slot(index), rect)))
		.collect()
}

fn apart(a: Rect, b: Rect) -> bool {
	a.0 + a.2 <= b.0 || b.0 + b.2 <= a.0 || a.1 + a.3 <= b.1 || b.1 + b.3 <= a.1
}

#[test]
fn every_part_answers_over_all_of_it_and_nothing_else_does() {
	for page in PAGES {
		for s in [1, 2, 3] {
			let at = places(page * s, s);
			for (part, (x, y, w, h)) in parts(&at) {
				assert!(w >= 24 * s && h >= 18 * s, "{part:?} on {page}: {w}x{h}");
				for point in [(x, y), (x + w - 1, y + h - 1), (x + w / 2, y + h / 2)] {
					assert_eq!(at.part(point, s), Some(part), "{page} at {s}x");
				}
				assert_ne!(at.part((x, y + h), s), Some(part));
			}
			assert_eq!(at.part((0, 0), s), None);
		}
	}
}

#[test]
fn the_parts_and_the_sample_keep_apart_inside_the_page() {
	for page in PAGES {
		let at = places(page, 1);
		let mut all: Vec<Rect> = parts(&at).into_iter().map(|(_, rect)| rect).collect();
		all.push(at.sample);
		for (index, &a) in all.iter().enumerate() {
			assert!(a.0 >= 24 && a.0 + a.2 <= page - 24, "{a:?} in {page}");
			for &b in &all[index + 1..] {
				assert!(apart(a, b), "{a:?} on {b:?} in {page}");
			}
		}
	}
}

/// The smallest window's footer starts 52 above its bottom.
#[test]
fn the_cards_hold_the_parts_and_clear_the_footer() {
	for page in PAGES {
		let at = places(page, 1);
		let [first, second] = at.cards;
		assert!(first.1 < second.0 && second.1 <= 600 - 52, "{page}");
		for rect in [at.shade, at.hue, at.hex, at.sample] {
			assert!(
				rect.1 > first.0 && rect.1 + rect.3 < first.1,
				"{rect:?} on {page}"
			);
		}
		for rect in at.slots {
			assert!(
				rect.1 > second.0 && rect.1 + rect.3 < second.1,
				"{rect:?} on {page}"
			);
		}
	}
}

#[test]
fn a_named_colors_name_is_part_of_it_where_it_is_shown() {
	let wide = places(NARROW + 120, 1);
	let (x, y, w, _) = wide.slots[0];
	assert!(wide.named);
	assert_eq!(wide.part((x + w + 40, y + 5), 1), Some(Part::Slot(0)));
	let narrow = places(NARROW - 1, 1);
	assert!(!narrow.named);
	let (x, y, w, _) = narrow.slots[0];
	assert_eq!(narrow.part((x + w + 2, y + 5), 1), None);
	assert_eq!(wide.slots.len(), SLOTS.len());
	assert!(
		wide.slots[NAMED].1 < wide.slots[NAMED + 8].1,
		"bright below"
	);
}

#[test]
fn the_square_and_the_strip_pick_what_is_under_the_pointer() {
	let at = places(680, 2);
	let start = Hsv {
		hue: 0.25,
		saturation: 0.5,
		value: 0.5,
	};
	let (x, y, w, h) = at.shade;
	let corner = |right: usize, down: usize| {
		let point = (x + right * (w - 1), y + down * (h - 1));
		at.picked(Part::Shade, (point.0 as f64, point.1 as f64), start)
	};
	assert_eq!(corner(0, 0).rgb(), 0xffffff, "white");
	assert_eq!((corner(1, 0).saturation, corner(1, 0).value), (1.0, 1.0));
	assert_eq!(corner(1, 1).rgb(), 0, "black along the bottom");
	assert_eq!(corner(1, 0).hue, 0.25, "the strip's to change");
	let (hx, _, hw, _) = at.hue;
	let half = at.picked(Part::Hue, (hx as f64 + (hw - 1) as f64 / 2.0, 0.0), start);
	assert!((half.hue - 0.5).abs() < 1e-3);
	assert_eq!((half.saturation, half.value), (0.5, 0.5));
	assert_eq!(at.picked(Part::Hex, (0.0, 0.0), start), start);
}

#[test]
fn a_pointer_that_leaves_while_held_stays_at_the_edge() {
	let at = places(680, 1);
	let far = [(-1e6, -1e6), (1e6, -1e6), (-1e6, 1e6), (1e6, 1e6)];
	for point in far {
		let shade = at.picked(Part::Shade, point, Hsv::default());
		let share = |past: f64| if past > 0.0 { 1.0 } else { 0.0 };
		assert_eq!(shade.saturation, share(point.0));
		assert_eq!(shade.value, 1.0 - share(point.1));
		let hue = at.picked(Part::Hue, point, Hsv::default()).hue;
		assert!((0.0..1.0).contains(&hue), "{hue} is a hue");
	}
}

/// Pressing where the mark is changes nothing one could see.
#[test]
fn the_marks_are_where_a_press_picks_the_same_color() {
	for page in PAGES {
		let at = places(page * 2, 2);
		for rgb in [0xffffff, 0x000000, 0x4f8fdc, 0xc07030, 0x00ff80] {
			let color = Hsv::of(rgb, Hsv::default());
			let [shade, hue] = at.marks(color);
			let point = |(x, y): (usize, usize)| (x as f64, y as f64);
			let again = at.picked(Part::Shade, point(shade), color);
			let again = at.picked(Part::Hue, point(hue), again).rgb();
			for shift in [16, 8, 0] {
				let level = |rgb: u32| rgb >> shift & 0xff;
				let off = level(again).abs_diff(level(rgb));
				assert!(off <= 4, "{rgb:06x} became {again:06x} on {page}");
			}
		}
	}
}

#[test]
fn a_pickers_pixels_run_across_and_down_with_round_corners() {
	let (w, h) = (40, 30);
	let made = pixels((w, h), 6, |x, y| {
		((x * 255.0) as u32) << 8 | (y * 255.0) as u32
	});
	assert_eq!(made.len(), w * h);
	let at = |x: usize, y: usize| made[y * w + x];
	for (x, y) in [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)] {
		assert_eq!(at(x, y) >> 24, 0, "corner {x},{y} is cut");
	}
	for (x, y) in [(6, 0), (0, 6), (w / 2, h / 2), (w - 7, h - 1)] {
		assert_eq!(at(x, y) >> 24, 255, "{x},{y} is whole");
	}
	assert_eq!(at(w - 1, h / 2) >> 8 & 0xff, 255);
	assert_eq!(at(w / 2, h - 1) & 0xff, 255);
	assert_eq!(at(0, h / 2) >> 8 & 0xff, 0);
	let square = pixels((3, 3), 0, |_, _| 0x123456);
	assert_eq!(square, [0xff123456; 9]);
}
