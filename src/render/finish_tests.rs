//! Tests of Harpia's finishes: what each does to a surface, and that text
//! reads and controls can be told apart in all of them.
use super::*;
use crate::{
	render::{
		chrome_scene_tests::{fonts, themes},
		painter::Painter,
		scene::Command,
	},
	theme::{Theme, ThemeKind},
	ui::{
		bevel::Look,
		contrast::{UI, ratio},
		harpia::engraved,
	},
};

const FLAT: [Finish; 3] = [Finish::Line, Finish::Soft, Finish::Contrast];

fn arara() -> Theme {
	Theme::from_kind(ThemeKind::Arara)
}

/// Every kind of surface over `ground` with text `fg`.
fn surfaces(ground: u32, fg: u32) -> Vec<Relief> {
	let plates = [Lift::Low, Lift::Rest, Lift::High].map(|lift| plate(ground, lift));
	let mut all = plates.to_vec();
	all.extend([
		groove(ground),
		lit(ground, fg, false),
		lit(ground, fg, true),
	]);
	all
}

#[test]
fn steel_changes_nothing() {
	for theme in themes() {
		for relief in surfaces(theme.bg, theme.fg) {
			assert_eq!(Finish::Steel.of(relief), relief);
		}
	}
	for radius in [6, 8, 14] {
		assert_eq!(Finish::Steel.radius(radius, 28), radius);
	}
	assert_eq!(Finish::Steel.rule(0x101010), engraved(0x101010));
}

#[test]
fn the_other_finishes_are_one_flat_face_between_steels_ends() {
	for theme in themes() {
		for relief in surfaces(theme.bg, theme.fg) {
			for finish in FLAT {
				let flat = finish.of(relief);
				assert_eq!([flat.light, flat.shade, flat.bottom], [flat.top; 3]);
				for shift in [0, 8, 16] {
					let part = |color: u32| color >> shift & 0xff;
					let (a, b) = (part(relief.top), part(relief.bottom));
					let range = a.min(b)..=a.max(b);
					assert!(range.contains(&part(flat.top)), "{finish:?} {relief:?}");
				}
			}
		}
	}
}

#[test]
fn outlines_are_none_in_soft_thin_in_line_and_plain_in_contrast() {
	for theme in themes() {
		for relief in surfaces(theme.bg, theme.fg) {
			let edge = |finish: Finish| {
				let flat = finish.of(relief);
				ratio(flat.edge, flat.top)
			};
			let name = theme.kind.name();
			assert!((edge(Finish::Soft) - 1.0).abs() < 1e-9, "{name}");
			assert!(edge(Finish::Line) >= 1.5, "{name}: {}", edge(Finish::Line));
			let contrast = edge(Finish::Contrast);
			assert!(contrast >= UI, "{name}: {contrast}");
			assert!(contrast > edge(Finish::Line), "{name}");
		}
	}
}

#[test]
fn text_made_for_steel_reads_on_every_finish() {
	for theme in themes() {
		let (ground, fg) = (theme.bg, theme.fg);
		for finish in Finish::ALL {
			let place = format!("{} {finish:?}", theme.kind.name());
			for lift in [Lift::Low, Lift::Rest, Lift::High] {
				let steel = plate(ground, lift);
				let seen = ratio(text(steel, fg), finish.of(steel).top);
				assert!(seen >= TEXT - 0.05, "{place} {lift:?}: {seen:.2}");
			}
			for hovered in [false, true] {
				let seen = ratio(ink(ground, fg), finish.of(lit(ground, fg, hovered)).top);
				assert!(seen >= TEXT - 0.05, "{place} lit: {seen:.2}");
			}
		}
	}
}

#[test]
fn soft_is_rounder_and_line_tighter_but_never_past_half_the_height() {
	for radius in [CHIP, PLATE, PANEL] {
		for height in [12, 20, 28, 40, 200] {
			let radius_in = |finish: Finish| finish.radius(radius, height);
			assert!(radius_in(Finish::Line) < radius);
			assert!(radius_in(Finish::Soft) <= height / 2);
			assert_eq!(radius_in(Finish::Contrast), radius);
			if height >= 4 * radius {
				assert!(radius_in(Finish::Soft) > radius);
			}
		}
	}
}

