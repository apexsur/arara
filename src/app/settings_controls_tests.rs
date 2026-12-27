//! Tests of Harpia's controls in Settings: exactly where each is drawn in
//! its row, in which steel, and that it stays the same at every scale.
use super::{
	settings_harpia::{card, card_ground, cards, key, muted, primary, segmented, stepper},
	settings_pen::{Pen, blur_switch_rect, knob_rect, segment_rect, switch_rect},
	settings_pen_tests::{STYLE, record_in, texts},
	settings_view::ROW_HEIGHT,
};
use crate::{
	render::{
		harpia::hairline,
		painter::ButtonStyle,
		scene::{Command, Rect, Scene},
	},
	ui::{
		bevel::{Look, Relief},
		contrast::{TEXT, ratio},
		harpia::{CHIP, Finish, Lift, PANEL, PLATE, groove, ink, lit, plate, text},
	},
};

const FG: u32 = 0xeeeeee;
const PAGE: usize = 700;

fn drawn(scale: usize, draw: impl FnOnce(&mut Pen, &mut Scene, ButtonStyle)) -> Vec<Command> {
	record_in((PAGE, 640), scale, |pen, p, mut style| {
		style.look = Look::Harpia;
		draw(pen, p, style);
	})
}

fn focusable(commands: &[Command]) -> Vec<Rect> {
	let focus = |command: &Command| match *command {
		Command::Focusable(rect) => Some(rect),
		_ => None,
	};
	commands.iter().filter_map(focus).collect()
}

/// The radius and the outline, shade and light of the surface over `rect`.
fn surface_at(commands: &[Command], rect: Rect) -> Option<(usize, [u32; 3])> {
	let round = |command: &Command| match *command {
		Command::RoundRect(rect, radius, color) => Some((rect, radius, color)),
		_ => None,
	};
	let found: Vec<_> = commands.iter().filter_map(round).collect();
	let first = found.iter().position(|round| round.0 == rect)?;
	let [edge, shade, light] = *found.get(first..first + 3)?.as_array()?;
	Some((edge.1, [edge.2, shade.2, light.2]))
}

fn trio(relief: Relief) -> [u32; 3] {
	[relief.edge, relief.shade, relief.light]
}

fn ink_of(commands: &[Command], label: &str) -> u32 {
	let found = commands.iter().find_map(|command| match command {
		Command::Text { text, color, .. } if text == label => Some(*color),
		_ => None,
	});
	found.unwrap_or_else(|| panic!("{label} is not drawn"))
}

/// How wide `label` is written at `size`.
fn wide(label: &str, size: f32, scale: usize) -> usize {
	let mut wide = 0;
	record_in((PAGE, 640), scale, |pen, _, _| {
		wide = pen.width(label, size)
	});
	wide
}

#[test]
fn a_card_spans_its_rows_with_its_rules_inside() {
	for s in [1, 2, 3] {
		let commands = drawn(s, |_, p, style| {
			let width = (PAGE - 24) * s;
			card(p, (style.background, s), (95, 215, width), &[135, 175]);
		});
		let rect = (12 * s, 95 * s, (PAGE - 24) * s, 120 * s);
		let low = plate(STYLE.background, Lift::Low);
		assert_eq!(surface_at(&commands, rect), Some((PANEL * s, trio(low))));
		let (cut, light) = Finish::Steel.rule(card_ground(STYLE.background));
		let line = hairline(s);
		for rule in [135, 175] {
			for (y, color) in [(rule * s, cut), (rule * s + line, light)] {
				let wanted = (24 * s, y, (PAGE - 48) * s, line);
				let found = commands.iter().any(
					|command| matches!(command, Command::Rect(there, ink) if *there == wanted && *ink == color),
				);
				assert!(found, "a rule at {rule} at {s}x");
			}
		}
	}
}

#[test]
fn cards_reach_across_the_page_and_change_only_the_ground() {
	let mut on = STYLE;
	let commands = drawn(1, |_, p, style| {
		on = cards(p, style, &[(95, 200, &[]), (210, 300, &[250])]);
	});
	for (top, bottom) in [(95, 200), (210, 300)] {
		let rect = (12, top, PAGE - 24, bottom - top);
		assert!(surface_at(&commands, rect).is_some(), "{top}");
	}
	assert_eq!(on.background, card_ground(STYLE.background));
	assert_eq!((on.border, on.accent), (STYLE.border, STYLE.accent));
	assert_eq!((on.scale, on.look), (1, Look::Harpia));
}

fn binding(label: &str, recording: bool, hovered: bool, scale: usize) -> Vec<Command> {
	drawn(scale, |pen, p, style| {
		let room = (500 * scale, 176 * scale);
		key(pen, p, style, (100, room), (label, recording, hovered));
	})
}

