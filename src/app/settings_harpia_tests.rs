//! Tests of Settings as Harpia draws it: cards under the rows, controls that
//! stay in their rows, and pages whose clicks, focus and text hold at every
//! width a window or a phone gives them.
use super::{card, card_ground, cards, key, muted, primary, segmented, stepper};
use crate::{
	app::{
		settings_diagnostics::{compose_diagnostics, page_colors},
		settings_diagnostics_tests::{busy, sample},
		settings_focus::focus_order,
		settings_hit::{SettingsPage, SettingsTarget, settings_target},
		settings_pen::segment_rect,
		settings_pen_tests::{STYLE, record, record_in, texts},
		settings_rows_tests::editor,
		settings_view::{
			CHROME_STYLE_ROW, PADDING_ROW, PANE_ROWS, ROW_HEIGHT, SHORTCUT_ROWS, compose_layout_settings,
			compose_main_settings, compose_shortcuts,
		},
	},
	gpu::quads_chrome_tests::assert_draws_like_software,
	render::{
		glyphs::FontSet,
		painter::{ButtonStyle, Painter},
		scene::{Command, Rect, Scene},
	},
	theme::{Theme, ThemeKind},
	ui::{
		bevel::Look,
		contrast::{TEXT, ratio},
		diagnostics::{Drawing, Reason},
		diagnostics_page::Section,
		harpia::{Lift, groove, ink, lit, plate},
	},
};

const STEEL: ButtonStyle = ButtonStyle {
	look: Look::Harpia,
	..STYLE
};
const FG: u32 = 0xeeeeee;
/// Phones held upright, the smallest window's page and a wide one.
const WIDTHS: [usize; 5] = [360, 390, 430, 492, 900];
const HEIGHT: usize = 640;

/// Where the commands that draw a surface or a line draw it.
fn shapes(commands: &[Command]) -> Vec<Rect> {
	let shape = |command: &Command| match *command {
		Command::Rect(rect, _) | Command::RoundRect(rect, ..) => Some(rect),
		_ => None,
	};
	commands.iter().filter_map(shape).collect()
}

fn focusable(commands: &[Command]) -> Vec<Rect> {
	let focus = |command: &Command| match *command {
		Command::Focusable(rect) => Some(rect),
		_ => None,
	};
	commands.iter().filter_map(focus).collect()
}

fn within((x, y, w, h): Rect, (rx, ry, rw, rh): Rect) -> bool {
	x >= rx && y >= ry && x + w <= rx + rw && y + h <= ry + rh
}

/// The color of the text `label`, wherever it is written.
fn color_of(commands: &[Command], label: &str) -> u32 {
	let found = commands.iter().find_map(|command| match command {
		Command::Text { text, color, .. } if text == label => Some(*color),
		_ => None,
	});
	found.unwrap_or_else(|| panic!("{label} is not drawn"))
}

/// The pixels of a page `size` large that `commands` paint over its ground.
fn paint(commands: Vec<Command>, size: (usize, usize)) -> Vec<u32> {
	let mut scene = Scene::new(size.0, size.1);
	scene.commands = commands;
	let mut pixels = vec![STEEL.background; size.0 * size.1];
	let font = crate::fonts::Font::from_bytes(crate::fonts::BUNDLED, 0).unwrap();
	let mut fonts = FontSet::new(font, Vec::new());
	scene.replay(&mut Painter::new(&mut pixels, size.0, size.1), &mut fonts);
	pixels
}

/// The pages of rows, each as `look` draws it on a page `width` wide.
fn pages(look: Look, width: usize, scale: usize) -> Vec<(SettingsPage, Vec<Command>)> {
	let away = |_: usize, _: usize, _: usize, _: usize| false;
	let list = [
		SettingsPage::Main,
		SettingsPage::Layout,
		SettingsPage::Shortcuts,
		SettingsPage::Panes,
	];
	let mut model = editor();
	model.preferences.chrome_style = look;
	let draw = |page| {
		record_in((width, HEIGHT), scale, |pen, p, mut style| {
			style.look = look;
			let hint = "Click a binding, then press the new key chord. Esc cancels.";
			match page {
				SettingsPage::Main => compose_main_settings(&model, style, p, pen),
				SettingsPage::Layout => compose_layout_settings(&model, style, p, pen),
				SettingsPage::Shortcuts => {
					let rows = ("Keyboard shortcuts", hint, &SHORTCUT_ROWS[..]);
					compose_shortcuts(&model, rows, style, p, pen, &away);
				}
				_ => {
					let rows = ("Pane shortcuts", hint, &PANE_ROWS[..]);
					compose_shortcuts(&model, rows, style, p, pen, &away);
				}
			}
		})
	};
	list.into_iter().map(|page| (page, draw(page))).collect()
}

