//! Tests of the exact steel Harpia makes of the colors it was designed on,
//! so a change of recipe is a change somebody meant.
use super::*;

/// The board's ground, plate, text and light.
const NIGHT: u32 = 0x0b0d10;
const GRAPHITE: u32 = 0x20262c;
const PALE: u32 = 0xebeff3;
const PAPER: u32 = 0xf3f5f7;
const INK: u32 = 0x1b2229;

fn parts(relief: Relief) -> [u32; 5] {
	[
		relief.edge,
		relief.light,
		relief.shade,
		relief.top,
		relief.bottom,
	]
}

fn channels(color: u32) -> [i32; 3] {
	[16, 8, 0].map(|shift| (color >> shift & 0xff) as i32)
}

/// How far apart the farthest channel of the two colors is.
fn apart(a: u32, b: u32) -> i32 {
	let (a, b) = (channels(a), channels(b));
	(0..3).map(|at| (a[at] - b[at]).abs()).max().unwrap()
}

/// How far `color` is from `from` on the way to `to`, in percent.
fn share(from: u32, to: u32, color: u32) -> f64 {
	let sum = |color| channels(color).iter().sum::<i32>() as f64;
	100.0 * (sum(color) - sum(from)) / (sum(to) - sum(from))
}

#[test]
fn a_plate_on_night_steps_up_with_its_lift() {
	let steps = [(Lift::Low, 5.0), (Lift::Rest, 11.0), (Lift::High, 19.0)];
	for (lift, percent) in steps {
		let plate = plate(NIGHT, lift);
		let face = over(toward(NIGHT, WHITE, percent as u32), NIGHT);
		assert_eq!(parts(plate), parts(face), "{lift:?}");
		let middle = blend(plate.top, plate.bottom, 127);
		let off = (share(NIGHT, WHITE, middle) - percent).abs();
		assert!(off < 2.5, "{lift:?} is {off} from {percent}%");
	}
}

#[test]
fn a_plate_on_gray_steps_up_less() {
	const GRAY: u32 = 0x3a3f45;
	assert!(luminance(GRAY) > 0.02 && dark(GRAY));
	assert!(luminance(NIGHT) < 0.02);
	let step = |ground, lift| {
		let plate = plate(ground, lift);
		share(ground, WHITE, blend(plate.top, plate.bottom, 127))
	};
	assert!(step(GRAY, Lift::Rest) < step(NIGHT, Lift::Rest));
	assert!(step(GRAY, Lift::High) < step(NIGHT, Lift::High));
	for ground in [GRAY, NIGHT] {
		assert!(step(ground, Lift::Low) < step(ground, Lift::Rest));
		assert!(step(ground, Lift::Rest) < step(ground, Lift::High));
	}
}

#[test]
fn paper_plates_are_white_and_darken_under_the_pointer() {
	for lift in [Lift::Low, Lift::Rest] {
		let plate = plate(PAPER, lift);
		assert_eq!(plate.light, WHITE, "{lift:?}");
		assert!(luminance(plate.bottom) > luminance(PAPER), "{lift:?}");
	}
	let high = plate(PAPER, Lift::High);
	assert!(luminance(high.top) < luminance(plate(PAPER, Lift::Rest).top));
	assert!(luminance(high.bottom) < luminance(PAPER));
}

#[test]
fn light_falls_on_every_part_of_a_plate_in_order() {
	for ground in [NIGHT, GRAPHITE, PAPER, 0x1c1c1e, 0xffffff] {
		for lift in [Lift::Low, Lift::Rest, Lift::High] {
			let [edge, light, shade, top, bottom] = parts(plate(ground, lift)).map(luminance);
			assert!(light >= top, "{ground:06x} {lift:?}");
			assert!(top >= bottom, "{ground:06x} {lift:?}");
			assert!(bottom >= shade, "{ground:06x} {lift:?}");
			assert!(edge <= bottom, "{ground:06x} {lift:?}");
		}
	}
}

#[test]
fn a_groove_is_shaded_at_the_top_and_lit_at_its_far_rim() {
	for ground in [NIGHT, GRAPHITE, PAPER, 0x1c1c1e] {
		let well = groove(ground);
		let [edge, light, shade, top, bottom] = parts(well).map(luminance);
		let ground = luminance(ground);
		assert!(light <= top && top <= bottom, "{ground}");
		assert!(bottom < ground, "cut in, not standing out");
		assert!(shade > ground, "the far rim catches the light");
		assert!(edge < ground);
	}
	assert_eq!(groove(PAPER).shade, WHITE);
}

