//! Tests of what each of Harpia's surfaces records: where its lines are and
//! how thick, how round it is in each finish, and in which steel.
use super::*;
use crate::{
	render::{header::TabShape, label::Label, popover::Field, scene::Command},
	ui::bevel::Look,
};

const SIZE: (usize, usize) = (400, 300);
const COLORS: HeaderColors = HeaderColors {
	bar: 0x0b0d10,
	separator: 0x2b343d,
	hover: 0x1c232b,
	raised: 0x161b21,
	fg: 0xebeff3,
	dim: 0x8894a0,
	accent: 0xbcd0e4,
	look: Look::Harpia,
};

fn style(scale: usize) -> Style {
	Style {
		scale,
		px: 13.0 * scale as f32,
		colors: COLORS,
	}
}

fn buttons(scale: usize) -> ButtonStyle {
	ButtonStyle {
		scale,
		background: COLORS.raised,
		border: COLORS.separator,
		accent: COLORS.accent,
		look: Look::Harpia,
	}
}

fn recorded(finish: Finish, draw: impl FnOnce(&mut Scene)) -> Vec<Command> {
	let mut scene = Scene::new(SIZE.0, SIZE.1).finished(finish);
	draw(&mut scene);
	scene.commands
}

fn steel(draw: impl FnOnce(&mut Scene)) -> Vec<Command> {
	recorded(Finish::Steel, draw)
}

fn rounds(commands: &[Command]) -> Vec<(Rect, usize, u32)> {
	let round = |command: &Command| match *command {
		Command::RoundRect(rect, radius, color) => Some((rect, radius, color)),
		_ => None,
	};
	commands.iter().filter_map(round).collect()
}

fn lines(commands: &[Command]) -> Vec<(Rect, u32)> {
	let line = |command: &Command| match *command {
		Command::Rect(rect, color) => Some((rect, color)),
		_ => None,
	};
	commands.iter().filter_map(line).collect()
}

/// The outline, the shade and the light of the surface over `rect`.
fn relief_at(commands: &[Command], rect: Rect) -> Option<(usize, [u32; 3])> {
	let found = rounds(commands);
	let first = found.iter().position(|round| round.0 == rect)?;
	let [edge, shade, light] = *found.get(first..first + 3)?.as_array()?;
	Some((edge.1, [edge.2, shade.2, light.2]))
}

fn trio(relief: Relief) -> [u32; 3] {
	[relief.edge, relief.shade, relief.light]
}

#[test]
fn a_surface_is_an_outline_with_light_over_and_shade_under_its_face() {
	for scale in 1..=4 {
		let (rect, line) = ((20, 30, 200, 60), hairline(scale));
		let face = plate(COLORS.bar, Lift::Rest);
		let found = rounds(&steel(|p| surface(p, rect, 8 * scale, face, scale)));
		let (x, y, w, h) = rect;
		let inner = (x + line, y + line, w - 2 * line, h - 2 * line);
		assert_eq!(found[0], (rect, 8 * scale, face.edge));
		assert_eq!((found[1].0, found[1].2), (inner, face.shade));
		let lit = (inner.0, inner.1, inner.2, inner.3 - line);
		assert_eq!((found[2].0, found[2].2), (lit, face.light));
		assert!(found[1].1 < found[0].1, "the corners share a center");
	}
}

#[test]
fn a_surfaces_corners_and_lines_follow_the_finish() {
	let rect = (20, 30, 200, 60);
	let face = plate(COLORS.bar, Lift::Rest);
	for (finish, radius, line) in [
		(Finish::Steel, 16, 1),
		(Finish::Line, 10, 1),
		(Finish::Soft, 28, 1),
		(Finish::Contrast, 16, 2),
	] {
		let found = rounds(&recorded(finish, |p| surface(p, rect, 16, face, 2)));
		assert_eq!(found[0], (rect, radius, finish.of(face).edge), "{finish:?}");
		assert_eq!(found[1].0.0 - rect.0, line, "{finish:?}");
	}
}