/// What each control of `page` does, in Tab order, clicked at its center.
fn controls(
	(page, commands): (SettingsPage, Vec<Command>),
	size: (usize, usize),
	scale: usize,
) -> Vec<Option<SettingsTarget>> {
	let mut scene = Scene::new(size.0, size.1);
	scene.commands = commands;
	let at = |point| settings_target(point, size, scale, page);
	focus_order(&scene, 0, |point| at(point).is_some())
		.into_iter()
		.map(|(x, y, w, h)| at((x + w / 2, y + h / 2)))
		.collect()
}

#[test]
fn every_page_reaches_the_same_controls_as_in_the_flat_look() {
	for width in WIDTHS {
		for scale in [1, 2, 3] {
			let size = (width * scale, HEIGHT * scale);
			let steel = pages(Look::Harpia, width, scale);
			let flat = pages(Look::Flat, width, scale);
			for (steel, flat) in steel.into_iter().zip(flat) {
				let page = steel.0;
				let (steel, flat) = (controls(steel, size, scale), controls(flat, size, scale));
				assert!(steel.len() >= 5, "{page:?}: {steel:?}");
				assert_eq!(steel, flat, "{page:?} {width} wide at {scale}x");
			}
		}
	}
}

#[test]
fn nothing_written_on_a_page_runs_into_anything_else_or_off_it() {
	for width in WIDTHS {
		for scale in [1, 2] {
			for (page, commands) in pages(Look::Harpia, width, scale) {
				let mut boxes: Vec<(String, Rect)> = Vec::new();
				record_in((width, HEIGHT), scale, |pen, _, _| {
					for command in &commands {
						let Command::Text { at, text, px, .. } = command else {
							continue;
						};
						let advance = |c| pen.fonts.advance(c, *px);
						let wide = text.chars().map(advance).sum();
						// Letters without descenders, which may reach the next line.
						boxes.push((text.clone(), (at.0, at.1, wide, 11 * scale)));
					}
				});
				for (index, (text, rect)) in boxes.iter().enumerate() {
					let place = format!("{text:?} on {page:?}, {width} wide at {scale}x");
					assert!(rect.0 + rect.2 <= (width - 12) * scale, "{place}");
					for (other, (x, y, w, h)) in &boxes[index + 1..] {
						let across = rect.0 < x + w && *x < rect.0 + rect.2;
						let down = rect.1 < y + h && *y < rect.1 + rect.3;
						assert!(!(across && down), "{place} runs into {other:?}");
					}
				}
			}
		}
	}
}

#[test]
fn every_row_lies_on_a_card_and_no_two_cards_touch() {
	for width in WIDTHS {
		for (page, commands) in pages(Look::Harpia, width, 1) {
			// A card starts at the page's side and is as wide as the page allows.
			let mut spans: Vec<(usize, usize)> = shapes(&commands)
				.into_iter()
				.filter(|&(x, _, w, h)| (x, w) == (12, width - 24) && h > 40)
				.map(|(_, y, _, h)| (y, y + h))
				.collect();
			spans.dedup();
			assert!(!spans.is_empty(), "{page:?}");
			for pair in spans.windows(2) {
				assert!(pair[1].0 >= pair[0].1 + 4, "{page:?}: {spans:?}");
			}
			for (_, y, _, h) in focusable(&commands) {
				let on = |&(top, end): &(usize, usize)| y + 4 >= top && y + h <= end + 8;
				assert!(spans.iter().any(on), "{page:?} row {y}: {spans:?}");
			}
			let last = spans.last().unwrap().1;
			assert!(last <= HEIGHT - 52, "{page:?} clears the footer");
		}
	}
}

