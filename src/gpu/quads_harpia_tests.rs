//! Tests that Harpia draws as quads exactly as software paints it: its
//! bars, plates, grooves, lit steel and shadows, alone and as the whole
//! chrome, on dark, gray and light themes and at every scale.
use super::quads_chrome_tests::assert_draws_like_software;
use crate::{
	fonts::{BUNDLED, Font},
	render::{
		bevel_scene_tests::chrome_scenes,
		glyphs::FontSet,
		harpia::{Facing, bar, choices, surface, switch, toggle},
		key_bar::draw_keys,
		painter::ButtonStyle,
		scene::{Rect, Scene},
	},
	theme::{Theme, ThemeKind},
	ui::{
		bevel::{Look, Relief},
		harpia::{CHIP, Lift, PANEL, PLATE, engraved, groove, lit, over, plate},
	},
};

/// One theme of each sort Harpia works its steel out of differently.
const KINDS: [ThemeKind; 4] = [
	ThemeKind::Arara,
	ThemeKind::AraraLight,
	ThemeKind::Nord,
	ThemeKind::AmoledBlack,
];

fn fonts() -> FontSet {
	FontSet::new(Font::from_bytes(BUNDLED, 0).unwrap(), Vec::new())
}

fn style(theme: &Theme, scale: usize) -> ButtonStyle {
	ButtonStyle {
		scale,
		background: theme.bg,
		border: theme.border,
		accent: theme.palette[4],
		look: Look::Harpia,
	}
}

/// Draws with `draw` over the plain ground of each theme, dark at 1x and
/// 2x and the rest at 2x, on a target of `size` logical pixels, and
/// compares the two. Each comparison stands up a whole renderer, so a test
/// puts all its cases side by side in one scene.
fn compare(what: &str, (width, height): (usize, usize), draw: impl Fn(&mut Scene, &Theme, usize)) {
	let more = KINDS[1..].iter().map(|&kind| (kind, 2));
	for (kind, scale) in [(KINDS[0], 1), (KINDS[0], 2)].into_iter().chain(more) {
		let theme = Theme::from_kind(kind);
		let mut scene = Scene::new(width * scale, height * scale);
		scene.fill(theme.bg);
		draw(&mut scene, &theme, scale);
		assert_draws_like_software(&scene, &format!("{what}, {} x{scale}", kind.name()));
	}
}

/// Every surface Harpia is made of, over `theme`'s ground.
fn steels(theme: &Theme) -> Vec<(&'static str, Relief)> {
	let (bg, fg) = (theme.bg, theme.fg);
	vec![
		("low plate", plate(bg, Lift::Low)),
		("plate", plate(bg, Lift::Rest)),
		("high plate", plate(bg, Lift::High)),
		("groove", groove(bg)),
		("lit", lit(bg, fg, false)),
		("lit under the pointer", lit(bg, fg, true)),
		("green tab", over(0x20_a060, bg)),
		("yellow tab", over(0xff_e000, bg)),
	]
}

#[test]
fn the_whole_chrome_draws_alike() {
	for (kind, scale) in [(KINDS[0], 1), (KINDS[0], 2), (KINDS[1], 2), (KINDS[2], 1)] {
		let theme = Theme::from_kind(kind);
		for (what, scene, _) in chrome_scenes(&theme, scale, Look::Harpia) {
			let place = format!("{} {what} x{scale}", kind.name());
			assert_draws_like_software(&scene, &place);
		}
	}
}

#[test]
fn every_steel_draws_alike_at_every_radius() {
	compare("steels", (8 * 46, 4 * 40), |scene, theme, s| {
		for (column, (_, steel)) in steels(theme).into_iter().enumerate() {
			for (row, radius) in [0, CHIP, PLATE, PANEL].into_iter().enumerate() {
				let at = ((column * 46 + 4) * s, (row * 40 + 4) * s);
				let rect = (at.0, at.1, 38 * s, 32 * s);
				surface(scene, rect, radius * s, steel, s);
			}
		}
	});
}

#[test]
fn a_surface_too_small_for_its_corners_draws_alike() {
	let sizes = [(1, 1), (2, 9), (9, 2), (5, 5), (12, 7), (30, 3)];
	compare("small", (8 * 20, 6 * 14), |scene, theme, s| {
		for (column, (_, steel)) in steels(theme).into_iter().enumerate() {
			for (row, (w, h)) in sizes.into_iter().enumerate() {
				let at = (column * 20 * s + 2, row * 14 * s + 2);
				surface(scene, (at.0, at.1, w, h), PANEL * s, steel, s);
			}
		}
	});
}