#[test]
fn lit_steel_brightens_toward_the_pointer_on_night_and_on_paper() {
	for (ground, fg) in [(NIGHT, PALE), (PAPER, INK)] {
		let (rest, under) = (lit(ground, fg, false), lit(ground, fg, true));
		assert_ne!(rest.top, under.top);
		assert_eq!(rest.edge, under.edge, "only its face changes");
		assert_eq!(rest.light, under.light);
		assert_eq!(rest.shade, under.shade);
	}
	// On night it gets lighter, on paper deeper.
	let top = |ground, fg, hovered| luminance(lit(ground, fg, hovered).top);
	assert!(top(NIGHT, PALE, true) > top(NIGHT, PALE, false));
	assert!(top(PAPER, INK, true) < top(PAPER, INK, false));
}

#[test]
fn night_steel_is_nearly_the_text_and_paper_steel_nearly_the_ink() {
	let night = lit(NIGHT, PALE, false);
	assert_eq!(night.light, WHITE);
	assert!((share(PALE, NIGHT, night.bottom) - 22.0).abs() < 1.0);
	let paper = lit(PAPER, INK, false);
	assert_eq!(paper.bottom, INK);
	assert!((share(INK, WHITE, paper.top) - 20.0).abs() < 1.0);
}

#[test]
fn the_ink_on_steel_is_the_ground_on_both_boards() {
	assert_eq!(ink(NIGHT, PALE), NIGHT);
	assert_eq!(ink(PAPER, INK), PAPER);
	// Gray on gray cannot be cut out: the ink moves until it reads.
	let (ground, fg) = (0x606060, 0x9a9a9a);
	let steel = lit(ground, fg, false);
	let written = ink(ground, fg);
	assert_ne!(written, ground);
	for face in [steel.top, steel.bottom] {
		assert!(ratio(written, face) >= TEXT);
	}
}

#[test]
fn text_that_reads_on_a_face_is_left_as_it_is() {
	for lift in [Lift::Low, Lift::Rest, Lift::High] {
		assert_eq!(text(plate(NIGHT, lift), PALE), PALE);
		assert_eq!(text(plate(PAPER, lift), INK), INK);
	}
}

#[test]
fn text_moves_to_the_end_that_reads_better() {
	let flat = |face| Relief {
		edge: face,
		light: face,
		shade: face,
		top: face,
		bottom: face,
	};
	for (face, fg, lighter) in [
		(0x303030, 0x505050, true),
		(0xd0d0d0, 0xb0b0b0, false),
		(0xffd000, 0xffffff, false),
		(0x0000a0, 0x000000, true),
	] {
		let moved = text(flat(face), fg);
		assert!(ratio(moved, face) >= TEXT, "{face:06x}");
		assert_eq!(luminance(moved) > luminance(fg), lighter, "{face:06x}");
	}
}

#[test]
fn quiet_text_is_moved_no_farther_than_it_must() {
	let well = groove(NIGHT);
	for color in [0x303840, 0x505860, 0x707880] {
		let said = quiet(NIGHT, color, PALE);
		assert!(ratio(said, well.top).min(ratio(said, well.bottom)) >= TEXT);
		assert!(luminance(said) < luminance(PALE), "still steps back");
	}
	assert_eq!(quiet(NIGHT, 0x9aa4ae, PALE), 0x9aa4ae);
}

#[test]
fn a_switchs_track_is_lit_on_and_cut_in_off() {
	for (ground, fg) in [(NIGHT, PALE), (GRAPHITE, PALE), (PAPER, INK)] {
		let (on, _) = switch(ground, fg, true);
		let (off, _) = switch(ground, fg, false);
		assert_eq!(parts(on), parts(lit(ground, fg, false)));
		assert_eq!(parts(off), parts(groove(ground)));
	}
}

#[test]
fn a_switchs_knob_is_dark_on_lit_steel_and_pale_in_the_groove() {
	let knob = |on| luminance(switch(NIGHT, PALE, on).1.top);
	assert!(knob(true) < 0.05);
	assert!(knob(false) > 0.2);
	for on in [true, false] {
		assert_eq!(switch(PAPER, INK, on).1.top, WHITE, "on paper always white");
	}
}

