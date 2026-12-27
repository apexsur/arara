//! Tests of Harpia's surfaces as they are recorded and painted: each stays
//! inside its rectangle at every scale, bars are engraved on the side that
//! meets the terminal, and labels come back in a color that reads.
use super::{
	Facing, bar, choices, hairline, keycap, middle, popover, popover_button, row, surface, switch,
	tab_plate, toggle,
};
use crate::{
	render::{
		glyphs::FontSet,
		header::{HeaderColors, Rect, Style},
		painter::{ButtonStyle, Painter},
		popover::{Field, Popover, PopoverButton, PopoverRow},
		scene::{Command, Scene, paint},
	},
	ui::{
		bevel::{Look, panel},
		contrast::{TEXT, ratio},
		harpia::{Lift, engraved, groove, ink, lit, plate},
	},
};

const SIZE: (usize, usize) = (200, 160);
const PAGE: u32 = 0x123456;
const COLORS: HeaderColors = HeaderColors {
	bar: 0x0A0D11,
	separator: 0x2B343D,
	hover: 0x1C232B,
	raised: 0x161B21,
	fg: 0xE4E9EE,
	dim: 0x8894A0,
	accent: 0x7FB0E0,
	look: Look::Harpia,
};

fn style(scale: usize) -> Style {
	Style {
		scale,
		px: 13.0 * scale as f32,
		colors: COLORS,
	}
}

fn button_style(scale: usize) -> ButtonStyle {
	ButtonStyle {
		scale,
		background: COLORS.raised,
		border: COLORS.separator,
		accent: COLORS.accent,
		look: Look::Harpia,
	}
}

/// What `draw` paints over a plain page.
fn painted(draw: impl FnOnce(&mut Scene)) -> Vec<u32> {
	let mut pixels = vec![PAGE; SIZE.0 * SIZE.1];
	let mut painter = Painter::new(&mut pixels, SIZE.0, SIZE.1);
	let font = crate::fonts::Font::from_bytes(crate::fonts::BUNDLED, 0).unwrap();
	let mut fonts = FontSet::new(font, Vec::new());
	paint(&mut painter, &mut fonts, |scene, _| draw(scene));
	pixels.into_iter().map(|pixel| pixel & 0xff_ffff).collect()
}

fn at(pixels: &[u32], x: usize, y: usize) -> u32 {
	pixels[y * SIZE.0 + x]
}

/// Whether any pixel outside `rect` was painted.
fn spills(pixels: &[u32], (x, y, w, h): Rect) -> bool {
	(0..SIZE.1).any(|py| {
		(0..SIZE.0).any(|px| {
			let inside = (x..x + w).contains(&px) && (y..y + h).contains(&py);
			!inside && at(pixels, px, py) != PAGE
		})
	})
}

fn focused(draw: impl FnOnce(&mut Scene)) -> usize {
	let mut scene = Scene::new(SIZE.0, SIZE.1);
	draw(&mut scene);
	let focus = |command: &&Command| matches!(command, Command::Focusable(..));
	scene.commands.iter().filter(focus).count()
}

#[test]
fn hairlines_are_half_a_point_and_never_less_than_a_pixel() {
	assert_eq!([1, 2, 3, 4].map(hairline), [1, 1, 2, 2]);
}

#[test]
fn a_surface_stays_in_its_rectangle_and_rounds_its_corners() {
	let rect = (20, 30, 120, 60);
	for scale in 1..=3 {
		for relief in [
			plate(PAGE, Lift::Rest),
			groove(PAGE),
			lit(PAGE, 0xffffff, false),
		] {
			let pixels = painted(|p| surface(p, rect, 8 * scale, relief, scale));
			assert!(!spills(&pixels, rect), "at {scale}x");
			assert_eq!(at(&pixels, 20, 30), PAGE, "the corner is cut");
			assert_ne!(at(&pixels, 80, 60), PAGE, "the middle is filled");
		}
	}
}

#[test]
fn a_surface_shades_from_its_top_color_to_its_bottom_one() {
	let relief = plate(PAGE, Lift::High);
	let pixels = painted(|p| surface(p, (20, 20, 100, 100), 8, relief, 1));
	let far =
		|a: u32, b: u32| (0..3).map(move |i| (a >> (8 * i) & 0xff).abs_diff(b >> (8 * i) & 0xff));
	assert!(far(at(&pixels, 70, 24), relief.top).max() <= Some(3));
	assert!(far(at(&pixels, 70, 115), relief.bottom).max() <= Some(3));
}