#[test]
fn other_looks_get_no_cards_and_keep_their_style() {
	for look in [Look::Flat, Look::Bevel, Look::Minimal] {
		let commands = record(1, |_, p, style| {
			let style = ButtonStyle { look, ..style };
			let back = cards(p, style, &[(100, 200, &[150])]);
			assert_eq!((back.background, back.look), (style.background, look));
		});
		assert!(commands.is_empty(), "{look:?}");
	}
}

#[test]
fn what_lies_on_a_card_is_drawn_for_its_color() {
	let commands = record(2, |_, p, style| {
		let style = ButtonStyle {
			look: Look::Harpia,
			..style
		};
		let back = cards(p, style, &[(100, 200, &[150]), (210, 300, &[])]);
		assert_eq!(back.background, card_ground(style.background));
		assert_eq!((back.scale, back.border), (style.scale, style.border));
	});
	let (first, second) = ((24, 200, 1752, 200), (24, 420, 1752, 180));
	let shapes = shapes(&commands);
	assert!(
		shapes.contains(&first) && shapes.contains(&second),
		"{shapes:?}"
	);
	assert!(
		shapes
			.iter()
			.all(|&s| within(s, first) || within(s, second))
	);
}

#[test]
fn a_cards_rules_are_engraved_inside_its_sides() {
	for s in [1, 2, 3] {
		let commands = record(s, |_, p, style| {
			let width = p.width - 24 * s;
			card(p, (style.background, s), (100, 200, width), &[140, 170]);
		});
		let line = s.div_ceil(2);
		let shapes = shapes(&commands);
		for rule in [140, 170] {
			let cut = (24 * s, rule * s, (900 - 48) * s, line);
			let light = (cut.0, cut.1 + line, cut.2, line);
			assert!(shapes.contains(&cut) && shapes.contains(&light), "at {s}x");
		}
	}
}

#[test]
fn a_card_whose_end_comes_before_its_top_is_empty() {
	let commands = record(1, |_, p, style| {
		card(p, (style.background, 1), (200, 100, 876), &[]);
	});
	assert!(shapes(&commands).iter().all(|&(_, _, _, h)| h <= 1));
}

#[test]
fn quiet_text_reads_on_a_card_and_its_wells_in_every_theme() {
	let mut kind = ThemeKind::Arara;
	loop {
		let theme = Theme::from_kind(kind);
		let background = card_ground(theme.bg);
		let color = muted(
			ButtonStyle {
				background,
				..STEEL
			},
			theme.fg,
		);
		let well = groove(background);
		let best = ratio(theme.fg, well.bottom).min(TEXT);
		for ground in [well.top, well.bottom] {
			let contrast = ratio(color, ground);
			assert!(contrast >= best - 0.05, "{}: {contrast:.2}", kind.name());
		}
		kind = kind.next();
		if kind == ThemeKind::Arara {
			break;
		}
	}
}

#[test]
fn a_key_is_as_wide_as_its_label_and_a_click_answers_beside_it_too() {
	let room = (600, 276);
	for (label, least) in [("⌘D", 44), ("Ctrl+Shift+Page Down", 120)] {
		let commands = record(1, |pen, p, _| {
			key(pen, p, STEEL, (200, room), (label, false, false));
		});
		assert_eq!(focusable(&commands), [(600, 200, 276, ROW_HEIGHT)]);
		let cap = shapes(&commands)[0];
		assert!(cap.2 >= least && cap.2 < 276, "{label}: {cap:?}");
		assert_eq!(
			(cap.0 + cap.2, cap.1, cap.3),
			(876, 206, 28),
			"at the right"
		);
		assert_eq!(texts(&commands)[0].0, label);
	}
}

#[test]
fn a_binding_too_long_for_its_room_is_cut() {
	let label = "Ctrl+Alt+Shift+Super+Page Down";
	let commands = record(1, |pen, p, _| {
		key(pen, p, STEEL, (200, (600, 120)), (label, false, false));
		let drawn = texts(&p.commands)[0].clone();
		assert!(drawn.0.ends_with('…'), "{drawn:?}");
		assert!(drawn.1.0 + pen.width(&drawn.0, 0.74) <= 720);
	});
	assert!(
		shapes(&commands)
			.iter()
			.all(|&s| within(s, (600, 206, 120, 28)))
	);
}

