//! Tests of how the Theme page looks: the picker's marks, the sample of a
//! terminal, the swatches and their rings, and the button to start from a
//! theme.
use super::{ThemeMaker, compose_theme};
use crate::{
	app::{
		settings_harpia::{card_ground, muted},
		settings_pen_tests::{STYLE, record_in, texts},
	},
	render::{
		blend::blend,
		painter::ButtonStyle,
		scene::{Command, Rect},
	},
	theme::{Theme, ThemeKind},
	theme_custom::{Colors, NAMED, SLOTS},
	ui::{
		bevel::Look,
		contrast::{TEXT, ratio},
		theme_page::{Part, Places, places},
	},
};

/// The pen's color in `record_in`.
const FG: u32 = 0xeeeeee;
const HARPIA: ButtonStyle = ButtonStyle {
	look: Look::Harpia,
	..STYLE
};

fn maker(kind: ThemeKind) -> ThemeMaker {
	ThemeMaker::load("", &Theme::from_kind(kind))
}

/// The page `width` wide at `scale` in `look`, the pointer at `pointer`.
fn draw(
	maker: &mut ThemeMaker,
	(width, scale, look): (usize, usize, Look),
	pointer: Option<(usize, usize)>,
) -> Vec<Command> {
	maker.refresh(&places(width * scale, scale), scale);
	let hovered = |x: usize, y: usize, w: usize, h: usize| {
		pointer.is_some_and(|(px, py)| (x..x + w).contains(&px) && (y..y + h).contains(&py))
	};
	record_in((width, 640), scale, |pen, p, mut style| {
		style.look = look;
		compose_theme(maker, style, p, pen, &hovered);
	})
}

fn harpia(maker: &mut ThemeMaker) -> Vec<Command> {
	draw(maker, (760, 1, Look::Harpia), None)
}

fn rounds(commands: &[Command]) -> Vec<(Rect, usize, u32)> {
	let round = |command: &Command| match *command {
		Command::RoundRect(rect, radius, color) => Some((rect, radius, color)),
		_ => None,
	};
	commands.iter().filter_map(round).collect()
}

fn focusable(commands: &[Command]) -> Vec<Rect> {
	let focus = |command: &Command| match *command {
		Command::Focusable(rect) => Some(rect),
		_ => None,
	};
	commands.iter().filter_map(focus).collect()
}

/// The color and face of the text `wanted`, wherever it is written.
fn written(commands: &[Command], wanted: &str) -> Option<(u32, bool)> {
	commands.iter().find_map(|command| match command {
		Command::Text {
			text, color, mono, ..
		} if text == wanted => Some((*color, *mono)),
		_ => None,
	})
}

/// The rings drawn around `center`, from the outermost: size and color.
fn rings(commands: &[Command], center: (usize, usize)) -> Vec<(usize, u32)> {
	rounds(commands)
		.into_iter()
		.filter(|&((x, y, w, h), radius, _)| {
			w == h && radius == w / 2 && (x + w / 2, y + h / 2) == center
		})
		.map(|((_, _, w, _), _, color)| (w, color))
		.collect()
}

/// What is drawn around slot `index`, `grown` past it on every side.
fn around(commands: &[Command], at: &Places, index: usize, grown: usize) -> Option<(usize, u32)> {
	let (x, y, w, h) = at.slots[index];
	let wanted = (x - grown, y - grown, w + 2 * grown, h + 2 * grown);
	rounds(commands)
		.into_iter()
		.find(|round| round.0 == wanted)
		.map(|(_, radius, color)| (radius, color))
}

#[test]
fn the_marks_show_the_color_and_its_pure_hue_in_rings_that_show_on_any_color() {
	let mut maker = maker(ThemeKind::Nord);
	// A blue three quarters across the square.
	assert!(maker.write("#2040a0"));
	let commands = harpia(&mut maker);
	let [shade, hue] = places(760, 1).marks(maker.shade);
	assert_eq!(
		rings(&commands, shade),
		[(18, 0x202020), (16, 0xffffff), (12, 0x2040a0)]
	);
	let [.., (12, pure)] = rings(&commands, hue)[..] else {
		panic!("no mark on the strip");
	};
	assert_eq!(pure & 0xff, 0xff, "the hue at its strongest");
	assert_eq!(pure >> 16, 0, "with nothing of the color opposite");
}