#[test]
fn a_surface_smaller_than_its_lines_is_drawn_without_a_panic() {
	for (w, h) in [(0, 0), (1, 1), (2, 8), (8, 2), (3, 3)] {
		let rect = (50, 50, w, h);
		let pixels = painted(|p| surface(p, rect, 8, plate(PAGE, Lift::Rest), 2));
		assert!(!spills(&pixels, rect), "{w}x{h}");
	}
}

#[test]
fn a_bar_is_engraved_only_where_it_meets_the_terminal() {
	let (cut, light) = engraved(COLORS.bar);
	for scale in [1, 2, 3] {
		let line = hairline(scale);
		let drawn = |facing| painted(|p| bar(p, (0, 40, 200, 40), COLORS.bar, scale, facing));
		let below = drawn(Facing::Below);
		assert_eq!(at(&below, 9, 40), COLORS.bar);
		assert_eq!(at(&below, 9, 79), light);
		assert_eq!(at(&below, 9, 79 - line), cut);
		assert_eq!(at(&below, 9, 80), PAGE);
		let above = drawn(Facing::Above);
		assert_eq!(at(&above, 9, 40), cut);
		assert_eq!(at(&above, 9, 40 + line), light);
		assert_eq!(at(&above, 9, 79), COLORS.bar);
		assert_eq!(at(&above, 9, 39), PAGE);
		let right = drawn(Facing::Right);
		assert_eq!(at(&right, 199, 60), light);
		assert_eq!(at(&right, 199 - line, 60), cut);
		assert_eq!(at(&right, 0, 60), COLORS.bar);
	}
}

#[test]
fn an_empty_bar_draws_nothing() {
	for facing in [Facing::Below, Facing::Above, Facing::Right] {
		let pixels = painted(|p| bar(p, (0, 0, 0, 0), COLORS.bar, 2, facing));
		assert!(pixels.iter().all(|&pixel| pixel == PAGE), "{facing:?}");
	}
}

#[test]
fn the_open_tab_is_steel_and_a_colored_one_keeps_its_color() {
	assert_eq!(
		tab_plate(COLORS, COLORS.raised),
		plate(COLORS.bar, Lift::Rest)
	);
	let red = tab_plate(COLORS, 0xA03028);
	assert!(red.top >> 16 > 0x90 && red.bottom >> 16 > 0x70, "{red:?}");
	assert_ne!(red, plate(COLORS.bar, Lift::Rest));
}

#[test]
fn the_middle_of_a_face_lies_between_its_ends() {
	let relief = plate(PAGE, Lift::High);
	for shift in [16, 8, 0] {
		let [top, middle, bottom] =
			[relief.top, middle(relief), relief.bottom].map(|color| color >> shift & 0xff);
		assert!(bottom <= middle && middle <= top, "{relief:?}");
	}
}

fn sheet(scale: usize) -> Popover<'static> {
	Popover {
		rect: (20, 20, 160, 120),
		style: style(scale),
		field: Field {
			search: true,
			rect: (28, 28, 144, 24),
			text: "",
			placeholder: "Find",
			trailing: None,
		},
		rows: Vec::new(),
		note: None,
		buttons: Vec::new(),
	}
}

#[test]
fn a_popover_and_its_shadow_stay_in_the_room_it_takes() {
	for scale in [1, 2] {
		let pixels = painted(|p| {
			popover(p, &sheet(scale));
		});
		assert!(!spills(&pixels, (20, 20, 160, 120)), "at {scale}x");
		let (x, y, w, _) = panel((20, 20, 160, 120), scale);
		assert_ne!(at(&pixels, x + w / 2, y + 60), PAGE, "the sheet");
		assert_ne!(at(&pixels, 100, 138), PAGE, "its shadow, below it");
	}
}

#[test]
fn what_is_written_on_a_popover_reads_there() {
	let mut scene = Scene::new(SIZE.0, SIZE.1);
	let style = popover(&mut scene, &sheet(1));
	let well = groove(style.colors.bar);
	for color in [style.colors.fg, style.colors.dim] {
		for ground in [style.colors.bar, well.top, well.bottom] {
			assert!(
				ratio(color, ground) >= TEXT - 0.4,
				"{color:06x} on {ground:06x}"
			);
		}
	}
	assert_eq!(style.colors.fg, COLORS.fg);
}

#[test]
fn only_the_selected_row_is_lit_and_its_text_is_cut_out_of_it() {
	let line = |selected| PopoverRow {
		rect: (30, 60, 140, 28),
		text: "New tab",
		hint: None,
		selected,
	};
	let mut color = 0;
	let plain = painted(|p| color = row(p, style(1), &line(false)));
	assert!(plain.iter().all(|&pixel| pixel == PAGE));
	assert_eq!(color, COLORS.fg);
	let chosen = painted(|p| color = row(p, style(1), &line(true)));
	assert!(!spills(&chosen, (30, 60, 140, 28)));
	assert_eq!(color, ink(COLORS.bar, COLORS.fg));
	assert!(ratio(color, at(&chosen, 100, 74)) >= TEXT);
}