#[test]
fn bars_are_ruled_on_the_side_that_meets_the_terminal() {
	let rect = (10, 20, 300, 40);
	let (cut, light) = engraved_of(COLORS.bar);
	for (scale, line) in [(1, 1), (2, 1), (3, 2)] {
		for (facing, first, second) in [
			(
				Facing::Below,
				(10, 60 - 2 * line, 300, line),
				(10, 60 - line, 300, line),
			),
			(
				Facing::Above,
				(10, 20, 300, line),
				(10, 20 + line, 300, line),
			),
			(
				Facing::Right,
				(310 - 2 * line, 20, line, 40),
				(310 - line, 20, line, 40),
			),
		] {
			let commands = steel(|p| bar(p, rect, COLORS.bar, scale, facing));
			assert_eq!(
				lines(&commands),
				[(rect, COLORS.bar), (first, cut), (second, light)],
				"{facing:?} at {scale}x"
			);
		}
	}
}

fn engraved_of(ground: u32) -> (u32, u32) {
	crate::ui::harpia::engraved(ground)
}

#[test]
fn the_header_is_lit_from_the_top_edge_down_to_the_terminals_ground() {
	let rect = (0, 0, 400, 44);
	let commands = steel(|p| header(p, rect, COLORS, 1));
	let bands = lines(&commands);
	let color_at = |row: usize| {
		bands
			.iter()
			.find(|((_, y, _, h), _)| (*y..y + h).contains(&row))
			.map_or(rounds(&commands)[0].2, |band| band.1)
	};
	assert_eq!(color_at(0), sky(COLORS.bar, COLORS.accent));
	assert_eq!(
		color_at(43),
		COLORS.bar,
		"no line where the terminal begins"
	);
	for ((x, y, w, h), _) in bands {
		assert!(x + w <= 400 && y + h <= 44);
	}
}

#[test]
fn a_flat_header_is_a_bar_with_the_finishs_line() {
	let rect = (0, 0, 400, 44);
	for finish in [Finish::Line, Finish::Soft, Finish::Contrast] {
		let header = lines(&recorded(finish, |p| header(p, rect, COLORS, 2)));
		let plain = lines(&recorded(finish, |p| {
			bar(p, rect, COLORS.bar, 2, Facing::Below)
		}));
		assert_eq!(header, plain, "{finish:?}");
		assert_eq!(header[1].1, finish.rule(COLORS.bar).0, "{finish:?}");
	}
}

#[test]
fn a_tab_in_the_themes_color_is_a_plate_and_any_other_keeps_its_own() {
	let own = tab_plate(COLORS, COLORS.raised);
	assert_eq!(trio(own), trio(plate(COLORS.bar, Lift::Rest)));
	for fill in [0x803030, 0x208040, 0xf0e0a0] {
		let tinted = tab_plate(COLORS, fill);
		let face = crate::ui::harpia::over(fill, COLORS.bar);
		assert_eq!((tinted.top, tinted.bottom), (face.top, face.bottom));
	}
}

fn tab<'a>(badge: Option<Badge>) -> HeaderTab<'a> {
	HeaderTab {
		x: 0,
		width: 120,
		label: Label {
			title: "Shell",
			status: Some("vim"),
			colors: (COLORS.fg, COLORS.dim),
		},
		place: None,
		fill: None,
		badge,
		panes: Some(COLORS.dim),
		shape: TabShape::Floating,
		progress: None,
		close: None,
		active: true,
	}
}

#[test]
fn everything_written_on_a_tinted_tab_moves_until_it_reads() {
	for fill in [0x803030, 0xf0e0a0, 0x7f7f7f, 0xffffff, 0x000000] {
		let face = tab_plate(COLORS, fill);
		let badge = Some(Badge::Bell(COLORS.accent));
		let (colors, tab) = tab_ink(COLORS, tab(badge), face);
		let Some(Badge::Bell(bell)) = tab.badge else {
			panic!("the bell is gone");
		};
		// On a middle gray neither black nor white is that far away.
		let least = |color: u32| {
			let on = |shade| crate::ui::contrast::ratio(color, shade);
			on(face.top).min(on(face.bottom))
		};
		let possible = least(0x000000).max(least(0xffffff)).min(TEXT);
		for (what, color) in [
			("text", colors.fg),
			("quiet text", colors.dim),
			("title", tab.label.colors.0),
			("status", tab.label.colors.1),
			("panes", tab.panes.unwrap()),
			("bell", bell),
		] {
			let contrast = least(color);
			assert!(contrast >= possible, "{what} on {fill:06x}: {contrast:.2}");
		}
	}
}