#[test]
fn a_marks_middle_follows_what_is_picked() {
	let mut maker = maker(ThemeKind::Nord);
	let at = places(760, 1);
	for (corner, color) in [
		((at.shade.0, at.shade.1), 0xffffff),
		((at.shade.0, at.shade.1 + at.shade.3), 0x000000),
		((at.shade.0 + at.shade.2, at.shade.1 + at.shade.3), 0x000000),
	] {
		let point = (corner.0 as f64, corner.1 as f64);
		assert!(maker.press(Part::Shade, point, &at));
		let commands = harpia(&mut maker);
		let [mark, _] = at.marks(maker.shade);
		assert_eq!(rings(&commands, mark).last(), Some(&(12, color)));
	}
}

#[test]
fn the_square_and_the_strip_are_pictures_with_the_marks_over_them() {
	let mut maker = maker(ThemeKind::Nord);
	let commands = harpia(&mut maker);
	let at = places(760, 1);
	let pictures: Vec<_> = commands
		.iter()
		.enumerate()
		.filter_map(|(index, command)| match command {
			Command::Image { at, clip, .. } => Some((index, *at, *clip)),
			_ => None,
		})
		.collect();
	let [(first, corner, square), (second, _, strip)] = pictures[..] else {
		panic!("{} pictures", pictures.len());
	};
	assert_eq!((square, strip), (at.shade, at.hue));
	assert_eq!(corner, (at.shade.0 as isize, at.shade.1 as isize));
	let mark = commands
		.iter()
		.position(|command| matches!(command, Command::RoundRect((_, _, 18, 18), 9, 0x202020)))
		.unwrap();
	assert!(first < second && second < mark);
}

#[test]
fn a_page_not_yet_refreshed_draws_without_its_pictures() {
	let maker = maker(ThemeKind::Nord);
	let commands = record_in((760, 640), 1, |pen, p, style| {
		compose_theme(&maker, style, p, pen, &|_, _, _, _| false);
	});
	let picture = |command: &Command| matches!(command, Command::Image { .. });
	assert!(!commands.iter().any(picture));
	assert!(written(&commands, "Theme").is_some(), "the rest is there");
}

#[test]
fn the_hex_field_shows_the_color_until_digits_are_typed_and_those_quietly() {
	let mut maker = maker(ThemeKind::Nord);
	maker.select(2);
	let color = maker.colors.0[2];
	let commands = harpia(&mut maker);
	let full = format!("#{color:06x}");
	assert_eq!(written(&commands, &full), Some((FG, true)));
	assert!(!maker.write("4f8"));
	let commands = harpia(&mut maker);
	assert_eq!(written(&commands, &full), None, "the old color is gone");
	let card = ButtonStyle {
		background: card_ground(HARPIA.background),
		..HARPIA
	};
	assert_eq!(written(&commands, "#4f8"), Some((muted(card, FG), true)));
	assert!(maker.write("fdc"));
	let commands = harpia(&mut maker);
	assert_eq!(written(&commands, "#4f8fdc"), Some((FG, true)));
}

#[test]
fn typed_digits_start_where_the_whole_color_would() {
	let mut maker = maker(ThemeKind::Nord);
	let left = |commands: &[Command], start: &str| {
		commands.iter().find_map(|command| match command {
			Command::Text {
				text,
				at,
				mono: true,
				px,
				..
			} if text.starts_with(start) && *px > 13.5 => Some(at.0),
			_ => None,
		})
	};
	let whole = left(&harpia(&mut maker), "#");
	assert!(whole.is_some());
	for digit in ["1", "2", "3", "4", "5"] {
		maker.write(digit);
		let commands = harpia(&mut maker);
		assert_eq!(left(&commands, "#1"), whole, "{}", maker.typed);
	}
	let (x, _, w, _) = places(760, 1).hex;
	assert!((x + 1..x + w / 2).contains(&whole.unwrap()));
}