#[test]
fn a_recording_key_is_lit_and_a_pointed_at_one_rises() {
	let look = |recording, hovered| {
		let commands = record(1, |pen, p, _| {
			key(
				pen,
				p,
				STEEL,
				(200, (600, 276)),
				("Keys", recording, hovered),
			);
		});
		let color = color_of(&commands, "Keys");
		let cap = shapes(&commands)[0];
		let pixels = paint(commands, (900, 600));
		(
			color,
			pixels[(cap.1 + 5) * 900 + cap.0 + cap.2 / 2] & 0xff_ffff,
		)
	};
	let (rest, over, recording) = (look(false, false), look(false, true), look(true, false));
	assert_eq!((rest.0, over.0), (FG, FG));
	assert_ne!(rest.1, over.1);
	assert_eq!(recording.0, ink(STEEL.background, FG));
	assert!(ratio(recording.0, recording.1) >= TEXT, "{recording:x?}");
}

#[test]
fn a_stepper_keeps_its_two_ends_where_clicks_land() {
	for s in [1, 2, 3] {
		let commands = record(s, |pen, p, style| {
			let style = ButtonStyle {
				look: Look::Harpia,
				..style
			};
			stepper(pen, p, style, (200, 676 * s, 876 * s), "35%");
		});
		let track = (676 * s, 205 * s, 200 * s, 30 * s);
		assert!(shapes(&commands).iter().all(|&shape| within(shape, track)));
		let ends = focusable(&commands);
		assert_eq!(ends.len(), 2, "{ends:?}");
		for (end, sign) in ends.iter().zip(["−", "+"]) {
			assert_eq!((end.1, end.3), (200 * s, ROW_HEIGHT * s));
			let at = texts(&commands).into_iter().find(|(text, _)| text == sign);
			let x = at.unwrap().1.0;
			assert!((end.0..end.0 + end.2).contains(&x), "{sign} at {s}x");
		}
		let value = texts(&commands).into_iter().find(|(text, _)| text == "35%");
		let x = value.unwrap().1.0;
		assert!(x > ends[0].0 + ends[0].2 && x < ends[1].0, "between them");
	}
}

#[test]
fn a_stepper_on_a_page_steps_from_the_plates_it_draws() {
	for width in WIDTHS {
		for scale in [1, 2] {
			let commands = record_in((width, HEIGHT), scale, |pen, p, style| {
				let style = ButtonStyle {
					look: Look::Harpia,
					..style
				};
				pen.stepper(p, style, PADDING_ROW, "8 px");
			});
			let targets: Vec<_> = focusable(&commands)
				.into_iter()
				.map(|(x, y, w, h)| {
					let size = (width * scale, HEIGHT * scale);
					settings_target((x + w / 2, y + h / 2), size, scale, SettingsPage::Layout)
				})
				.collect();
			assert_eq!(targets.len(), 2);
			assert!(targets[0].is_some() && targets[1].is_some(), "{targets:?}");
			assert_ne!(targets[0], targets[1], "{width} wide");
		}
	}
}

#[test]
fn a_choice_writes_the_chosen_name_in_full_and_the_rest_quietly() {
	let track = (600, 200, 234, 28);
	let parts = [0, 1, 2].map(|index| segment_rect(900, CHROME_STYLE_ROW, 1, index, 3));
	let names = ["One", "Two", "Three"];
	for chosen in 0..3 {
		let commands = record(1, |pen, p, _| {
			segmented(pen, p, STEEL, (track, &parts), (&names, chosen, 0.74));
		});
		assert_eq!(focusable(&commands), parts);
		for (index, name) in names.into_iter().enumerate() {
			let want = if index == chosen {
				FG
			} else {
				muted(STEEL, FG)
			};
			assert_eq!(color_of(&commands, name), want, "{name} of {chosen}");
		}
	}
	let none = record(1, |pen, p, _| {
		segmented(pen, p, STEEL, (track, &parts), (&names, 9, 0.74));
	});
	let quiet = muted(STEEL, FG);
	assert!(names.iter().all(|name| color_of(&none, name) == quiet));
}

