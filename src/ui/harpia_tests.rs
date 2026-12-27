//! Tests of the steel Harpia works out, over every built-in theme: what is
//! written on it reads, what can be pressed shows, and the light comes from
//! above everywhere.
use super::{
	Lift, blend, engraved, groove, ink, lit, over, plate, quiet, shadow, sky, switch, text,
};
use crate::{
	theme::{Theme, ThemeKind},
	ui::{
		bevel::{Relief, dark},
		contrast::{TEXT, UI, luminance, ratio},
	},
};

const LIFTS: [Lift; 3] = [Lift::Low, Lift::Rest, Lift::High];

fn themes() -> Vec<Theme> {
	let mut kinds = vec![ThemeKind::Arara];
	while kinds.last().unwrap().next() != ThemeKind::Arara {
		kinds.push(kinds.last().unwrap().next());
	}
	kinds.into_iter().map(Theme::from_kind).collect()
}

/// Runs `check` with each theme and the grounds things are drawn on in it:
/// its page and a card on that page.
fn on_every_ground(check: impl Fn(&str, &Theme, u32)) {
	let themes = themes();
	assert!(themes.len() > 30, "every built-in theme");
	for theme in &themes {
		let card = plate(theme.bg, Lift::Low);
		for ground in [theme.bg, card.top, card.bottom] {
			check(theme.kind.name(), theme, ground);
		}
	}
}

fn faces(relief: Relief) -> [u32; 2] {
	[relief.top, relief.bottom]
}

/// The least contrast of `color` with `relief`'s face.
fn least(color: u32, relief: Relief) -> f64 {
	let [top, bottom] = faces(relief).map(|face| ratio(color, face));
	top.min(bottom)
}

#[test]
fn ink_reads_on_lit_steel_in_every_theme() {
	on_every_ground(|name, theme, ground| {
		let color = ink(ground, theme.fg);
		let contrast = least(color, lit(ground, theme.fg, false));
		assert!(contrast >= TEXT, "{name}: {contrast:.2}");
	});
}

#[test]
fn ink_still_reads_while_the_pointer_is_over_the_steel() {
	on_every_ground(|name, theme, ground| {
		let color = ink(ground, theme.fg);
		let contrast = least(color, lit(ground, theme.fg, true));
		assert!(contrast >= TEXT, "{name}: {contrast:.2}");
	});
}

#[test]
fn ink_is_the_ground_itself_where_that_reads() {
	let theme = Theme::from_kind(ThemeKind::Arara);
	assert_eq!(ink(theme.bg, theme.fg), theme.bg, "cut out of the steel");
}

#[test]
fn quiet_text_reads_in_a_groove_in_every_theme() {
	on_every_ground(|name, theme, ground| {
		for color in theme.palette.into_iter().chain([ground]) {
			let quiet = quiet(ground, color, theme.fg);
			let contrast = least(quiet, groove(ground));
			let best = least(theme.fg, groove(ground)).min(TEXT);
			assert!(contrast >= best - 0.05, "{name} {color:06x}: {contrast:.2}");
		}
	});
}

#[test]
fn quiet_leaves_a_color_that_reads_alone() {
	let theme = Theme::from_kind(ThemeKind::Arara);
	assert_eq!(quiet(theme.bg, theme.fg, 0xffffff), theme.fg);
}

#[test]
fn text_reads_on_every_plate_and_keeps_its_color_where_it_can() {
	on_every_ground(|name, theme, ground| {
		for lift in LIFTS {
			let face = plate(ground, lift);
			let color = text(face, theme.fg);
			let contrast = least(color, face);
			assert!(contrast >= TEXT, "{name} {lift:?}: {contrast:.2}");
			let plain = least(theme.fg, face);
			assert_eq!(plain >= TEXT, color == theme.fg, "{name} {lift:?}");
		}
	});
}

#[test]
fn the_themes_own_text_keeps_most_of_its_contrast_on_a_plate() {
	on_every_ground(|name, theme, ground| {
		let page = ratio(theme.fg, theme.bg);
		for (lift, share) in [(Lift::Low, 0.55), (Lift::Rest, 0.45), (Lift::High, 0.4)] {
			let contrast = least(theme.fg, plate(ground, lift));
			assert!(
				contrast >= (page * share).min(7.0),
				"{name} {lift:?}: {contrast:.2}"
			);
		}
	});
}

#[test]
fn a_lit_plate_stands_out_from_its_ground() {
	on_every_ground(|name, theme, ground| {
		let contrast = least(ground, lit(ground, theme.fg, false));
		assert!(contrast >= UI, "{name}: {contrast:.2}");
	});
}

#[test]
fn a_switchs_knob_or_its_outline_stands_out_from_the_track() {
	on_every_ground(|name, theme, ground| {
		for on in [false, true] {
			let (track, knob) = switch(ground, theme.fg, on);
			for under in faces(track) {
				let face = least(under, knob);
				let seen = face.max(ratio(knob.edge, under));
				assert!(seen >= UI, "{name} on={on}: {seen:.2}");
			}
		}
	});
}

#[test]
fn a_switch_is_told_on_from_off_by_its_track() {
	on_every_ground(|name, theme, ground| {
		let (on, _) = switch(ground, theme.fg, true);
		let (off, _) = switch(ground, theme.fg, false);
		let contrast = ratio(on.bottom, off.bottom);
		assert!(contrast >= UI, "{name}: {contrast:.2}");
		assert_eq!((on, off), (lit(ground, theme.fg, false), groove(ground)));
	});
}