#[test]
fn the_page_names_the_slot_being_changed_beside_its_digits() {
	let at = places(760, 1);
	let mut maker = maker(ThemeKind::Nord);
	for (slot, (_, name)) in SLOTS.into_iter().enumerate() {
		maker.select(slot);
		let commands = harpia(&mut maker);
		let beside = texts(&commands).into_iter().any(|(text, (x, y))| {
			text == name && x == at.shade.0 && (at.hex.1..at.hex.1 + at.hex.3).contains(&y)
		});
		assert!(beside, "{name}");
	}
}

#[test]
fn the_chosen_swatch_alone_has_a_ring_with_a_gap() {
	let at = places(760, 1);
	let ground = card_ground(HARPIA.background);
	let mut maker = maker(ThemeKind::Nord);
	for chosen in [0, 3, NAMED, 12, SLOTS.len() - 1] {
		maker.select(chosen);
		let commands = harpia(&mut maker);
		for index in 0..SLOTS.len() {
			let ring = around(&commands, &at, index, 3);
			assert_eq!(ring.is_some(), index == chosen, "slot {index} of {chosen}");
		}
		let (outer, ink) = around(&commands, &at, chosen, 3).unwrap();
		let (inner, gap) = around(&commands, &at, chosen, 1).unwrap();
		let (radius, _) = around(&commands, &at, chosen, 0).unwrap();
		assert_eq!((ink, gap), (FG, ground));
		assert_eq!((outer, inner), (radius + 3, radius + 1), "round alike");
	}
}

#[test]
fn a_color_close_to_the_cards_has_an_edge_and_others_have_none() {
	let at = places(760, 1);
	let ground = card_ground(HARPIA.background);
	let mut maker = maker(ThemeKind::Nord);
	maker.select(0);
	maker.colors.0[1] = ground;
	maker.colors.0[2] = 0xffffff;
	maker.colors.0[3] = 0x1a1a1a;
	maker.colors.0[4] = 0xc04040;
	let commands = harpia(&mut maker);
	let edge = blend(ground, FG, 70);
	for (slot, edged) in [(1, true), (2, false), (3, true), (4, false)] {
		let found = around(&commands, &at, slot, 1).map(|(_, color)| color);
		assert_eq!(found, edged.then_some(edge), "slot {slot}");
	}
	assert!(ratio(edge, ground) > 1.3, "the edge itself shows");
}

#[test]
fn named_colors_say_their_names_the_chosen_one_in_full_strength() {
	let mut maker = maker(ThemeKind::Nord);
	maker.select(3);
	let commands = harpia(&mut maker);
	let card = ButtonStyle {
		background: card_ground(HARPIA.background),
		..HARPIA
	};
	let quiet = muted(card, FG);
	for (slot, ink) in [(0, quiet), (1, quiet), (2, quiet), (4, quiet)] {
		assert_eq!(written(&commands, SLOTS[slot].1), Some((ink, false)));
	}
	assert_eq!(written(&commands, "Selection"), Some((FG, false)));
	for name in ["Normal", "Bright"] {
		assert_eq!(written(&commands, name), Some((quiet, false)), "{name}");
	}
	assert!(ratio(quiet, card.background) >= TEXT);
}

#[test]
fn a_phones_page_leaves_out_the_names_its_swatches_have_no_room_for() {
	let mut maker = maker(ThemeKind::Nord);
	maker.select(0);
	let commands = draw(&mut maker, (375, 1, Look::Harpia), None);
	for name in ["Cursor", "Selection", "Border", "Normal", "Bright"] {
		assert_eq!(written(&commands, name), None, "{name}");
	}
	assert!(written(&commands, "Background").is_some(), "the chosen one");
}

#[test]
fn every_swatch_the_field_and_the_buttons_can_be_focused() {
	for (width, look) in [
		(760, Look::Harpia),
		(760, Look::Minimal),
		(375, Look::Harpia),
	] {
		let at = places(width, 1);
		let mut maker = maker(ThemeKind::Nord);
		let commands = draw(&mut maker, (width, 1, look), None);
		let focus = focusable(&commands);
		assert!(focus.contains(&at.hex), "{width}");
		for slot in at.slots {
			assert!(focus.contains(&slot), "{width}: {slot:?}");
		}
		let button = |rect: Rect| {
			let drawn =
				|command: &Command| matches!(command, Command::Button(there, ..) if *there == rect);
			focus.contains(&rect) || commands.iter().any(drawn)
		};
		for rect in [at.back, at.start, at.on] {
			assert!(button(rect), "{width}: {rect:?}");
		}
	}
}