#[test]
fn the_main_action_is_lit_steel_with_its_name_cut_out() {
	let rect = (700, 540, 120, 36);
	for hovered in [false, true] {
		let commands = record(1, |pen, p, style| {
			primary(pen, p, rect, style.background, "Save", hovered);
		});
		assert_eq!(focusable(&commands), [rect]);
		assert!(shapes(&commands).iter().all(|&shape| within(shape, rect)));
		let color = color_of(&commands, "Save");
		assert_eq!(color, ink(STYLE.background, FG));
		let steel = lit(STYLE.background, FG, hovered);
		assert!(ratio(color, steel.bottom) >= TEXT);
	}
}

#[test]
fn a_card_is_the_low_plate_of_its_page() {
	for page in [0x0E1217, 0xF3F5F7, 0x24170B, 0x000000, 0xFFFFFF] {
		let relief = plate(page, Lift::Low);
		let channel = |color: u32, shift: u32| color >> shift & 0xff;
		for shift in [16, 8, 0] {
			let ground = channel(card_ground(page), shift);
			let ends = [relief.top, relief.bottom].map(|end| channel(end, shift));
			let (low, high) = (ends[0].min(ends[1]), ends[0].max(ends[1]));
			assert!((low..=high).contains(&ground), "{page:06x}");
		}
	}
}

#[test]
fn diagnostics_puts_its_tables_on_cards_and_its_text_inside_them() {
	let theme = Theme::from_kind(ThemeKind::Arara);
	for section in [Section::Graphics, Section::Processes, Section::Fonts] {
		for width in [390, 492, 900] {
			let data = busy(Drawing::Software(Reason::Asked), 0);
			let commands = record_in((width, 700), 1, |pen, p, _| {
				let away = |_: usize, _: usize, _: usize, _: usize| false;
				let style = ButtonStyle {
					background: theme.bg,
					..STEEL
				};
				let colors = page_colors(&theme, style);
				compose_diagnostics(&data, section, "", &colors, style, p, pen, &away);
			});
			let tables: Vec<Rect> = shapes(&commands)
				.into_iter()
				.filter(|&(x, _, w, h)| (x, w) == (12, width - 24) && h > 30)
				.collect();
			assert!(!tables.is_empty(), "{section:?}");
			// Every line of text is wholly on a card or wholly off it.
			for (text, (_, y)) in texts(&commands) {
				for &(_, top, _, h) in &tables {
					let (starts, ends) = (y + 2 >= top, y + 13 <= top + h);
					let off = y + 13 <= top || y >= top + h - 4;
					assert!((starts && ends) || off, "{text:?} on {section:?}");
				}
			}
		}
	}
}

#[test]
fn a_table_with_nothing_in_it_gets_no_card() {
	let theme = Theme::from_kind(ThemeKind::Arara);
	for section in [Section::Processes, Section::Fonts] {
		let data = sample(Drawing::Gpu, 0);
		let commands = record(1, |pen, p, _| {
			let away = |_: usize, _: usize, _: usize, _: usize| false;
			let colors = page_colors(&theme, STEEL);
			compose_diagnostics(&data, section, "", &colors, STEEL, p, pen, &away);
		});
		let wide = |&(_, _, w, h): &Rect| w == 900 - 24 && h > 1;
		assert!(!shapes(&commands).iter().any(wide), "{section:?}");
	}
}

#[test]
fn the_logs_intro_ends_inside_a_phones_page() {
	let theme = Theme::from_kind(ThemeKind::Arara);
	for (width, scale) in [(360, 2), (390, 3), (900, 1)] {
		let data = sample(Drawing::Gpu, 3);
		record_in((width, 700), scale, |pen, p, style| {
			let away = |_: usize, _: usize, _: usize, _: usize| false;
			let style = ButtonStyle {
				look: Look::Harpia,
				..style
			};
			let colors = page_colors(&theme, style);
			compose_diagnostics(&data, Section::Log, "", &colors, style, p, pen, &away);
			let lines = texts(&p.commands);
			let intro = lines.iter().find(|(text, _)| text.starts_with("Warnings"));
			let (text, (x, _)) = intro.expect("the intro");
			let end = x + pen.width(text, 13.0 / 18.0);
			assert!(end <= (width - 24) * scale, "{text:?} ends at {end}");
			assert_eq!(text.ends_with('…'), width < 900, "{text:?}");
		});
	}
}