#[test]
fn the_light_falls_on_every_plate_from_above() {
	on_every_ground(|name, theme, ground| {
		let mut raised = LIFTS.map(|lift| plate(ground, lift)).to_vec();
		raised.extend([lit(ground, theme.fg, false), lit(ground, theme.fg, true)]);
		raised.push(over(theme.palette[4], ground));
		for relief in raised {
			assert!(
				luminance(relief.top) >= luminance(relief.bottom),
				"{name}: {relief:?}"
			);
			assert!(
				luminance(relief.light) >= luminance(relief.shade),
				"{name}: {relief:?}"
			);
		}
	});
}

#[test]
fn a_groove_is_the_other_way_round() {
	on_every_ground(|name, _, ground| {
		let well = groove(ground);
		assert!(luminance(well.top) <= luminance(well.bottom), "{name}");
		assert!(luminance(well.light) <= luminance(well.shade), "{name}");
		assert!(
			luminance(well.bottom) <= luminance(ground),
			"{name}: it is cut in"
		);
	});
}

#[test]
fn each_lift_looks_different_from_the_last() {
	on_every_ground(|name, _, ground| {
		let [low, rest, high] = LIFTS.map(|lift| plate(ground, lift));
		if dark(ground) {
			let steps = [low, rest, high].map(|relief| luminance(relief.bottom));
			assert!(steps[0] < steps[1] && steps[1] < steps[2], "{name}");
		} else {
			assert_ne!(rest, high, "{name}: the pointer shows");
			assert!(luminance(high.bottom) < luminance(rest.bottom), "{name}");
		}
	});
}

#[test]
fn a_tab_colored_by_a_program_keeps_its_color() {
	let bar = Theme::from_kind(ThemeKind::Arara).bg;
	for face in [0xE5706B, 0x7FB0E0, 0x2C7A46] {
		let tab = over(face, bar);
		for shade in faces(tab) {
			for shift in [16, 8, 0] {
				let (drawn, given) = (shade >> shift & 0xff, face >> shift & 0xff);
				assert!(drawn.abs_diff(given) <= 0x20, "{face:06x}: {shade:06x}");
			}
		}
	}
}

#[test]
fn an_engraved_line_is_a_cut_with_light_under_it() {
	on_every_ground(|name, _, ground| {
		let (cut, light) = engraved(ground);
		assert!(luminance(cut) <= luminance(ground), "{name}");
		assert!(luminance(light) >= luminance(ground), "{name}");
		assert_ne!(cut, light, "{name}");
	});
}

#[test]
fn a_shadow_deepens_toward_its_popover_and_is_soft_on_light_themes() {
	on_every_ground(|name, _, ground| {
		let layers = [0, 1, 2].map(|layer| luminance(shadow(ground, layer)));
		assert!(layers[0] >= layers[1] && layers[1] >= layers[2], "{name}");
		assert_eq!(shadow(ground, 9), shadow(ground, 2), "never past the last");
		if !dark(ground) {
			let darkest = ratio(shadow(ground, 2), ground);
			assert!(darkest < 1.5, "{name}: {darkest:.2}");
		}
	});
}

#[test]
fn one_color_reads_all_down_a_plate_of_any_tint() {
	for ground in [0x0E_1217, 0xF3_F5F7, 0xFF_FFFF, 0x2E_3440] {
		for tint in [
			0x00_0000, 0x40_4040, 0x80_8080, 0xb0_b0b0, 0x20_a060, 0xff_e000,
		] {
			for share in [80, 110, 150] {
				let face = over(blend(ground, tint, share), ground);
				for fg in [0x10_1418, 0xE6_EAEE] {
					let least = |color| ratio(color, face.top).min(ratio(color, face.bottom));
					let got = least(text(face, fg));
					// A middle gray gives black and white little over 4.5 each,
					// so with its light and shade the better of them must do.
					let best = least(0x00_0000).max(least(0xff_ffff));
					let place = format!("{tint:06x} at {share} on {ground:06x}");
					assert!(got >= TEXT.min(best), "{place}: {got:.2} of {best:.2}");
					assert!(got >= 4.0, "{place}: {got:.2}");
				}
			}
		}
	}
}

#[test]
fn a_dark_plate_on_paper_is_not_glossed_like_a_white_one() {
	let apart = |face: u32| {
		let plate = over(face, 0xF3_F5F7);
		luminance(plate.top) - luminance(plate.bottom)
	};
	assert!(apart(0x90_9090) < 0.08);
	assert_eq!(over(0xFF_FFFF, 0xF3_F5F7).light, 0xFF_FFFF);
	assert!(over(0x90_9090, 0xF3_F5F7).light < 0xFF_FFFF);
}

#[test]
fn the_light_from_the_top_edge_is_a_hint_of_steel_or_of_white() {
	for theme in themes() {
		let top = sky(theme.bg, theme.palette[4]);
		let place = theme.kind.name();
		assert!(luminance(top) >= luminance(theme.bg), "{place}");
		assert!(
			ratio(theme.fg, top) >= ratio(theme.fg, theme.bg) * 0.75,
			"{place}"
		);
	}
	assert_eq!(sky(0xFF_FFFF, 0x00_0000), 0xFF_FFFF);
}