#[test]
fn a_key_ends_where_its_room_does_with_even_sides() {
	for s in [1, 2] {
		for label in ["⌘T", "⇧⌘P", "Not set", "⌃⌥⇧⌘Page Down"] {
			let commands = binding(label, false, false, s);
			let width = (wide(label, 0.74, s) + 24 * s).max(44 * s);
			let rect = (676 * s - width, 106 * s, width, 28 * s);
			let rest = plate(STYLE.background, Lift::Rest);
			let found = surface_at(&commands, rect);
			assert_eq!(found, Some((PLATE * s, trio(rest))), "{label} at {s}x");
			assert_eq!(focusable(&commands), [(500 * s, 100 * s, 176 * s, 40 * s)]);
		}
	}
}

#[test]
fn a_key_is_in_the_steel_of_its_state() {
	let ground = STYLE.background;
	let (rest, high) = (plate(ground, Lift::Rest), plate(ground, Lift::High));
	let recorded = lit(ground, FG, false);
	for (recording, hovered, face, color) in [
		(false, false, rest, text(rest, FG)),
		(false, true, high, text(high, FG)),
		(true, false, recorded, ink(ground, FG)),
		(true, true, recorded, ink(ground, FG)),
	] {
		let commands = binding("⇧⌘P", recording, hovered, 1);
		let width = wide("⇧⌘P", 0.74, 1) + 24;
		let rect = (676 - width.max(44), 106, width.max(44), 28);
		let found = surface_at(&commands, rect).map(|(_, face)| face);
		assert_eq!(found, Some(trio(face)), "{recording} {hovered}");
		assert_eq!(ink_of(&commands, "⇧⌘P"), color);
	}
}

#[test]
fn a_keys_label_never_leaves_its_plate() {
	for label in ["a", "⌘T", "Control Option Shift Command Page Down"] {
		let commands = binding(label, false, false, 1);
		let (shown, (x, _)) = texts(&commands).remove(0);
		assert!(x >= 500, "{shown}");
		assert!(x + wide(&shown, 0.74, 1) <= 676, "{shown}");
		assert_eq!(shown == label, label.len() < 12, "{shown}");
	}
}

#[test]
fn a_stepper_is_a_groove_with_a_plate_at_each_end() {
	for s in [1, 2] {
		let (left, right) = (500 * s, 676 * s);
		let commands = drawn(s, |pen, p, style| {
			stepper(pen, p, style, (100, left, right), "14 pt");
		});
		let well = trio(groove(STYLE.background));
		let track = (left, 105 * s, right - left, 30 * s);
		assert_eq!(surface_at(&commands, track), Some((PLATE * s, well)));
		let face = plate(STYLE.background, Lift::High);
		let ends = [left + 2 * s, right - 46 * s];
		for x in ends {
			let end = (x, 107 * s, 44 * s, 26 * s);
			assert_eq!(surface_at(&commands, end), Some((CHIP * s, trio(face))));
		}
		let focus: Vec<Rect> = ends.map(|x| (x, 100 * s, 44 * s, 40 * s)).to_vec();
		assert_eq!(focusable(&commands), focus, "minus, then plus");
	}
}

#[test]
fn a_steppers_value_is_in_the_middle_between_its_signs() {
	for value in ["8", "14 pt", "100%", "100000"] {
		let commands = drawn(1, |pen, p, style| {
			stepper(pen, p, style, (100, 500, 676), value);
		});
		let found = texts(&commands);
		let said: Vec<&str> = found.iter().map(|(text, _)| text.as_str()).collect();
		assert_eq!(said, ["−", "+", value]);
		let (x, width) = (found[2].1.0, wide(value, 0.78, 1));
		let (before, after) = (x - 500, 676 - (x + width));
		assert!(before.abs_diff(after) <= 1, "{value}: {before} and {after}");
		assert!(before > 46, "{value} is clear of the minus");
	}
}

#[test]
fn a_choice_writes_each_name_in_its_own_part() {
	let labels = ["Steel", "Line", "Soft", "Contrast"];
	for selected in 0..labels.len() {
		let parts: Vec<Rect> = (0..4)
			.map(|index| segment_rect(PAGE, 100, 1, index, 4))
			.collect();
		let track = (parts[0].0 - 2, 106, 4 * parts[0].2 + 4, 28);
		let commands = drawn(1, |pen, p, style| {
			segmented(pen, p, style, (track, &parts), (&labels, selected, 0.7));
		});
		assert_eq!(focusable(&commands), parts);
		let high = plate(STYLE.background, Lift::High);
		for (index, (&(x, y, w, h), label)) in parts.iter().zip(labels).enumerate() {
			let face = surface_at(&commands, (x, y, w, h)).map(|(_, face)| face);
			let on = index == selected;
			assert_eq!(face, on.then_some(trio(high)), "{label} of {selected}");
			let wanted = if on { text(high, FG) } else { muted(STYLE, FG) };
			assert_eq!(ink_of(&commands, label), wanted, "{label} of {selected}");
			let (_, (at, _)) = texts(&commands).remove(index);
			let width = wide(label, 0.7, 1);
			assert!(at >= x && at + width <= x + w, "{label} in its part");
		}
	}
}