#[test]
fn a_dot_on_a_tab_keeps_the_color_it_means_something_by() {
	let face = tab_plate(COLORS, 0xf0e0a0);
	for color in [0xd98a85, 0x9dbfb0, 0xd2b06c] {
		let (_, tab) = tab_ink(COLORS, tab(Some(Badge::Dot(color))), face);
		assert!(matches!(tab.badge, Some(Badge::Dot(same)) if same == color));
	}
	let (_, plain) = tab_ink(COLORS, tab(None), face);
	assert!(plain.badge.is_none());
}

fn sheet(scale: usize) -> Popover<'static> {
	Popover {
		rect: (60 * scale, 40 * scale, 240 * scale, 160 * scale),
		style: style(scale),
		field: Field {
			rect: (70 * scale, 50 * scale, 200 * scale, 30 * scale),
			text: "",
			placeholder: "",
			search: true,
			trailing: None,
		},
		buttons: Vec::new(),
		note: None,
		rows: Vec::new(),
	}
}

#[test]
fn a_popover_is_three_shadows_a_sheet_and_a_field_cut_into_it() {
	let sheet = sheet(1);
	let mut on = style(1);
	let commands = steel(|p| on = popover(p, &sheet));
	let found = rounds(&commands);
	let ground = COLORS.raised;
	for (layer, round) in found[..3].iter().enumerate() {
		assert_eq!((round.1, round.2), (PANEL, shadow(ground, layer)));
	}
	for pair in found[..3].windows(2) {
		assert!(pair[0].0.2 > pair[1].0.2, "each inside the last");
	}
	let low = plate(ground, Lift::Low);
	let frame = panel(sheet.rect, 1);
	assert_eq!(relief_at(&commands, frame), Some((PANEL, trio(low))));
	let well = groove(middle(low));
	let field = relief_at(&commands, sheet.field.rect);
	assert_eq!(field, Some((PLATE, trio(well))));
	assert_eq!(on.colors.bar, middle(low), "text goes on the sheet");
	assert_eq!(on.colors.fg, COLORS.fg);
}

fn list_row(selected: bool) -> PopoverRow<'static> {
	PopoverRow {
		rect: (70, 90, 200, 30),
		text: "New tab",
		hint: None,
		selected,
	}
}

#[test]
fn a_selected_row_is_lit_steel_and_others_draw_nothing() {
	let mut ink_on_it = 0;
	let commands = steel(|p| ink_on_it = row(p, style(1), &list_row(true)));
	let steel_under = lit(COLORS.bar, COLORS.fg, false);
	let drawn = relief_at(&commands, (70, 90, 200, 30));
	assert_eq!(drawn, Some((PLATE, trio(steel_under))));
	assert_eq!(ink_on_it, ink(COLORS.bar, COLORS.fg));
	let commands = steel(|p| ink_on_it = row(p, style(1), &list_row(false)));
	assert!(commands.is_empty());
	assert_eq!(ink_on_it, COLORS.fg);
}

#[test]
fn a_keycap_is_a_chip_cut_into_what_it_lies_on() {
	let rect = (100, 100, 40, 20);
	for scale in [1, 2] {
		let on_sheet = steel(|p| keycap(p, rect, style(scale), false));
		let cut = trio(groove(COLORS.bar));
		assert_eq!(relief_at(&on_sheet, rect), Some((CHIP * scale, cut)));
		let on_steel = steel(|p| keycap(p, rect, style(scale), true));
		let ground = middle(lit(COLORS.bar, COLORS.fg, false));
		let cut = trio(groove(ground));
		assert_eq!(relief_at(&on_steel, rect), Some((CHIP * scale, cut)));
		// Its face is the steel's own, so the hint reads as the row's text.
		for (_, color) in lines(&on_steel) {
			assert_eq!(color, ground);
		}
	}
}

fn press(active: bool, hovered: bool) -> (Vec<Command>, u32) {
	let button = PopoverButton {
		rect: (100, 100, 28, 28),
		glyph: "Aa",
		active,
		hovered,
	};
	let mut color = 0;
	let commands = steel(|p| color = popover_button(p, style(1), &button));
	(commands, color)
}