#[test]
fn the_theme_to_start_from_is_named_between_its_arrows() {
	let at = places(760, 1);
	let mut maker = maker(ThemeKind::Dracula);
	let commands = harpia(&mut maker);
	for (rect, label) in [
		(at.back, "‹"),
		(at.start, "Start from Dracula"),
		(at.on, "›"),
	] {
		let (_, (x, y)) = texts(&commands)
			.into_iter()
			.find(|(text, _)| text == label)
			.unwrap_or_else(|| panic!("{label}"));
		assert!((rect.0..rect.0 + rect.2).contains(&x), "{label}");
		assert!((rect.1..rect.1 + rect.3).contains(&y), "{label}");
	}
	maker.press(Part::Base(1), (0.0, 0.0), &at);
	let commands = harpia(&mut maker);
	assert_eq!(written(&commands, "Start from Dracula"), None);
}

#[test]
fn a_long_theme_name_is_cut_inside_its_button() {
	let mut maker = maker(ThemeKind::Nord);
	let at = places(375, 1);
	for _ in 0..36 {
		maker.press(Part::Base(1), (0.0, 0.0), &at);
		let mut wide = 0;
		let commands = draw(&mut maker, (375, 1, Look::Harpia), None);
		let (label, (x, _)) = texts(&commands)
			.into_iter()
			.find(|(text, _)| text.starts_with("Start from"))
			.unwrap();
		record_in((375, 640), 1, |pen, _, _| wide = pen.width(&label, 0.68));
		let (left, _, width, _) = at.start;
		assert!(x >= left + 7 && x + wide <= left + width - 7, "{label}");
	}
}

#[test]
fn only_the_button_under_the_pointer_lights() {
	let at = places(760, 1);
	let lit = |pointer| {
		let mut maker = maker(ThemeKind::Nord);
		let commands = draw(&mut maker, (760, 1, Look::Minimal), pointer);
		let button = |command: &Command| match *command {
			Command::Button(rect, _, true) => Some(rect),
			_ => None,
		};
		commands.iter().filter_map(button).collect::<Vec<_>>()
	};
	assert_eq!(lit(None), []);
	for rect in [at.back, at.start, at.on] {
		assert_eq!(lit(Some((rect.0 + 4, rect.1 + 4))), [rect]);
	}
	let (x, y, ..) = at.shade;
	assert_eq!(lit(Some((x + 4, y + 4))), [], "the square is no button");
}

/// The texts of the sample: each with its color, by line.
fn sample(maker: &mut ThemeMaker, width: usize) -> Vec<Vec<(String, u32)>> {
	let commands = draw(maker, (width, 1, Look::Harpia), None);
	let (x, y, w, h) = places(width, 1).sample;
	let mut lines: Vec<(usize, Vec<(String, u32)>)> = Vec::new();
	for command in &commands {
		let Command::Text {
			text,
			at,
			color,
			mono: true,
			..
		} = command
		else {
			continue;
		};
		if !(x..x + w).contains(&at.0) || !(y..y + h).contains(&at.1) {
			continue;
		}
		match lines.last_mut().filter(|(top, _)| *top == at.1) {
			Some((_, line)) => line.push((text.clone(), *color)),
			None => lines.push((at.1, vec![(text.clone(), *color)])),
		}
	}
	lines.into_iter().map(|(_, line)| line).collect()
}