#[test]
fn shadows_have_three_layers_and_the_innermost_goes_on() {
	for (ground, shares) in [(NIGHT, [30, 45, 60]), (PAPER, [4, 8, 13])] {
		for (layer, share) in shares.into_iter().enumerate() {
			assert_eq!(shadow(ground, layer), toward(ground, BLACK, share));
		}
		assert_eq!(shadow(ground, 3), shadow(ground, 2));
		assert_eq!(shadow(ground, usize::MAX), shadow(ground, 2));
	}
}

#[test]
fn an_engraved_line_is_dark_then_light() {
	for ground in [NIGHT, GRAPHITE, PAPER] {
		let (cut, light) = engraved(ground);
		assert!(luminance(cut) < luminance(ground), "{ground:06x}");
		assert!(luminance(light) > luminance(ground), "{ground:06x}");
	}
	assert_eq!(engraved(PAPER).1, WHITE);
}

#[test]
fn the_sky_is_a_hint_of_steel_at_night_and_white_by_day() {
	const STEEL: u32 = 0xbcd0e4;
	let night = sky(NIGHT, STEEL);
	assert!((share(NIGHT, STEEL, night) - 8.0).abs() < 1.0);
	let [r, _, b] = channels(night);
	assert!(b > r, "it is blue, as the steel is");
	assert_eq!(sky(PAPER, STEEL), toward(PAPER, WHITE, 60));
	assert_eq!(sky(PAPER, STEEL), sky(PAPER, 0xff0000));
}

#[test]
fn a_flat_finish_is_the_middle_of_the_steel_it_replaces() {
	for relief in [
		plate(NIGHT, Lift::Rest),
		groove(PAPER),
		lit(NIGHT, PALE, false),
	] {
		for finish in [Finish::Line, Finish::Soft, Finish::Contrast] {
			let flat = finish.of(relief);
			assert_eq!([flat.light, flat.shade, flat.bottom], [flat.top; 3]);
			let (up, down) = (apart(flat.top, relief.top), apart(flat.top, relief.bottom));
			assert!((up - down).abs() <= 2, "{finish:?}: {up} and {down}");
		}
		assert_eq!(parts(Finish::Steel.of(relief)), parts(relief));
	}
}

#[test]
fn outlines_are_as_strong_as_their_finish_says() {
	for (ground, fg) in [(NIGHT, PALE), (PAPER, INK), (0x1c1c1e, PALE)] {
		for relief in [plate(ground, Lift::Rest), lit(ground, fg, false)] {
			let edge = |finish: Finish| {
				let flat = finish.of(relief);
				ratio(flat.edge, flat.top)
			};
			assert!(edge(Finish::Line) >= 1.6);
			assert!(edge(Finish::Contrast) >= UI + 1.5);
			assert_eq!(edge(Finish::Soft), 1.0);
			assert!(edge(Finish::Line) < edge(Finish::Contrast));
		}
	}
}

#[test]
fn bars_end_in_a_line_only_where_the_finish_has_lines() {
	for ground in [NIGHT, PAPER] {
		assert_eq!(Finish::Steel.rule(ground), engraved(ground));
		assert_eq!(Finish::Soft.rule(ground), (ground, ground));
		for (finish, least) in [(Finish::Line, 1.35), (Finish::Contrast, UI)] {
			let (line, under) = finish.rule(ground);
			assert_eq!(under, ground, "one line, not two");
			assert!(ratio(line, ground) >= least, "{finish:?}");
		}
	}
}

#[test]
fn corners_follow_the_finish_at_every_size() {
	for (radius, height, line, soft) in [
		(8, 28, 5, 14),
		(8, 100, 5, 14),
		(8, 16, 5, 8),
		(14, 200, 8, 24),
		(14, 30, 8, 15),
		(6, 22, 3, 10),
		(0, 40, 0, 0),
	] {
		assert_eq!(Finish::Steel.radius(radius, height), radius);
		assert_eq!(Finish::Contrast.radius(radius, height), radius);
		assert_eq!(Finish::Line.radius(radius, height), line, "{radius}");
		assert_eq!(Finish::Soft.radius(radius, height), soft, "{radius}");
	}
}

#[test]
fn a_finish_is_found_by_its_name_alone() {
	for (name, finish) in [
		("steel", Some(Finish::Steel)),
		("Line", Some(Finish::Line)),
		(" SOFT ", Some(Finish::Soft)),
		("contrast", Some(Finish::Contrast)),
		("", None),
		("steely", None),
		("st eel", None),
		("flat", None),
	] {
		assert_eq!(Finish::named(name), finish, "{name:?}");
	}
	assert_eq!(Finish::default(), Finish::Steel);
}