#[test]
fn a_surface_running_off_the_window_is_cut_alike() {
	compare("cut", (80, 50), |scene, theme, s| {
		let steels = steels(theme);
		let places = [(60, 4), (4, 40), (70, 28), (79, 49)];
		for (place, (_, steel)) in places.into_iter().zip(steels) {
			let rect = (place.0 * s, place.1 * s, 40 * s, 30 * s);
			surface(scene, rect, PLATE * s, steel, s);
		}
	});
}

#[test]
fn bars_are_engraved_alike_on_every_side() {
	compare("bars", (120, 130), |scene, theme, s| {
		let facings = [Facing::Below, Facing::Above, Facing::Right];
		for (row, facing) in facings.into_iter().enumerate() {
			let rect = (4 * s, row * 42 * s, 110 * s, 40 * s);
			bar(scene, rect, theme.border, s, facing);
		}
	});
}

#[test]
fn an_engraved_rule_is_two_colors_apart_from_its_ground() {
	for kind in KINDS {
		let ground = Theme::from_kind(kind).border;
		let (cut, light) = engraved(ground);
		assert_ne!(cut, light, "{}", kind.name());
		assert_ne!(cut, ground, "{}", kind.name());
	}
}

#[test]
fn switches_draw_alike_on_and_off() {
	compare("switches", (100, 40), |scene, theme, s| {
		for (track, knob, on) in [(10, 12, false), (54, 72, true)] {
			let track = (track * s, 8 * s, 36 * s, 20 * s);
			let knob = (knob * s, 10 * s, 16 * s, 16 * s);
			switch(scene, (track, knob), (theme.bg, theme.fg), on, s);
		}
	});
}

#[test]
fn a_toggle_draws_alike_in_each_of_its_states() {
	compare("toggles", (4 * 60, 2 * 44), |scene, theme, s| {
		for state in 0..8 {
			let (column, row) = (state % 4, state / 4);
			let rect = ((column * 60 + 5) * s, (row * 44 + 6) * s, 50 * s, 32 * s);
			let state = (state & 1 != 0, state & 2 != 0, state & 4 != 0);
			toggle(scene, style(theme, s), rect, state, theme.fg);
		}
	});
}

#[test]
fn choices_draw_alike_whichever_is_chosen() {
	compare("choices", (180, 4 * 40), |scene, theme, s| {
		for (row, chosen) in [None, Some(0), Some(1), Some(2)].into_iter().enumerate() {
			let track = (8 * s, (row * 40 + 6) * s, 160 * s, 28 * s);
			let third = |index: usize| -> Rect {
				let (x, y) = (track.0 + 2 * s + index * 52 * s, track.1 + 2 * s);
				(x, y, 52 * s, 24 * s)
			};
			choices(scene, (track, chosen.map(third)), theme.bg, s);
		}
	});
}

#[test]
fn a_phones_keys_draw_alike_with_ctrl_held_and_not() {
	compare("keys", (390, 2 * 48), |scene, theme, s| {
		for (row, held) in [false, true].into_iter().enumerate() {
			let strip = (0, row * 48 * s, 390 * s, 44 * s);
			let label = (14.0 * s as f32, theme.fg);
			draw_keys(scene, &mut fonts(), strip, style(theme, s), label, held);
		}
	});
}

#[test]
fn buttons_draw_alike_under_the_pointer_and_not() {
	compare("buttons", (200, 48), |scene, theme, s| {
		scene.button((8 * s, 8 * s, 84 * s, 32 * s), style(theme, s), false);
		scene.button((104 * s, 8 * s, 84 * s, 32 * s), style(theme, s), true);
	});
}

#[test]
fn steel_over_steel_draws_alike() {
	// A card, a groove in it and a plate in the groove: each blends its
	// corners with the one below, so the order they are drawn in counts.
	compare("stack", (200, 90), |scene, theme, s| {
		let card = plate(theme.bg, Lift::Low);
		surface(scene, (6 * s, 6 * s, 180 * s, 76 * s), PANEL * s, card, s);
		let well = groove(card.bottom);
		surface(scene, (20 * s, 24 * s, 120 * s, 32 * s), PLATE * s, well, s);
		let face = plate(card.bottom, Lift::High);
		surface(scene, (22 * s, 26 * s, 56 * s, 28 * s), PLATE * s, face, s);
		let steel = lit(card.bottom, theme.fg, false);
		surface(scene, (90 * s, 28 * s, 40 * s, 24 * s), CHIP * s, steel, s);
	});
}