#[test]
fn names_read_back_whatever_their_case() {
	for finish in Finish::ALL {
		assert_eq!(Finish::named(finish.name()), Some(finish));
		let loud = format!("  {} ", finish.name().to_uppercase());
		assert_eq!(Finish::named(&loud), Some(finish));
	}
	for wrong in ["", "bevel", "steely", "soft line"] {
		assert_eq!(Finish::named(wrong), None, "{wrong}");
	}
	assert_eq!(Finish::default(), Finish::Steel);
}

fn painted(scene: &Scene, ground: u32) -> Vec<u32> {
	let mut pixels = vec![ground; scene.width * scene.height];
	let mut painter = Painter::new(&mut pixels, scene.width, scene.height);
	scene.replay(&mut painter, &mut fonts());
	pixels.into_iter().map(|pixel| pixel & 0xff_ffff).collect()
}

#[test]
fn a_switch_says_on_from_off_in_every_finish_and_theme() {
	let (track, knob) = ((10, 10, 32, 18), |on| {
		(if on { 26 } else { 12 }, 12, 14, 14)
	});
	for theme in themes() {
		for finish in Finish::ALL {
			let draw = |on: bool| {
				let mut scene = Scene::new(52, 38).finished(finish);
				let colors = (theme.bg, theme.fg);
				switch(&mut scene, (track, knob(on)), colors, on, 1);
				painted(&scene, theme.bg)
			};
			let (on, off) = (draw(true), draw(false));
			let differ = on.iter().zip(&off).filter(|(a, b)| a != b).count();
			let place = format!("{} {finish:?}", theme.kind.name());
			assert!(differ > 200, "{place}: {differ} pixels");
			// The knob can be told from its track: along its middle row some
			// step is one an eye finds.
			for (pixels, on) in [(&on, true), (&off, false)] {
				let row = &pixels[19 * 52 + 11..19 * 52 + 41];
				let step = row.iter().flat_map(|a| row.iter().map(|b| ratio(*a, *b)));
				let most = step.fold(1.0, f64::max);
				assert!(most >= UI - 0.05, "{place} {on}: {most:.2}");
			}
		}
	}
}

#[test]
fn buttons_follow_the_finish_and_stay_where_they_can_be_focused() {
	let theme = arara();
	let style = |look| ButtonStyle {
		scale: 1,
		background: theme.bg,
		border: theme.border,
		accent: theme.palette[4],
		look,
	};
	let rect = (10, 10, 80, 32);
	let draw = |finish, look, hovered| {
		let mut scene = Scene::new(100, 52).finished(finish);
		scene.button(rect, style(look), hovered);
		assert_eq!(scene.focus_rects(), [rect], "{finish:?} {look:?}");
		scene
	};
	let steel = painted(&draw(Finish::Steel, Look::Harpia, false), theme.bg);
	for finish in FLAT {
		let rest = painted(&draw(finish, Look::Harpia, false), theme.bg);
		assert_ne!(rest, steel, "{finish:?}");
		let under = painted(&draw(finish, Look::Harpia, true), theme.bg);
		assert_ne!(rest, under, "{finish:?} hovered");
		// Looks other than Harpia have no finish.
		for look in [Look::Flat, Look::Minimal] {
			let plain = draw(Finish::Steel, look, false);
			assert_eq!(draw(finish, look, false).commands, plain.commands);
		}
	}
}

#[test]
fn bars_end_in_a_line_but_not_in_soft() {
	let ground = arara().bg;
	for (finish, ruled) in [
		(Finish::Steel, true),
		(Finish::Line, true),
		(Finish::Soft, false),
		(Finish::Contrast, true),
	] {
		for facing in [Facing::Below, Facing::Above, Facing::Right] {
			let mut scene = Scene::new(40, 30).finished(finish);
			bar(&mut scene, (0, 0, 40, 30), ground, 1, facing);
			let line = painted(&scene, 0).into_iter().any(|pixel| pixel != ground);
			assert_eq!(line, ruled, "{finish:?} {facing:?}");
		}
	}
}

#[test]
fn a_scene_keeps_its_finish_when_moved_or_cut() {
	let cut = Scene::new(10, 10).finished(Finish::Soft).band(0, 5);
	assert_eq!(cut.finish, Finish::Soft);
	assert_eq!(cut.moved((1, 1)).finish, Finish::Soft);
	let mut scene = Scene::new(40, 40).finished(Finish::Contrast);
	surface(&mut scene, (0, 0, 40, 40), 8, plate(0, Lift::Rest), 2);
	assert!(matches!(scene.commands[0], Command::RoundRect(_, 8, _)));
}