#[test]
fn a_choice_that_is_none_of_the_names_marks_none() {
	let parts = [(502, 108, 80, 24), (582, 108, 80, 24)];
	let commands = drawn(1, |pen, p, style| {
		let track = ((500, 106, 164, 28), &parts[..]);
		segmented(pen, p, style, track, (&["One", "Two"], 2, 0.7));
	});
	for (part, label) in parts.into_iter().zip(["One", "Two"]) {
		assert_eq!(surface_at(&commands, part), None);
		assert_eq!(ink_of(&commands, label), muted(STYLE, FG));
	}
}

#[test]
fn the_main_action_is_rounder_than_other_buttons_and_lights_more_when_pointed_at() {
	let rect = (560, 590, 120, 36);
	for s in [1, 2] {
		for hovered in [false, true] {
			let commands = drawn(s, |pen, p, _| {
				primary(pen, p, rect, STYLE.background, "Save", hovered);
			});
			let face = trio(lit(STYLE.background, FG, hovered));
			let found = surface_at(&commands, rect);
			assert_eq!(found, Some(((PLATE + 2) * s, face)));
			assert_eq!(focusable(&commands), [rect]);
			assert_eq!(ink_of(&commands, "Save"), ink(STYLE.background, FG));
		}
	}
}

#[test]
fn a_switch_is_harpias_wherever_it_is_put() {
	for s in [1, 2] {
		for on in [true, false] {
			let commands = drawn(s, |pen, p, style| pen.switch(p, style, 200, on));
			let track = switch_rect(PAGE * s, 200, s);
			let (well, face) = crate::ui::harpia::switch(STYLE.background, FG, on);
			let knob = knob_rect(track, on, s);
			assert_eq!(surface_at(&commands, track), Some((10 * s, trio(well))));
			assert_eq!(surface_at(&commands, knob), Some((8 * s, trio(face))));
			let hit = (track.0 - 8 * s, 200 * s, 50 * s, ROW_HEIGHT * s);
			assert_eq!(focusable(&commands), [hit]);
		}
	}
	let beside = blur_switch_rect(PAGE, 200, 1);
	let commands = drawn(1, |pen, p, style| {
		pen.switch_at(p, style, (beside, 200), true)
	});
	assert!(surface_at(&commands, beside).is_some());
}

#[test]
fn quiet_text_steps_back_and_still_reads_on_every_ground() {
	for background in [0x0b0d10, 0x20262c, 0x101010, 0x3a3f45] {
		let style = ButtonStyle {
			background,
			..STYLE
		};
		let said = muted(style, FG);
		assert!(ratio(said, background) >= TEXT, "{background:06x}");
		assert!(
			ratio(said, background) < ratio(FG, background),
			"{background:06x}"
		);
	}
}

#[test]
fn a_row_of_names_shrinks_together_and_never_past_half() {
	let labels = ["Steel", "Line", "Contrast"];
	drawn(1, |pen, _, _| {
		let full = pen.width("Contrast", 0.8);
		assert_eq!(pen.size_within(&labels, full, 0.8), 0.8, "it fits");
		let size = pen.size_within(&labels, full - 8, 0.8);
		assert!(size < 0.8 && size > 0.4);
		for label in labels {
			assert!(pen.width(label, size) <= full - 8, "{label}");
		}
		assert_eq!(pen.size_within(&labels, 1, 0.8), 0.4, "no smaller");
		assert_eq!(pen.size_within(&[], 0, 0.8), 0.8);
	});
}

#[test]
fn a_cut_text_ends_in_an_ellipsis_and_fits() {
	drawn(2, |pen, _, _| {
		let name = "A very long family name indeed";
		let whole = pen.width(name, 0.8);
		assert_eq!(pen.fit(name, whole, 0.8), name);
		for room in [whole - 1, whole / 2, whole / 4] {
			let cut = pen.fit(name, room, 0.8);
			assert!(cut.ends_with('…'), "{cut}");
			assert!(pen.width(&cut, 0.8) <= room, "{cut}");
		}
	});
}