#[test]
fn the_sample_shows_each_color_where_a_terminal_would() {
	let mut maker = maker(ThemeKind::Nord);
	// Colors told apart at a glance.
	for (slot, color) in maker.colors.0.iter_mut().enumerate() {
		*color = 0x100000 + 0x0a0a0a * slot as u32;
	}
	let color = |slot: usize| 0x100000 + 0x0a0a0a * slot as u32;
	let ansi = |index: usize| color(NAMED + index);
	let theme = maker.colors.theme();
	let lines = sample(&mut maker, 760);
	let expected: [&[(&str, u32)]; 8] = [
		&[
			("~/arara ", ansi(4)),
			("main ", ansi(5)),
			("❯ ", ansi(2)),
			("cargo test", color(1)),
		],
		&[("running 3 tests", color(1))],
		&[("test colors ... ", color(1)), ("ok", ansi(2))],
		&[("test shades ... ", color(1)), ("FAILED", ansi(1))],
		&[("warning", ansi(3)), (": unused hue", color(1))],
		&[
			("  --> ", ansi(6)),
			("src/theme.rs:12", theme.selection.unwrap().0),
		],
		&[("// a quiet comment", ansi(8))],
		&[("❯ ", ansi(2))],
	];
	assert_eq!(lines.len(), expected.len());
	for (line, wanted) in lines.iter().zip(expected) {
		let line: Vec<_> = line
			.iter()
			.map(|(text, ink)| (text.as_str(), *ink))
			.collect();
		assert_eq!(line, wanted);
	}
}

#[test]
fn a_low_sample_keeps_the_prompt_a_result_and_the_line_with_the_cursor() {
	let lines = sample(&mut maker(ThemeKind::Nord), 375);
	let said: Vec<String> = lines
		.iter()
		.map(|line| line.iter().map(|(text, _)| text.as_str()).collect())
		.collect();
	assert_eq!(said, ["~/arara main ❯ cargo test", "running 3 tests", "❯ "]);
}

/// The plain rectangles of `color` inside the sample.
fn blocks(commands: &[Command], width: usize, color: u32) -> Vec<Rect> {
	let (x, y, w, h) = places(width, 1).sample;
	commands
		.iter()
		.filter_map(|command| match *command {
			Command::Rect(rect, fill) if fill == color => Some(rect),
			_ => None,
		})
		.filter(|rect| (x..x + w).contains(&rect.0) && (y..y + h).contains(&rect.1))
		.collect()
}

#[test]
fn the_sample_ends_in_one_cursor_a_cell_wide_and_shows_one_selection() {
	for width in [375, 760] {
		let mut maker = maker(ThemeKind::Nord);
		maker.colors.0[2] = 0xff00ff;
		maker.colors.0[3] = 0x00ff00;
		let commands = draw(&mut maker, (width, 1, Look::Harpia), None);
		let mut cell = 0;
		record_in((width, 640), 1, |pen, _, _| {
			cell = pen.mono_width("0", 0.74)
		});
		let cursor = blocks(&commands, width, 0xff00ff);
		assert_eq!(cursor.len(), 1, "{width}");
		assert_eq!(cursor[0].2, cell, "{width}");
		let selected = blocks(&commands, width, 0x00ff00);
		// The short sample has no line with a selection.
		assert_eq!(selected.len(), usize::from(width == 760));
		if let [(x, _, w, _)] = selected[..] {
			assert_eq!(w, cell * "src/theme.rs:12".len());
			assert_eq!(x, places(width, 1).sample.0 + 14 + cell * 6);
		}
	}
}

#[test]
fn the_sample_lies_on_the_themes_ground_inside_its_border() {
	let mut maker = maker(ThemeKind::Nord);
	maker.colors.0[0] = 0x010203;
	maker.colors.0[4] = 0xfefdfc;
	let commands = harpia(&mut maker);
	let (x, y, w, h) = places(760, 1).sample;
	let found = rounds(&commands);
	let border = found
		.iter()
		.position(|round| round.0 == (x, y, w, h))
		.unwrap();
	let (inner, radius, ground) = found[border + 1];
	assert_eq!(found[border].2, 0xfefdfc);
	assert_eq!((inner, ground), ((x + 1, y + 1, w - 2, h - 2), 0x010203));
	assert_eq!(radius + 1, found[border].1, "one line thick all round");
}

#[test]
fn the_sample_never_leaves_its_frame_at_any_width() {
	for width in (320..1000).step_by(20) {
		let mut maker = maker(ThemeKind::Nord);
		let commands = draw(&mut maker, (width, 1, Look::Harpia), None);
		let (x, y, w, h) = places(width, 1).sample;
		for command in &commands {
			let Command::Text {
				text,
				at,
				mono: true,
				..
			} = command
			else {
				continue;
			};
			if text.starts_with('#') {
				continue;
			}
			let mut wide = 0;
			record_in((width, 640), 1, |pen, _, _| {
				wide = pen.mono_width(text, 0.74)
			});
			assert!(at.0 >= x && at.0 + wide <= x + w, "{text:?} on {width}");
			assert!(at.1 >= y && at.1 < y + h, "{text:?} on {width}");
		}
	}
}