#[test]
fn a_popovers_button_has_a_face_only_when_on_or_pointed_at() {
	let rect = (100, 100, 28, 28);
	let (bar, fg) = (COLORS.bar, COLORS.fg);
	let high = plate(bar, Lift::High);
	for (active, hovered, face, color) in [
		(false, false, None, COLORS.dim),
		(false, true, Some(high), text(high, fg)),
		(true, false, Some(lit(bar, fg, false)), ink(bar, fg)),
		(true, true, Some(lit(bar, fg, true)), ink(bar, fg)),
	] {
		let (commands, written) = press(active, hovered);
		let drawn = relief_at(&commands, rect);
		assert_eq!(drawn, face.map(|face| (PLATE, trio(face))));
		assert_eq!(written, color, "{active} {hovered}");
	}
}

#[test]
fn a_toggle_has_a_face_for_each_of_its_states() {
	let rect = (40, 40, 120, 32);
	let (ground, fg) = (COLORS.raised, COLORS.fg);
	let (rest, high) = (plate(ground, Lift::Rest), plate(ground, Lift::High));
	for ((on, hovered, bare), face) in [
		((false, false, false), Some(rest)),
		((false, true, false), Some(high)),
		((false, false, true), None),
		((false, true, true), Some(rest)),
		((true, false, false), Some(lit(ground, fg, false))),
		((true, true, false), Some(lit(ground, fg, true))),
		((true, false, true), Some(lit(ground, fg, false))),
		((true, true, true), Some(lit(ground, fg, true))),
	] {
		let mut color = 0;
		let commands = steel(|p| color = toggle(p, buttons(1), rect, (on, hovered, bare), fg));
		assert!(matches!(commands[0], Command::Focusable(there) if there == rect));
		let drawn = relief_at(&commands, rect);
		let state = format!("on {on}, hovered {hovered}, bare {bare}");
		assert_eq!(drawn, face.map(|face| (PLATE, trio(face))), "{state}");
		let wanted = if on { ink(ground, fg) } else { fg };
		assert_eq!(color, wanted, "{state}");
	}
}

#[test]
fn a_switch_is_a_pill_with_a_round_knob() {
	let (track, knob) = ((40, 40, 34, 20), (42, 42, 16, 16));
	let ground = (COLORS.raised, COLORS.fg);
	for on in [true, false] {
		let commands = steel(|p| switch(p, (track, knob), ground, on, 1));
		let (well, face) = crate::ui::harpia::switch(ground.0, ground.1, on);
		assert_eq!(relief_at(&commands, track), Some((10, trio(well))));
		assert_eq!(relief_at(&commands, knob), Some((8, trio(face))));
	}
}

#[test]
fn a_knob_keeps_its_outline_in_every_finish() {
	let (track, knob) = ((40, 40, 34, 20), (42, 42, 16, 16));
	let ground = (COLORS.raised, COLORS.fg);
	let face = crate::ui::harpia::switch(ground.0, ground.1, true).1;
	for finish in Finish::ALL {
		let commands = recorded(finish, |p| switch(p, (track, knob), ground, true, 1));
		assert_eq!(relief_at(&commands, knob), Some((8, trio(face))));
	}
}

#[test]
fn a_choice_lies_in_its_groove_with_corners_round_the_same_center() {
	let (track, chosen) = ((40, 40, 160, 28), (42, 42, 78, 24));
	for scale in [1, 2] {
		let commands = steel(|p| choices(p, (track, Some(chosen)), COLORS.raised, scale));
		let well = trio(groove(COLORS.raised));
		assert_eq!(relief_at(&commands, track), Some((PLATE * scale, well)));
		let (radius, face) = relief_at(&commands, chosen).unwrap();
		assert_eq!(face, trio(plate(COLORS.raised, Lift::High)));
		assert_eq!(radius, concentric(PLATE * scale, 2 * scale));
	}
	let empty = steel(|p| choices(p, (track, None), COLORS.raised, 1));
	assert!(relief_at(&empty, track).is_some());
	assert_eq!(relief_at(&empty, chosen), None);
}

#[test]
fn the_middle_is_as_far_from_the_top_as_from_the_bottom() {
	for ground in [COLORS.bar, COLORS.raised, 0xf3f5f7] {
		let face = plate(ground, Lift::High);
		let green = |color: u32| (color >> 8 & 0xff) as i32;
		let (top, bottom) = (green(face.top), green(face.bottom));
		let off = green(middle(face)) * 2 - top - bottom;
		assert!(off.abs() <= 2, "{ground:06x}: {off}");
	}
}