#[test]
fn a_keycap_shows_on_the_sheet_and_on_lit_steel() {
	let rect = (30, 60, 40, 20);
	for selected in [false, true] {
		let ground = if selected {
			middle(lit(COLORS.bar, COLORS.fg, false))
		} else {
			COLORS.bar
		};
		let pixels = painted(|p| {
			p.rect(0, 0, SIZE.0, SIZE.1, ground);
			keycap(p, rect, style(1), selected);
		});
		let rim: Vec<u32> = (30..70).map(|x| at(&pixels, x, 60)).collect();
		assert!(rim.iter().any(|&pixel| pixel != ground), "{selected}");
		assert_eq!(at(&pixels, 29, 70), ground, "nothing beside it");
	}
}

#[test]
fn a_popovers_button_is_lit_when_on_and_plain_when_left_alone() {
	let button = |active, hovered| PopoverButton {
		rect: (30, 60, 28, 28),
		glyph: "Aa",
		active,
		hovered,
	};
	let mut color = 0;
	let rest = painted(|p| color = popover_button(p, style(1), &button(false, false)));
	assert!(rest.iter().all(|&pixel| pixel == PAGE));
	assert_eq!(color, COLORS.dim);
	let hovered = painted(|p| color = popover_button(p, style(1), &button(false, true)));
	assert_ne!(at(&hovered, 44, 74), PAGE);
	assert_eq!(color, COLORS.fg);
	for under in [false, true] {
		let on = painted(|p| color = popover_button(p, style(1), &button(true, under)));
		assert!(ratio(color, at(&on, 44, 74)) >= TEXT, "hovered={under}");
		assert!(!spills(&on, (30, 60, 28, 28)));
	}
}

#[test]
fn a_toggle_shows_its_state_and_can_always_be_focused() {
	let rect = (30, 60, 80, 28);
	let look = |state| {
		let mut color = 0;
		let pixels = painted(|p| color = toggle(p, button_style(1), rect, state, COLORS.fg));
		assert!(!spills(&pixels, rect), "{state:?}");
		(at(&pixels, 70, 74), color)
	};
	let (on, label) = look((true, false, false));
	assert!(ratio(label, on) >= TEXT);
	assert_eq!(look((true, false, true)), (on, label), "a chosen row too");
	let (off, plain) = look((false, false, false));
	assert_eq!(plain, COLORS.fg);
	assert_ne!(off, look((false, true, false)).0, "the pointer shows");
	assert_eq!(look((false, false, true)).0, PAGE, "a row at rest is bare");
	assert_ne!(
		look((false, true, true)).0,
		PAGE,
		"and a plate when pointed at"
	);
	for state in [
		(false, false, true),
		(true, false, false),
		(false, true, false),
	] {
		let count = focused(|p| {
			toggle(p, button_style(1), rect, state, COLORS.fg);
		});
		assert_eq!(count, 1, "{state:?}");
	}
}

#[test]
fn a_switch_paints_its_knob_over_its_track() {
	let (track, off, on) = ((30, 60, 40, 24), (32, 62, 20, 20), (48, 62, 20, 20));
	for scale in [1, 2] {
		let colors = (COLORS.raised, COLORS.fg);
		let out = painted(|p| switch(p, (track, off), colors, false, scale));
		let lit = painted(|p| switch(p, (track, on), colors, true, scale));
		assert!(!spills(&out, track) && !spills(&lit, track));
		assert_ne!(at(&out, 60, 72), at(&lit, 40, 72), "the tracks differ");
		assert_ne!(at(&out, 42, 72), at(&out, 60, 72), "the knob off");
		assert_ne!(at(&lit, 58, 72), at(&lit, 40, 72), "the knob on");
	}
}

#[test]
fn a_choice_is_a_plate_in_a_groove_and_none_leaves_the_groove_empty() {
	let (track, chosen) = ((30, 60, 120, 28), (32, 62, 58, 24));
	let empty = painted(|p| choices(p, (track, None), COLORS.raised, 1));
	let one = painted(|p| choices(p, (track, Some(chosen)), COLORS.raised, 1));
	assert!(!spills(&empty, track) && !spills(&one, track));
	assert_eq!(at(&empty, 60, 74), at(&empty, 120, 74));
	assert_ne!(at(&one, 60, 74), at(&empty, 60, 74), "the plate");
	assert_eq!(at(&one, 120, 74), at(&empty, 120, 74), "the rest");
}