#[test]
fn harpia_lays_the_page_on_two_cards_and_other_looks_on_none() {
	let at = places(760, 1);
	let card = |commands: &[Command], (top, bottom): (usize, usize)| {
		let wanted = (12, top, 760 - 24, bottom - top);
		rounds(commands).iter().any(|round| round.0 == wanted)
	};
	for look in [Look::Harpia, Look::Minimal, Look::Flat] {
		let mut maker = maker(ThemeKind::Nord);
		let commands = draw(&mut maker, (760, 1, look), None);
		for span in at.cards {
			assert_eq!(card(&commands, span), look == Look::Harpia, "{look:?}");
		}
	}
}

#[test]
fn the_page_doubles_exactly_at_twice_the_scale() {
	let mut maker = maker(ThemeKind::Nord);
	let once = rounds(&draw(&mut maker, (760, 1, Look::Minimal), None));
	let twice = rounds(&draw(&mut maker, (760, 2, Look::Minimal), None));
	let at = |scale| places(760 * scale, scale).slots;
	for ((x, y, w, h), (x2, y2, w2, h2)) in at(1).into_iter().zip(at(2)) {
		assert_eq!((x * 2, y * 2, w * 2, h * 2), (x2, y2, w2, h2));
	}
	assert_eq!(once.len(), twice.len(), "the same shapes");
	for (one, two) in once.iter().zip(&twice) {
		assert_eq!(one.2, two.2, "in the same colors");
	}
}

#[test]
fn refreshing_for_another_size_makes_pictures_of_that_size() {
	let mut maker = maker(ThemeKind::Nord);
	for (width, scale) in [(760, 1), (760, 2), (375, 3), (320, 1)] {
		let at = places(width * scale, scale);
		maker.refresh(&at, scale);
		let pictures = maker.pictures.as_ref().unwrap();
		let size = |rect: Rect| (rect.2, rect.3);
		assert_eq!(
			(pictures.shade.width, pictures.shade.height),
			size(at.shade)
		);
		assert_eq!((pictures.hue.width, pictures.hue.height), size(at.hue));
	}
}

#[test]
fn the_squares_corners_are_white_the_hue_and_black() {
	let mut maker = maker(ThemeKind::Nord);
	assert!(maker.write("#ff0000"));
	let at = places(760, 1);
	maker.refresh(&at, 1);
	let shade = &maker.pictures.as_ref().unwrap().shade;
	let (w, h) = (shade.width, shade.height);
	// Halfway down the sides the corners are not cut.
	let pixel = |x: usize, y: usize| shade.pixels[y * w + x];
	assert_eq!(pixel(w / 2, 0) >> 24, 255);
	let [r, g, b] = [16, 8, 0].map(|shift| pixel(w - 1, h / 2) >> shift & 0xff);
	assert!((126..=129).contains(&r) && g == 0 && b == 0, "{r} {g} {b}");
	assert_eq!(pixel(w / 2, h - 1) & 0xffffff, 0, "black along the bottom");
	assert_eq!(pixel(0, 0) >> 24, 0, "the corner is cut");
	let left = pixel(0, h / 2);
	assert_eq!(left & 0xff, left >> 16 & 0xff, "gray down the left side");
}

#[test]
fn the_colors_drawn_are_the_themes_own_until_one_is_picked() {
	for kind in [ThemeKind::Arara, ThemeKind::AraraLight, ThemeKind::Cocoa] {
		let mut maker = maker(kind);
		let commands = harpia(&mut maker);
		let at = places(760, 1);
		let wanted = Colors::of(&Theme::from_kind(kind)).0;
		for (slot, color) in wanted.into_iter().enumerate() {
			let drawn = around(&commands, &at, slot, 0).map(|(_, color)| color);
			assert_eq!(drawn, Some(color), "{kind:?} {}", SLOTS[slot].1);
		}
	}
}