#[test]
fn diagnostics_colors_read_on_cards_and_in_the_log_in_every_theme() {
	let mut kind = ThemeKind::Arara;
	loop {
		let theme = Theme::from_kind(kind);
		let style = ButtonStyle {
			background: theme.bg,
			..STEEL
		};
		let colors = page_colors(&theme, style);
		let best = ratio(theme.fg, theme.bg).min(TEXT);
		for ground in [card_ground(theme.bg), colors.well] {
			let contrast = ratio(colors.muted, ground);
			assert!(contrast >= best * 0.85, "{}: {contrast:.2}", kind.name());
		}
		let seen = [colors.well, colors.border].map(|color| ratio(color, theme.bg) > 1.03);
		assert!(seen.contains(&true), "{}: the log's box shows", kind.name());
		kind = kind.next();
		if kind == ThemeKind::Arara {
			break;
		}
	}
}

/// `commands` as a page of `theme` `size` logical pixels large.
fn page_scene(commands: Vec<Command>, size: (usize, usize), scale: usize) -> Scene {
	let mut scene = Scene::new(size.0 * scale, size.1 * scale);
	scene.fill(STEEL.background);
	scene.commands.extend(commands);
	scene
}

#[test]
fn every_page_draws_on_the_gpu_as_software_paints_it() {
	for (width, scale) in [(390, 2), (760, 1)] {
		for (page, commands) in pages(Look::Harpia, width, scale) {
			let scene = page_scene(commands, (width, HEIGHT), scale);
			let place = format!("{page:?}, {width} wide x{scale}");
			assert_draws_like_software(&scene, &place);
		}
	}
}

#[test]
fn diagnostics_draws_on_the_gpu_as_software_paints_it() {
	let colors = page_colors(&Theme::from_kind(ThemeKind::Arara), STEEL);
	let data = busy(Drawing::Software(Reason::Asked), 0);
	for section in Section::ALL {
		for width in [390, 760] {
			let commands = record_in((width, HEIGHT), 1, |pen, p, _| {
				let away = |_: usize, _: usize, _: usize, _: usize| false;
				compose_diagnostics(&data, section, "", &colors, STEEL, p, pen, &away);
			});
			let scene = page_scene(commands, (width, HEIGHT), 1);
			assert_draws_like_software(&scene, &format!("{section:?}, {width} wide"));
		}
	}
}

#[test]
fn every_control_on_a_page_can_be_pressed_all_over() {
	for width in WIDTHS {
		for scale in [1, 2] {
			let size = (width * scale, HEIGHT * scale);
			for (page, commands) in pages(Look::Harpia, width, scale) {
				for (x, y, w, h) in focusable(&commands) {
					let at = |point| settings_target(point, size, scale, page);
					let middle = at((x + w / 2, y + h / 2));
					let Some(middle) = middle else {
						// The box between the arrows only names the theme.
						assert_eq!(page, SettingsPage::Main, "({x}, {y}) {width} wide");
						continue;
					};
					let (right, low) = (x + w - 1 - scale, y + h - 1 - scale);
					for corner in [(x + scale, y + scale), (right, low)] {
						let place = format!("{page:?} {corner:?}, {width} wide x{scale}");
						assert_eq!(at(corner), Some(middle), "{place}");
					}
				}
			}
		}
	}
}

#[test]
fn each_page_leaves_its_ground_showing_around_the_cards() {
	for width in WIDTHS {
		for (page, commands) in pages(Look::Harpia, width, 1) {
			let pixels = paint(commands, (width, HEIGHT));
			for y in 0..HEIGHT {
				let edges = [pixels[y * width], pixels[y * width + width - 1]];
				let plain = edges.map(|pixel| pixel & 0xff_ffff) == [STEEL.background; 2];
				assert!(plain, "{page:?}, {width} wide: row {y} meets the edge");
			}
		}
	}
}
