//! Tests of what frames a Settings page in Harpia: the list across a
//! phone's top, the main action at the foot, and the chosen theme's colors.
use super::{
	settings_hit::SettingsPage,
	settings_minimal::{footer, swatches},
	settings_nav::ITEMS,
	settings_pen_tests::{STYLE, record_in, texts},
	settings_rows_tests::editor,
	settings_shape::{Shape, compose_top},
	settings_view::{compose_layout_settings, compose_main_settings},
};
use crate::{
	render::{
		glyphs::FontSet,
		harpia::hairline,
		painter::{ButtonStyle, Painter},
		scene::{Command, Rect, Scene},
	},
	theme::{Theme, ThemeKind},
	ui::{
		bevel::Look,
		chrome_colors::{ChromeColors, chrome_colors},
		contrast::{TEXT, UI, luminance, ratio},
		harpia::{engraved, ink},
	},
};

const PHONE: (usize, usize) = (390, 780);
const AWAY: (f64, f64) = (-1.0, -1.0);
const TOP: Shape = Shape::Top {
	inset: (0, 0),
	sides: (0, 0),
};

fn themes() -> Vec<Theme> {
	let mut kinds = vec![ThemeKind::Arara];
	while kinds.last().unwrap().next() != ThemeKind::Arara {
		kinds.push(kinds.last().unwrap().next());
	}
	kinds.into_iter().map(Theme::from_kind).collect()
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

/// The list across the top with `page` open and the pointer at `cursor`.
fn head(theme: &Theme, page: SettingsPage, cursor: (f64, f64), scale: usize) -> Vec<Command> {
	let colors = ChromeColors {
		look: Look::Harpia,
		..chrome_colors(theme)
	};
	record_in(PHONE, scale, |pen, p, _| {
		pen.color = theme.fg;
		let drawn = (&colors, theme.fg, style(theme, scale));
		compose_top(pen, p, TOP, (page, cursor), drawn);
	})
}

fn paint(commands: &[Command], (width, height): (usize, usize), ground: u32) -> Vec<u32> {
	let mut scene = Scene::new(width, height);
	scene.commands = commands.to_vec();
	let mut pixels = vec![ground; width * height];
	let font = crate::fonts::Font::from_bytes(crate::fonts::BUNDLED, 0).unwrap();
	let mut fonts = FontSet::new(font, Vec::new());
	scene.replay(&mut Painter::new(&mut pixels, width, height), &mut fonts);
	pixels.into_iter().map(|pixel| pixel & 0xff_ffff).collect()
}

fn without_text(commands: &[Command]) -> Vec<Command> {
	let text = |command: &&Command| !matches!(command, Command::Text { .. });
	commands.iter().filter(text).cloned().collect()
}

fn color_of(commands: &[Command], label: &str) -> u32 {
	let found = commands.iter().find_map(|command| match command {
		Command::Text { text, color, .. } if text == label => Some(*color),
		_ => None,
	});
	found.unwrap_or_else(|| panic!("{label} is not drawn"))
}

/// The color a page's `name` is drawn in, cut short or not.
fn label(commands: &[Command], name: &str) -> u32 {
	let drawn = texts(commands);
	let starts = |text: &str| name.starts_with(text.trim_end_matches('…'));
	let found = drawn.iter().find(|(text, _)| starts(text));
	color_of(
		commands,
		&found.unwrap_or_else(|| panic!("{name} is not drawn")).0,
	)
}

fn center((x, y, w, h): Rect) -> (usize, usize) {
	(x + w / 2, y + h / 2)
}

#[test]
fn the_list_on_top_is_engraved_where_the_page_begins() {
	let theme = Theme::from_kind(ThemeKind::Arara);
	for scale in [1, 2, 3] {
		let size = (PHONE.0 * scale, PHONE.1 * scale);
		let bottom = TOP.page(size, scale).1;
		let commands = head(&theme, SettingsPage::Main, AWAY, scale);
		let pixels = paint(&without_text(&commands), size, theme.bg);
		let at = |y: usize| pixels[y * size.0 + size.0 / 2];
		let bar = chrome_colors(&theme).chrome;
		let (cut, light) = engraved(bar);
		assert_eq!(at(bottom - 1), light, "at {scale}x");
		assert_eq!(at(bottom - 1 - hairline(scale)), cut, "at {scale}x");
		assert_eq!(at(bottom), theme.bg, "the page is left alone");
		assert_eq!(at(0), bar);
	}
}

#[test]
fn the_open_page_is_a_plate_and_its_name_is_in_full_strength() {
	let theme = Theme::from_kind(ThemeKind::Arara);
	for (open, &(page, name)) in ITEMS.iter().enumerate() {
		let commands = head(&theme, page, AWAY, 1);
		let pixels = paint(&without_text(&commands), PHONE, theme.bg);
		let bar = chrome_colors(&theme).chrome;
		for index in 0..ITEMS.len() {
			let (x, y) = center(TOP.item(index, PHONE.0, 1));
			let raised = luminance(pixels[y * PHONE.0 + x]) > luminance(bar);
			assert_eq!(raised, index == open, "{index} while {name} is open");
		}
		let shown = |index: usize| label(&commands, ITEMS[index % ITEMS.len()].1);
		assert_eq!(shown(open), theme.fg, "{name}");
		assert_ne!(shown(open + 1), theme.fg, "beside {name}");
	}
}

#[test]
fn a_page_under_the_finger_shows_unless_it_is_open() {
	let theme = Theme::from_kind(ThemeKind::Arara);
	let (x, y) = center(TOP.item(2, PHONE.0, 1));
	let over = (x as f64, y as f64);
	let plain = head(&theme, SettingsPage::Main, AWAY, 1);
	let lit = head(&theme, SettingsPage::Main, over, 1);
	assert_ne!(format!("{plain:?}"), format!("{lit:?}"));
	let open = head(&theme, ITEMS[2].0, AWAY, 1);
	let open_lit = head(&theme, ITEMS[2].0, over, 1);
	assert_eq!(format!("{open:?}"), format!("{open_lit:?}"));
}

#[test]
fn every_page_is_named_in_the_middle_of_its_item() {
	let theme = Theme::from_kind(ThemeKind::Arara);
	for scale in [1, 2, 3] {
		let commands = head(&theme, SettingsPage::Main, AWAY, scale);
		let drawn = texts(&commands);
		record_in(PHONE, scale, |pen, _, _| {
			for (index, (_, name)) in ITEMS.iter().enumerate() {
				let (x, y, w, h) = TOP.item(index, PHONE.0 * scale, scale);
				let shown = pen.fit(name, w - 8 * scale, 0.72);
				let label = drawn.iter().find(|(text, _)| *text == shown);
				let (_, at) = label.unwrap_or_else(|| panic!("{shown} at {scale}x"));
				let wide = pen.width(&shown, 0.72);
				let (left, right) = (at.0 - x, x + w - (at.0 + wide));
				assert!(left.abs_diff(right) <= 1, "{shown}: {left} | {right}");
				assert!((y..y + h).contains(&at.1), "{shown} at {scale}x");
			}
		});
	}
}

#[test]
fn every_page_can_still_be_reached_by_keyboard_and_by_touch() {
	let theme = Theme::from_kind(ThemeKind::Arara);
	for scale in [1, 3] {
		let commands = head(&theme, SettingsPage::Fonts, AWAY, scale);
		let focus: Vec<Rect> = commands
			.iter()
			.filter_map(|command| match *command {
				Command::Focusable(rect) => Some(rect),
				_ => None,
			})
			.collect();
		for index in 0..ITEMS.len() {
			let item = TOP.item(index, PHONE.0 * scale, scale);
			assert!(focus.contains(&item), "{index} at {scale}x");
		}
		let done = TOP.done(PHONE.0 * scale, scale).unwrap();
		assert!(focus.contains(&done), "Done at {scale}x");
	}
}

#[test]
fn the_names_on_top_read_in_every_theme() {
	for theme in themes() {
		let commands = head(&theme, SettingsPage::Main, AWAY, 1);
		let pixels = paint(&without_text(&commands), PHONE, theme.bg);
		let page = ratio(theme.fg, theme.bg);
		for (index, &(_, name)) in ITEMS.iter().enumerate() {
			let (x, y) = center(TOP.item(index, PHONE.0, 1));
			let contrast = ratio(label(&commands, name), pixels[y * PHONE.0 + x]);
			let floor = UI.min(page * 0.6);
			assert!(
				contrast >= floor,
				"{} {name}: {contrast:.2}",
				theme.kind.name()
			);
		}
	}
}

/// The footer of a page of `theme` with its action at the right.
fn foot(theme: &Theme, status: &str, hovered: bool, scale: usize) -> (Vec<Command>, Rect) {
	let rect = (250 * scale, 720 * scale, 120 * scale, 36 * scale);
	let commands = record_in(PHONE, scale, |pen, p, _| {
		pen.color = theme.fg;
		footer(pen, p, rect, ("Save", status), style(theme, scale), hovered);
	});
	(commands, rect)
}

#[test]
fn save_is_lit_steel_that_reads_in_every_theme() {
	for theme in themes() {
		for hovered in [false, true] {
			let (commands, rect) = foot(&theme, "", hovered, 1);
			let pixels = paint(&without_text(&commands), PHONE, theme.bg);
			let color = color_of(&commands, "Save");
			assert_eq!(color, ink(theme.bg, theme.fg), "{}", theme.kind.name());
			for y in [rect.1 + 6, rect.1 + 18, rect.1 + 30] {
				let face = pixels[y * PHONE.0 + rect.0 + 20];
				let contrast = ratio(color, face);
				assert!(contrast >= TEXT, "{}: {contrast:.2}", theme.kind.name());
				assert!(ratio(face, theme.bg) >= UI, "{}", theme.kind.name());
			}
		}
	}
}

#[test]
fn save_keeps_its_place_and_can_be_focused() {
	let theme = Theme::from_kind(ThemeKind::Arara);
	for scale in [1, 2, 3] {
		let (commands, rect) = foot(&theme, "Saved", false, scale);
		let focus = commands.iter().filter(|command| match command {
			Command::Focusable(at) => *at == rect,
			_ => false,
		});
		assert_eq!(focus.count(), 1, "at {scale}x");
		let size = (PHONE.0 * scale, PHONE.1 * scale);
		let pixels = paint(&without_text(&commands), size, theme.bg);
		let outside = |x: usize, y: usize| pixels[y * size.0 + x] == theme.bg;
		let (x, y, w, h) = rect;
		assert!(outside(x - 1, y + h / 2) && outside(x + w, y + h / 2));
		assert!(outside(x + w / 2, y - 1) && outside(x + w / 2, y + h));
		assert!(!outside(x + w / 2, y + h / 2));
	}
}

#[test]
fn what_the_footer_says_stops_before_save() {
	let theme = Theme::from_kind(ThemeKind::Arara);
	let long = "Could not write the file: the disk it is on is full or read-only";
	for scale in [1, 2, 3] {
		let (commands, rect) = foot(&theme, long, false, scale);
		let drawn = texts(&commands);
		let (text, at) = drawn.iter().find(|(text, _)| text != "Save").unwrap();
		assert!(text.ends_with('…'), "{text}");
		record_in(PHONE, scale, |pen, _, _| {
			let end = at.0 + pen.width(text, 0.68);
			assert!(end <= rect.0, "{text} ends at {end} at {scale}x");
		});
	}
}

/// The round dots a page draws, `size` logical pixels across.
fn dots(commands: &[Command], size: usize) -> Vec<(Rect, u32)> {
	let dot = |command: &Command| match *command {
		Command::RoundRect(rect, radius, color)
			if (rect.2, rect.3) == (size, size) && radius == size / 2 =>
		{
			Some((rect, color))
		}
		_ => None,
	};
	commands.iter().filter_map(dot).collect()
}

#[test]
fn the_eight_colors_are_evenly_spaced_dots_from_where_they_are_asked_for() {
	let model = editor();
	for scale in [1, 2, 3] {
		for size in [12, 16] {
			let start = (100 * scale, 60 * scale);
			let commands = record_in((900, 600), scale, |_, p, _| {
				swatches(p, &model, start, (size, scale));
			});
			let drawn = dots(&commands, size * scale);
			assert_eq!(drawn.len(), 8);
			assert_eq!((drawn[0].0.0, drawn[0].0.1), start);
			for pair in drawn.windows(2) {
				assert_eq!(pair[1].0.0 - pair[0].0.0, (size + 7) * scale);
				assert_eq!(pair[1].0.1, pair[0].0.1);
			}
			let colors: Vec<u32> = drawn.into_iter().map(|(_, color)| color).collect();
			assert_eq!(colors, Theme::from_kind(model.theme).palette);
		}
	}
}

fn appearance(width: usize, kind: ThemeKind) -> Vec<Command> {
	let mut model = editor();
	model.theme = kind;
	record_in((width, 640), 1, |pen, p, _| {
		let look = ButtonStyle {
			look: Look::Harpia,
			..STYLE
		};
		compose_main_settings(&model, look, p, pen);
	})
}

#[test]
fn appearance_shows_the_colors_of_the_theme_being_picked() {
	for kind in [ThemeKind::Arara, ThemeKind::Nord, ThemeKind::AraraLight] {
		let commands = appearance(760, kind);
		let palette = Theme::from_kind(kind).palette;
		let colors: Vec<u32> = commands
			.iter()
			.filter_map(|command| match *command {
				Command::RoundRect((_, _, w, h), radius, color) if w == h && radius == w / 2 => Some(color),
				_ => None,
			})
			.collect();
		let shown = colors.windows(8).any(|eight| eight == palette);
		assert!(shown, "{}: {colors:06x?}", kind.name());
	}
}

#[test]
fn the_colors_leave_the_themes_name_its_room() {
	for width in [360, 390, 492, 760, 900] {
		let commands = appearance(width, ThemeKind::CatppuccinMacchiato);
		let names = texts(&commands);
		let name = names
			.iter()
			.find(|(text, _)| text.starts_with("Catppuccin"));
		let (text, (x, y)) = name.expect("the theme's name");
		let mut end = 0;
		record_in((width, 640), 1, |pen, _, _| {
			end = x + pen.width(text, 0.86);
		});
		for command in &commands {
			let Command::RoundRect((left, top, w, h), radius, _) = *command else {
				continue;
			};
			let dot = w == h && radius == w / 2 && (y - 12..y + 24).contains(&top);
			assert!(
				!dot || left >= end || left < *x,
				"{text} meets a dot, {width} wide"
			);
		}
	}
}

#[test]
fn the_author_is_named_on_the_card_at_every_width() {
	for width in [360, 390, 492, 760, 900] {
		for kind in [
			ThemeKind::Arara,
			ThemeKind::Dracula,
			ThemeKind::RosePineMoon,
		] {
			let commands = appearance(width, kind);
			let names = texts(&commands);
			let credit = names.iter().find(|(text, _)| text.starts_with("by "));
			let (text, (x, _)) = credit.expect("the credit");
			record_in((width, 640), 1, |pen, _, _| {
				// The smallest size a page writes in: it can only be wider.
				let end = x + pen.width(text, 0.6);
				assert!(end <= width - 12, "{text} ends at {end}, {width} wide");
			});
		}
	}
}

#[test]
fn the_older_looks_still_draw_their_own_pages() {
	for look in [Look::Flat, Look::Bevel, Look::Minimal] {
		let mut model = editor();
		model.preferences.chrome_style = look;
		let draw = |look| {
			record_in((760, 640), 1, |pen, p, style| {
				let style = ButtonStyle { look, ..style };
				compose_main_settings(&model, style, p, pen);
				compose_layout_settings(&model, style, p, pen);
			})
		};
		let (own, steel) = (draw(look), draw(Look::Harpia));
		assert_ne!(format!("{own:?}"), format!("{steel:?}"), "{look:?}");
		let card = |command: &Command| match *command {
			Command::RoundRect((x, _, w, h), ..) => (x, w) == (12, 760 - 24) && h > 200,
			_ => false,
		};
		let cards = own.iter().filter(|command| card(command)).count();
		assert!(
			cards <= if look == Look::Minimal { 2 } else { 0 },
			"{look:?}"
		);
	}
}
