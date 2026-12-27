//! Tests of the whole chrome in Harpia, as recorded scenes and as pixels,
//! in every built-in theme and at two scales: it stays in its regions, what
//! it says reads on what is really painted under it, and a repaint leaves
//! nothing of the frame before.
use super::{
	bevel_scene_tests::{chrome_scenes, finished_scenes},
	chrome,
	chrome_scene_tests::{assert_inside, fonts, info, texts, themes},
	harpia::hairline,
	header::{CLOSE_HOVER, Icon, body, draw_header, tab_surface},
	painter::{ButtonStyle, Painter},
	popover::draw_popover,
	scene::{Command, Rect, Scene},
	sidebar::draw_sidebar,
	status_bar::draw_status_bar,
	window_icons::WindowIcon,
};
use crate::{
	shell_integration::ShellIntegration,
	theme::{Theme, ThemeKind},
	ui::{
		bevel::Look,
		contrast::{TEXT, UI, luminance, ratio},
		harpia::{Finish, Lift, engraved, ink, plate},
		header::{HeaderInput, TabInfo, header},
		overlays::{Place, command_palette, search_box, search_buttons},
		search_controls::SearchControl,
		sidebar::{SidebarInput, SidebarState, SidebarTarget, sidebar},
		status_bar::{StatusInput, status_bar},
		tabs::{Marker, TabStripOptions, VerticalTabOptions, tab_layout_for_look, vertical_tab_layout},
	},
};

const AWAY: (f64, f64) = (-1.0, -1.0);

fn arara() -> Theme {
	Theme::from_kind(ThemeKind::Arara)
}

/// `scene` painted over `under`, without the alpha.
fn pixels(scene: &Scene, mut under: Vec<u32>) -> Vec<u32> {
	let mut painter = Painter::new(&mut under, scene.width, scene.height);
	scene.replay(&mut painter, &mut fonts());
	under.into_iter().map(|pixel| pixel & 0xff_ffff).collect()
}

fn fresh(scene: &Scene) -> Vec<u32> {
	pixels(scene, vec![0; scene.width * scene.height])
}

/// `scene` with its text and icons left out: what they are written on.
fn ground(scene: &Scene) -> Vec<u32> {
	let mut bare = Scene::new(scene.width, scene.height);
	bare.commands = scene
		.commands
		.iter()
		.filter(|command| !matches!(command, Command::Text { .. } | Command::Icon { .. }))
		.cloned()
		.collect();
	fresh(&bare)
}

/// The lowest contrast of `color` with the pixels of `ground` in `area`.
fn worst(color: u32, ground: &[u32], width: usize, (x, y, w, h): Rect) -> f64 {
	let rows = (y..y + h).step_by(2);
	rows
		.flat_map(|py| (x..x + w).step_by(3).map(move |px| py * width + px))
		.filter_map(|index| ground.get(index))
		.map(|&pixel| ratio(color, pixel))
		.fold(f64::MAX, f64::min)
}

/// The header with `tabs`, tab `active` open and the pointer at `cursor`.
fn strip(
	tabs: &[TabInfo],
	active: usize,
	scale: usize,
	cursor: (f64, f64),
	theme: &Theme,
) -> Scene {
	let width = 900 * scale;
	let options = TabStripOptions {
		left_reserve: 0,
		right_reserve: 0,
		scroll: 0,
		show_plus: true,
		show_settings: true,
		active_tab: active,
		compact_tabs: false,
	};
	let layout = tab_layout_for_look(width, tabs.len(), scale, options, Look::Harpia);
	let mut model = header(&HeaderInput {
		layout: &layout,
		tabs,
		count: tabs.len(),
		active,
		cursor,
		bounds: (0, 40 * scale),
		px: 13.0 * scale as f32,
		theme,
	});
	model.colors.wear(Look::Harpia);
	let mut scene = Scene::new(width, 40 * scale);
	draw_header(&mut scene, &mut fonts(), &model);
	scene
}

fn icons(scene: &Scene) -> Vec<((usize, usize), WindowIcon, u32)> {
	let icon = |command: &Command| match *command {
		Command::Icon {
			at, icon, color, ..
		} => Some((at, icon, color)),
		_ => None,
	};
	scene.commands.iter().filter_map(icon).collect()
}

fn text_color(scene: &Scene, label: &str) -> u32 {
	let found = scene.commands.iter().find_map(|command| match command {
		Command::Text { text, color, .. } if text == label => Some(*color),
		_ => None,
	});
	found.unwrap_or_else(|| panic!("{label} is not drawn"))
}

#[test]
fn every_piece_stays_in_its_damage_region_in_every_theme() {
	for theme in themes() {
		for scale in [1, 2] {
			for (what, scene, bounds) in chrome_scenes(&theme, scale, Look::Harpia) {
				let place = format!("{} {what} x{scale}", theme.kind.name());
				assert_inside(&scene, bounds, &place);
			}
		}
	}
}

/// Every built-in theme in every finish.
fn finished_themes() -> impl Iterator<Item = (Theme, Finish)> {
	let finished = |finish| themes().into_iter().map(move |theme| (theme, finish));
	Finish::ALL.into_iter().flat_map(finished)
}

#[test]
fn everything_written_reads_on_the_pixels_under_it_in_every_theme_and_finish() {
	for (theme, finish) in finished_themes() {
		let page = ratio(theme.fg, theme.bg);
		for (what, scene, _) in finished_scenes(&theme, 1, Look::Harpia, finish) {
			let ground = ground(&scene);
			for command in &scene.commands {
				let Command::Text {
					at, text, color, ..
				} = command
				else {
					continue;
				};
				let shown = !text.trim().is_empty() && at.0 < scene.width && at.1 < scene.height;
				if !shown {
					continue;
				}
				let area = (at.0 + 1, at.1 + 4, 6, 8);
				let contrast = worst(*color, &ground, scene.width, area);
				// A theme whose own text is faint keeps most of what it has.
				let floor = UI.min(page * 0.6);
				let place = format!("{} {finish:?} {what}: {text:?}", theme.kind.name());
				assert!(contrast >= floor, "{place} {contrast:.2}");
			}
		}
	}
}

#[test]
fn every_icon_shows_on_the_pixels_under_it_in_every_theme_and_finish() {
	for (theme, finish) in finished_themes() {
		for (what, scene, _) in finished_scenes(&theme, 2, Look::Harpia, finish) {
			let ground = ground(&scene);
			for ((x, y), icon, color) in icons(&scene) {
				let contrast = worst(color, &ground, scene.width, (x + 6, y + 6, 12, 12));
				let place = format!("{} {finish:?} {what}: {icon:?}", theme.kind.name());
				assert!(contrast >= 2.2, "{place} {contrast:.2}");
			}
		}
	}
}

#[test]
fn a_repaint_leaves_nothing_of_the_frame_before() {
	for kind in [ThemeKind::Arara, ThemeKind::AraraLight, ThemeKind::Nord] {
		let theme = Theme::from_kind(kind);
		let mut tabs = [info("local"), info("test"), info("ssh")];
		for s in [1, 2] {
			let idle = strip(&tabs, 0, s, AWAY, &theme);
			let before = fresh(&idle);
			tabs[0].marker = Some(Marker::Done);
			tabs[1].style.color = Some(0x25_8654);
			let cursor = ((190 * s) as f64, (20 * s) as f64);
			let changed = strip(&tabs, 1, s, cursor, &theme);
			let full = fresh(&changed);
			assert_ne!(before, full);
			assert!(pixels(&changed, before) == full, "{} x{s}", kind.name());
			let single = strip(&tabs[2..], 0, s, AWAY, &theme);
			assert!(pixels(&single, full) == fresh(&single), "{}", kind.name());
			tabs[0].marker = None;
			tabs[1].style.color = None;
		}
	}
}

#[test]
fn the_bars_repaint_over_anything_too() {
	let finished = |finish| finished_scenes(&arara(), 1, Look::Harpia, finish);
	for (what, scene, (x, y, w, h)) in Finish::ALL.into_iter().flat_map(finished) {
		if what.contains("palette") || what.contains("search") {
			continue;
		}
		let clean = fresh(&scene);
		let dirty = pixels(&scene, vec![0xff_00ff; scene.width * scene.height]);
		for py in y..y + h {
			let row = py * scene.width + x..py * scene.width + x + w;
			assert!(clean[row.clone()] == dirty[row], "{what}: row {py}");
		}
	}
}

#[test]
fn the_open_tab_is_a_plate_and_the_others_lie_on_the_bar() {
	let theme = arara();
	let tabs = [info("one"), info("two"), info("three")];
	for active in 0..3 {
		for s in [1, 2] {
			let scene = strip(&tabs, active, s, AWAY, &theme);
			let ground = ground(&scene);
			let bar = ground[(20 * s) * scene.width + 780 * s];
			let middle = |index: usize| {
				let x = (8 + index * 166 + 90) * s;
				ground[(20 * s) * scene.width + x]
			};
			for index in 0..3 {
				let raised = luminance(middle(index)) > luminance(bar);
				assert_eq!(raised, index == active, "tab {index} of {active} x{s}");
			}
			assert_eq!(text_color(&scene, "one") == theme.fg, active == 0);
		}
	}
}

#[test]
fn the_open_tab_catches_the_light_along_its_top() {
	let scene = strip(&[info("one"), info("two")], 0, 2, AWAY, &arara());
	let ground = ground(&scene);
	let (x, y, w, h) = body(8 * 2, 160 * 2, (0, 80), 2);
	let at = |py: usize| luminance(ground[py * scene.width + x + w / 2]);
	assert!(at(y + 1) > at(y + 6), "the lit edge");
	assert!(at(y + 6) > at(y + h - 6), "the face falls into shade");
	assert!(at(y + h - 6) > at(y + h + 1), "over a darker bar");
}

#[test]
fn a_tab_colored_by_a_program_keeps_its_color_and_reads() {
	let theme = arara();
	for color in [0x20_a060, 0xa0_3028, 0x30_60b0] {
		let mut tabs = [info("one"), info("two")];
		tabs[0].style.color = Some(color);
		let scene = strip(&tabs, 0, 1, AWAY, &theme);
		let ground = ground(&scene);
		let middle = ground[20 * scene.width + 80];
		let strongest = |c: u32| (0..3).max_by_key(|i| c >> (8 * i) & 0xff);
		assert_eq!(strongest(middle), strongest(color), "{middle:06x}");
		let text = worst(
			text_color(&scene, "one"),
			&ground,
			scene.width,
			(40, 14, 20, 10),
		);
		assert!(text >= UI, "{color:06x}: {text:.2}");
	}
}

#[test]
fn everything_on_a_tinted_tab_reads_whatever_its_program_picks() {
	for theme in themes() {
		for color in [
			0x000000, 0xff_ffff, 0x80_8080, 0xff_e000, 0x20_a060, 0x20_30ff,
		] {
			let mut tabs = [info("one"), info("two")];
			tabs[0].style.color = Some(color);
			tabs[0].marker = Some(Marker::Bell);
			tabs[0].panes = 2;
			for active in [0, 1] {
				let scene = strip(&tabs, active, 1, AWAY, &theme);
				let ground = ground(&scene);
				for label in ["one", "!"] {
					let ink = text_color(&scene, label);
					let contrast = worst(ink, &ground, scene.width, (60, 16, 24, 8));
					let place = format!("{} on {color:06x}", theme.kind.name());
					assert!(contrast >= TEXT * 0.95, "{label} {place}: {contrast:.2}");
				}
			}
		}
	}
}

#[test]
fn marks_on_a_tab_blend_from_the_surface_really_under_them() {
	let theme = arara();
	let mut tabs = vec![info("one"), info("two")];
	tabs[1].style.color = Some(0x20_a060);
	let options = TabStripOptions {
		left_reserve: 0,
		right_reserve: 0,
		scroll: 0,
		show_plus: false,
		show_settings: false,
		active_tab: 0,
		compact_tabs: false,
	};
	let layout = tab_layout_for_look(900, 2, 1, options, Look::Harpia);
	let mut model = header(&HeaderInput {
		layout: &layout,
		tabs: &tabs,
		count: 2,
		active: 0,
		cursor: AWAY,
		bounds: (0, 40),
		px: 13.0,
		theme: &theme,
	});
	model.colors.wear(Look::Harpia);
	let mut scene = Scene::new(900, 40);
	draw_header(&mut scene, &mut fonts(), &model);
	let ground = ground(&scene);
	for tab in &model.tabs {
		let claimed = tab_surface(model.colors, tab);
		let painted = ground[17 * 900 + tab.x + tab.width / 2];
		let apart = |shift: u32| (claimed >> shift & 0xff).abs_diff(painted >> shift & 0xff);
		let most = [16, 8, 0].map(apart).into_iter().max();
		assert!(most <= Some(8), "{claimed:06x} over {painted:06x}");
	}
}

#[test]
fn the_header_runs_into_the_terminal_without_a_line() {
	for theme in themes() {
		for s in [1, 2] {
			let scene = strip(&[info("one")], 0, s, AWAY, &theme);
			let ground = ground(&scene);
			let at = |y: usize| ground[y * scene.width + 700 * s];
			let place = format!("{} x{s}", theme.kind.name());
			assert_eq!(at(40 * s - 1), theme.bg, "{place}: its foot is the page");
			let top = at(0);
			assert!(luminance(top) >= luminance(theme.bg), "{place}: lit above");
			for y in 1..40 * s {
				assert!(luminance(at(y)) <= luminance(at(y - 1)), "{place} row {y}");
			}
			assert!(ratio(top, theme.bg) < 1.35, "{place}: a hint, no band");
		}
	}
}

#[test]
fn the_light_over_the_header_is_steel_in_araras_own_theme() {
	let scene = strip(&[info("one")], 0, 1, AWAY, &arara());
	let top = ground(&scene)[700];
	assert_eq!(top, crate::ui::harpia::sky(0x0B_0D10, 0xBC_D0E4));
	let [_, red, green, blue] = top.to_be_bytes();
	assert!(red < green && green < blue, "{top:06x}");
}

#[test]
fn bars_worn_in_harpia_are_the_terminals_ground() {
	for theme in themes() {
		let mut colors = crate::ui::header::header_colors(&theme);
		let before = colors;
		colors.wear(Look::Flat);
		assert_eq!(colors, before, "{}: only Harpia changes", theme.kind.name());
		colors.wear(Look::Harpia);
		assert_eq!(colors.bar, theme.bg, "{}", theme.kind.name());
		assert_ne!(colors.hover, colors.bar, "{}", theme.kind.name());
	}
}

#[test]
fn the_header_holds_names_a_lamp_and_two_buttons() {
	let mut tabs = [info("Shell"), info("build"), info("serve")];
	tabs[2].marker = Some(Marker::Bell);
	for s in [1, 2] {
		let scene = strip(&tabs, 0, s, AWAY, &arara());
		let drawn: Vec<_> = icons(&scene).into_iter().map(|(_, icon, _)| icon).collect();
		assert_eq!(drawn, [WindowIcon::Close], "only the open tab's");
		assert!(texts(&scene).contains(&"!"), "the bell");
		for name in ["Shell", "build", "serve"] {
			assert!(texts(&scene).contains(&name), "{name}");
		}
	}
}

/// The round lamps a scene draws at `scale`, each with its color.
fn lamps(scene: &Scene, scale: usize) -> Vec<(Rect, u32)> {
	let size = 6 * scale;
	let lamp = |command: &Command| match *command {
		Command::RoundRect(rect, _, color) if (rect.2, rect.3) == (size, size) => Some((rect, color)),
		_ => None,
	};
	scene.commands.iter().filter_map(lamp).collect()
}

#[test]
fn only_the_open_tab_carries_a_lamp_and_it_is_steel() {
	let tabs = [info("one"), info("two"), info("three")];
	for active in 0..3 {
		for s in [1, 2] {
			let lamps = lamps(&strip(&tabs, active, s, AWAY, &arara()), s);
			let [((x, y, _, h), color)] = lamps[..] else {
				panic!("{lamps:?}");
			};
			assert_eq!(color, 0xBC_D0E4);
			assert_eq!(x, (8 + active * 166 + 12) * s, "tab {active} x{s}");
			assert_eq!(2 * y + h, 40 * s, "halfway down the bar");
		}
	}
}

#[test]
fn the_lamp_shows_on_the_open_tab_in_every_theme() {
	for theme in themes() {
		let scene = strip(&[info("one"), info("two")], 0, 1, AWAY, &theme);
		let (rect, color) = lamps(&scene, 1)[0];
		let plate = ground(&scene)[(rect.1 + 3) * scene.width + rect.0 - 4];
		let contrast = ratio(color, plate);
		assert!(
			contrast >= UI * 0.95,
			"{}: {contrast:.2}",
			theme.kind.name()
		);
	}
}

#[test]
fn a_mark_on_the_open_tab_takes_the_lamps_place() {
	let mut tabs = [info("one"), info("two")];
	tabs[0].marker = Some(Marker::Error);
	let lamps = lamps(&strip(&tabs, 0, 1, AWAY, &arara()), 1);
	assert_eq!(lamps.len(), 1);
	assert_eq!(lamps[0].1, arara().palette[1], "the error's red");
}

#[test]
fn every_name_starts_where_its_tab_does_but_the_open_ones() {
	let tabs = [info("one"), info("two"), info("three")];
	for s in [1, 2] {
		let scene = strip(&tabs, 0, s, AWAY, &arara());
		let start = |label: &str| {
			let found = scene.commands.iter().find_map(|command| match command {
				Command::Text { text, at, .. } if text == label => Some(at.0),
				_ => None,
			});
			found.unwrap() / s
		};
		assert_eq!(start("one"), 8 + 12 + 6 + 8, "after the lamp");
		assert_eq!(start("two"), 8 + 166 + 12);
		assert_eq!(start("three"), 8 + 2 * 166 + 12);
	}
}

/// The header's plus button in `hovered` and `pressed`, as its middle pixel
/// and whether anything was painted beside it.
fn plus(theme: &Theme, hovered: bool, pressed: bool) -> (u32, Rect) {
	let tabs = [info("one")];
	let options = TabStripOptions {
		left_reserve: 0,
		right_reserve: 0,
		scroll: 0,
		show_plus: true,
		show_settings: true,
		active_tab: 0,
		compact_tabs: false,
	};
	let layout = tab_layout_for_look(900, 1, 1, options, Look::Harpia);
	let mut model = header(&HeaderInput {
		layout: &layout,
		tabs: &tabs,
		count: 1,
		active: 0,
		cursor: AWAY,
		bounds: (0, 40),
		px: 13.0,
		theme,
	});
	model.colors.wear(Look::Harpia);
	let index = model
		.buttons
		.iter()
		.position(|button| button.icon == Icon::Plus);
	let button = &mut model.buttons[index.unwrap()];
	(button.hovered, button.pressed) = (hovered, pressed);
	let rect = button.rect;
	let mut scene = Scene::new(900, 40);
	draw_header(&mut scene, &mut fonts(), &model);
	let ground = ground(&scene);
	(ground[(rect.1 + 5) * 900 + rect.0 + rect.2 / 2], rect)
}

#[test]
fn a_button_rises_under_the_pointer_and_again_when_pressed() {
	for kind in [ThemeKind::Arara, ThemeKind::AraraLight, ThemeKind::Nord] {
		let theme = Theme::from_kind(kind);
		let looks = [(false, false), (true, false), (true, true)].map(|(h, p)| plus(&theme, h, p).0);
		assert_ne!(looks[0], looks[1], "{}: hovered", kind.name());
		assert_ne!(looks[1], looks[2], "{}: pressed", kind.name());
	}
}

#[test]
fn a_window_close_button_still_turns_red() {
	let (theme, tabs) = (arara(), [info("one")]);
	let options = TabStripOptions {
		left_reserve: 0,
		right_reserve: 60,
		scroll: 0,
		show_plus: false,
		show_settings: false,
		active_tab: 0,
		compact_tabs: false,
	};
	let layout = tab_layout_for_look(900, 1, 1, options, Look::Harpia);
	let mut model = header(&HeaderInput {
		layout: &layout,
		tabs: &tabs,
		count: 1,
		active: 0,
		cursor: AWAY,
		bounds: (0, 40),
		px: 13.0,
		theme: &theme,
	});
	model.colors.wear(Look::Harpia);
	model.buttons = vec![super::header::HeaderButton {
		rect: (850, 4, 40, 32),
		icon: Icon::Window(WindowIcon::Close),
		hovered: true,
		enabled: true,
		pressed: false,
	}];
	let mut scene = Scene::new(900, 40);
	draw_header(&mut scene, &mut fonts(), &model);
	assert_eq!(ground(&scene)[20 * 900 + 858], CLOSE_HOVER);
}

fn side(rail: bool, scale: usize, theme: &Theme) -> (Scene, Rect) {
	let tabs = vec![info("Shell"), info("vim"), info("htop")];
	let height = 360 * scale;
	let options = VerticalTabOptions {
		top_reserve: 0,
		status_height: 26 * scale,
		scroll: 0,
		active_tab: 1,
		compact_tabs: rail,
		show_plus: true,
		show_settings: true,
	};
	let layout = vertical_tab_layout(height, tabs.len(), scale, options);
	let state = SidebarState {
		first_visible: 0,
		count: tabs.len(),
		tabs,
		active: 1,
		target: Some(SidebarTarget::Tab {
			index: 2,
			close: false,
		}),
	};
	let mut model = sidebar(&SidebarInput {
		layout: &layout,
		state: &state,
		bounds: (0, height),
		px: 12.0 * scale as f32,
		theme,
	});
	model.style.colors.wear(Look::Harpia);
	let mut scene = Scene::new(400 * scale, height);
	draw_sidebar(&mut scene, &mut fonts(), &model);
	(scene, model.rows[1].rect)
}

#[test]
fn the_sidebar_is_engraved_down_its_side_toward_the_terminal() {
	for rail in [false, true] {
		for s in [1, 2] {
			let (scene, _) = side(rail, s, &arara());
			let ground = ground(&scene);
			let row = 300 * s * scene.width;
			let end = (0..scene.width)
				.rposition(|x| ground[row + x] != 0)
				.unwrap();
			let bar = ground[row + 2];
			let (cut, light) = engraved(bar);
			assert_eq!(ground[row + end], light, "rail {rail} x{s}");
			assert_eq!(ground[row + end - hairline(s)], cut, "rail {rail} x{s}");
		}
	}
}

#[test]
fn the_open_row_is_a_plate_beside_the_terminal_too() {
	for rail in [false, true] {
		for s in [1, 2] {
			let (scene, (x, y, w, h)) = side(rail, s, &arara());
			let ground = ground(&scene);
			let at = |px: usize, py: usize| luminance(ground[py * scene.width + px]);
			let bar = at(2 * s, 300 * s);
			assert!(at(x + w / 4, y + h / 3) > bar, "rail {rail} x{s}");
			assert!(at(x + w / 4, y + h / 4) >= at(x + w / 4, y + h - h / 4));
		}
	}
}

#[test]
fn the_rail_numbers_its_tabs_and_the_wide_bar_names_them() {
	let (rail, _) = side(true, 1, &arara());
	let (wide, _) = side(false, 1, &arara());
	for number in ["1", "2", "3"] {
		assert!(texts(&rail).contains(&number), "{number}");
	}
	for name in ["Shell", "vim", "htop"] {
		assert!(texts(&wide).contains(&name), "{name}");
	}
	assert_eq!(text_color(&rail, "2"), arara().fg, "the open one");
	assert_eq!(text_color(&wide, "vim"), arara().fg, "the open one");
	assert_ne!(text_color(&wide, "Shell"), arara().fg, "one at rest");
}

fn status(shell: &ShellIntegration, scale: usize, theme: &Theme) -> Scene {
	let input = StatusInput {
		look: Look::Harpia,
		link: None,
		host: None,
		place: Some("root@box"),
		cwd: "arara",
		program: "/bin/zsh",
		shell,
		size: (80, 24),
		theme: theme.kind.name(),
		broadcast: false,
		paused: false,
	};
	let rect = (0, 0, 700 * scale, 26 * scale);
	let bar = status_bar(&input, rect, (scale, 12.0 * scale as f32), theme);
	let mut scene = Scene::new(rect.2, rect.3);
	draw_status_bar(&mut scene, &mut fonts(), &bar);
	scene
}

#[test]
fn the_status_bar_is_engraved_along_its_top() {
	for kind in [ThemeKind::Arara, ThemeKind::AraraLight] {
		for s in [1, 2] {
			let scene = status(&ShellIntegration::default(), s, &Theme::from_kind(kind));
			let ground = ground(&scene);
			let at = |y: usize| ground[y * scene.width + 300 * s];
			let (cut, light) = engraved(at(13 * s));
			assert_eq!(
				(at(0), at(hairline(s))),
				(cut, light),
				"{} x{s}",
				kind.name()
			);
			assert_eq!(at(26 * s - 1), at(13 * s), "plain below");
		}
	}
}

#[test]
fn the_status_bar_says_what_runs_how_large_and_where_but_not_the_ordinary() {
	let theme = arara();
	let mut shell = ShellIntegration::default();
	shell.last_exit_code = Some(0);
	let scene = status(&shell, 1, &theme);
	assert_eq!(texts(&scene), ["zsh    80 × 24", "root@box  ·  arara"]);
	assert!(icons(&scene).is_empty(), "words, no signs");
	shell.last_exit_code = Some(2);
	let failed = texts(&status(&shell, 1, &theme)).join(" ");
	assert!(failed.ends_with("exit 2"), "{failed}");
}

fn place(scale: usize) -> Place {
	Place {
		window: (900 * scale, 560 * scale),
		top: 40 * scale,
		scale,
	}
}

fn shown(mut panel: super::popover::Popover, scale: usize) -> Scene {
	panel.style.colors.wear(Look::Harpia);
	let mut scene = Scene::new(900 * scale, 560 * scale);
	draw_popover(&mut scene, &mut fonts(), &panel);
	scene
}

#[test]
fn the_palettes_selected_row_is_lit_and_its_name_cut_out() {
	for theme in themes() {
		let mut panel = command_palette(place(1), ("", false), 14.0, &theme);
		panel.style.colors.wear(Look::Harpia);
		let (rect, name) = (panel.rows[0].rect, panel.rows[0].text.to_owned());
		let other = (panel.rows[1].rect, panel.rows[1].text.to_owned());
		let scene = shown(panel, 1);
		let ground = ground(&scene);
		let at = |(x, y, w, h): Rect| ground[(y + h / 2) * 900 + x + w / 2];
		assert!(ratio(at(rect), at(other.0)) >= UI, "{}", theme.kind.name());
		let area = (rect.0 + 12, rect.1 + 8, 40, rect.3 - 16);
		let contrast = worst(text_color(&scene, &name), &ground, 900, area);
		assert!(contrast >= TEXT, "{}: {contrast:.2}", theme.kind.name());
		assert_eq!(text_color(&scene, &other.1), theme.fg);
	}
}

#[test]
fn every_hint_in_the_palette_reads_on_its_keycap() {
	for theme in themes() {
		let panel = command_palette(place(2), ("", false), 28.0, &theme);
		let hints: Vec<String> = panel
			.rows
			.iter()
			.filter_map(|row| row.hint.clone())
			.collect();
		let scene = shown(panel, 2);
		let ground = ground(&scene);
		for command in &scene.commands {
			let Command::Text {
				at, text, color, ..
			} = command
			else {
				continue;
			};
			if !hints.contains(text) {
				continue;
			}
			let contrast = worst(*color, &ground, scene.width, (at.0, at.1 + 8, 12, 12));
			let floor = UI.min(ratio(theme.fg, theme.bg) * 0.6);
			assert!(
				contrast >= floor,
				"{} {text}: {contrast:.2}",
				theme.kind.name()
			);
		}
	}
}

#[test]
fn a_popover_stands_off_the_page_by_its_shadow() {
	for kind in [ThemeKind::Arara, ThemeKind::AraraLight, ThemeKind::Nord] {
		let theme = Theme::from_kind(kind);
		for s in [1, 2] {
			let panel = search_box(place(s), ("cargo", 12, 2), 14.0 * s as f32, &theme);
			let (x, y, w, h) = panel.rect;
			let scene = shown(panel, s);
			let page = vec![theme.bg; scene.width * scene.height];
			let drawn = pixels(&scene, page);
			let at = |px: usize, py: usize| drawn[py * scene.width + px];
			let below = at(x + w / 2, y + h - 2);
			assert!(luminance(below) <= luminance(theme.bg), "{}", kind.name());
			assert_eq!(at(x + w / 2, y + h + 2), theme.bg, "and no further");
			assert_eq!(at(x.saturating_sub(2), y + h / 2), theme.bg);
		}
	}
}

#[test]
fn the_search_box_lights_the_option_that_is_on() {
	let theme = arara();
	for s in [1, 2] {
		let mut panel = search_box(place(s), ("cargo", 12, 2), 14.0 * s as f32, &theme);
		let hovered = Some(SearchControl::Next);
		panel.buttons = search_buttons(place(s), true, hovered);
		let buttons: Vec<_> = panel
			.buttons
			.iter()
			.map(|button| (button.rect, button.hovered, button.active))
			.collect();
		assert!(
			buttons.iter().any(|&(_, _, active)| active),
			"{}",
			buttons.len()
		);
		let scene = shown(panel, s);
		let ground = ground(&scene);
		let light = |(x, y, w, h): Rect| luminance(ground[(y + h / 3) * scene.width + x + w / 2]);
		let rest = buttons
			.iter()
			.find(|&&(_, hovered, on)| !hovered && !on)
			.unwrap();
		for &(rect, hovered, active) in &buttons {
			match (active, hovered) {
				(true, _) => assert!(light(rect) > 0.4, "lit steel x{s}"),
				(false, true) => assert!(light(rect) > light(rest.0), "a plate x{s}"),
				(false, false) => assert_eq!(light(rect), light(rest.0)),
			}
		}
	}
}

#[test]
fn the_palette_finds_by_a_sign_and_a_rename_has_none() {
	let theme = arara();
	let signs = |renaming| {
		let scene = shown(
			command_palette(place(1), ("work", renaming), 14.0, &theme),
			1,
		);
		let search = |(_, icon, _): &((usize, usize), WindowIcon, u32)| *icon == WindowIcon::Search;
		icons(&scene).iter().filter(|icon| search(icon)).count()
	};
	assert_eq!((signs(false), signs(true)), (1, 0));
}

/// A plain button painted alone on `ground`.
fn button(ground: u32, hovered: bool, scale: usize) -> Vec<u32> {
	let style = ButtonStyle {
		scale,
		background: ground,
		border: 0x2B343D,
		accent: 0x7FB0E0,
		look: Look::Harpia,
	};
	let mut pixels = vec![ground; 120 * 60];
	let mut painter = Painter::new(&mut pixels, 120, 60);
	chrome::button(&mut painter, (10, 10, 100, 40), style, hovered);
	pixels.into_iter().map(|pixel| pixel & 0xff_ffff).collect()
}

#[test]
fn a_button_is_the_plate_harpia_works_out_and_stays_in_its_rectangle() {
	for ground in [0x0E_1217, 0xF3_F5F7, 0x2E_3440] {
		for scale in [1, 2, 3] {
			for hovered in [false, true] {
				let pixels = button(ground, hovered, scale);
				let at = |x: usize, y: usize| pixels[y * 120 + x];
				for (x, y) in [(9, 30), (110, 30), (60, 9), (60, 50), (10, 10), (109, 49)] {
					assert_eq!(at(x, y), ground, "({x}, {y}) at {scale}x");
				}
				let lift = if hovered { Lift::High } else { Lift::Rest };
				let face = plate(ground, lift);
				let near = |a: u32, b: u32| {
					let apart = |shift: u32| (a >> shift & 0xff).abs_diff(b >> shift & 0xff);
					[16, 8, 0].map(apart).into_iter().all(|apart| apart <= 6)
				};
				assert!(near(at(60, 10 + 3 * scale), face.top), "{ground:06x}");
				assert!(near(at(60, 49 - 3 * scale), face.bottom), "{ground:06x}");
			}
		}
	}
}

#[test]
fn a_button_rises_under_the_pointer() {
	for ground in [0x0E_1217, 0xF3_F5F7, 0x2E_3440] {
		let middle = |hovered| button(ground, hovered, 1)[30 * 120 + 60];
		assert_ne!(middle(false), middle(true), "{ground:06x}");
	}
}

#[test]
fn light_and_dark_steel_lift_in_opposite_ways() {
	let lit = |kind| {
		let theme = Theme::from_kind(kind);
		let steel = crate::ui::harpia::lit(theme.bg, theme.fg, false);
		(luminance(steel.bottom), luminance(ink(theme.bg, theme.fg)))
	};
	let (dark, light) = (lit(ThemeKind::Arara), lit(ThemeKind::AraraLight));
	assert!(dark.0 > dark.1, "dark ink on bright steel");
	assert!(light.0 < light.1, "light ink on graphite");
}

/// The strokes the header draws for the button `icon`, with their color.
fn strokes(theme: &Theme, look: Look, icon: Icon, hovered: bool, scale: usize) -> Vec<(Rect, u32)> {
	let mut colors = crate::ui::header::header_colors(theme);
	colors.wear(look);
	let style = super::header::Style {
		scale,
		px: 13.0 * scale as f32,
		colors,
	};
	let button = super::header::HeaderButton {
		rect: (10 * scale, 4 * scale, 36 * scale, 32 * scale),
		icon,
		hovered,
		enabled: true,
		pressed: false,
	};
	let mut scene = Scene::new(60 * scale, 40 * scale);
	super::header::draw_button(&mut scene, &mut fonts(), style, &button);
	let stroke = |command: &Command| match *command {
		Command::Rect(rect, color) if rect.2.min(rect.3) <= 2 * scale => Some((rect, color)),
		_ => None,
	};
	scene.commands.iter().filter_map(stroke).collect()
}

#[test]
fn settings_is_three_even_lines_in_the_middle_of_its_button() {
	for scale in [1, 2, 3] {
		let lines = strokes(&arara(), Look::Harpia, Icon::Menu, false, scale);
		let lines: Vec<Rect> = lines.into_iter().map(|(rect, _)| rect).collect();
		assert_eq!(lines.len(), 3, "x{scale}");
		for &(x, _, w, _) in &lines {
			assert_eq!((x, w), ((10 + 18 - 6) * scale, 12 * scale), "x{scale}");
		}
		assert_eq!(lines[1].1 - lines[0].1, 4 * scale);
		assert_eq!(lines[2].1 - lines[1].1, 4 * scale);
		let middle = lines[1].1 + lines[1].3.div_ceil(2);
		assert!(middle.abs_diff(20 * scale) <= 1, "x{scale}: {middle}");
	}
}

#[test]
fn a_new_tab_is_a_cross_as_wide_as_the_lines_beside_it() {
	for scale in [1, 2, 3] {
		let cross = strokes(&arara(), Look::Harpia, Icon::Plus, false, scale);
		let [((_, _, across, thin), _), ((_, _, thick, down), _)] = cross[..] else {
			panic!("{cross:?}");
		};
		assert_eq!((across, down), (12 * scale, 12 * scale), "x{scale}");
		assert_eq!(thin, thick, "x{scale}");
	}
}

#[test]
fn the_other_looks_keep_their_own_settings_sign() {
	let flat = strokes(&arara(), Look::Flat, Icon::Menu, false, 1);
	assert_eq!(flat.len(), 3);
	assert_eq!(flat[0].0.2, 14, "Flat's wider lines");
	assert_eq!(flat[0].1, arara().fg);
	let minimal = strokes(&arara(), Look::Minimal, Icon::Menu, false, 1);
	assert!(minimal.is_empty(), "Minimal's sliders are an icon");
}

#[test]
fn a_button_at_rest_is_quieter_than_the_text_and_full_under_the_pointer() {
	for theme in themes() {
		for icon in [Icon::Plus, Icon::Menu] {
			// Under the pointer the plate's own edges come before the sign.
			let color = |hovered| {
				let drawn = strokes(&theme, Look::Harpia, icon, hovered, 1);
				let (_, color) = drawn.last().expect("the sign");
				*color
			};
			let place = format!("{} {icon:?}", theme.kind.name());
			let (rest, under) = (color(false), color(true));
			assert_eq!(under, theme.fg, "{place}");
			assert!(ratio(rest, theme.bg) < ratio(under, theme.bg), "{place}");
			let seen = ratio(rest, theme.bg);
			assert!(seen >= UI, "{place}: {seen:.2}");
		}
	}
}

#[test]
fn a_narrow_status_bar_keeps_the_place_and_cuts_the_rest() {
	let theme = arara();
	let shell = ShellIntegration::default();
	for width in [60, 120, 180, 240, 400] {
		let input = StatusInput {
			look: Look::Harpia,
			link: None,
			host: None,
			place: Some("root@box"),
			cwd: "arara",
			program: "/bin/zsh",
			shell: &shell,
			size: (80, 24),
			theme: "arara",
			broadcast: false,
			paused: false,
		};
		let bar = status_bar(&input, (0, 0, width, 26), (1, 12.0), &theme);
		let mut scene = Scene::new(width, 26);
		draw_status_bar(&mut scene, &mut fonts(), &bar);
		assert_inside(&scene, (0, 0, width, 26), &format!("{width} wide"));
		let ends: Vec<(usize, usize)> = scene
			.commands
			.iter()
			.filter_map(|command| match command {
				Command::Text { text, at, px, .. } if !text.is_empty() => {
					let mut fonts = fonts();
					let wide = crate::ui::ui_font::text_width(text, |ch| fonts.advance(ch, *px));
					Some((at.0, at.0 + wide))
				}
				_ => None,
			})
			.collect();
		if let [left, right] = ends[..] {
			assert!(left.1 <= right.0, "{width} wide: {left:?} meets {right:?}");
		}
	}
}

#[test]
fn a_link_under_the_pointer_takes_the_left_end_and_leaves_the_place() {
	let shell = ShellIntegration::default();
	let input = StatusInput {
		look: Look::Harpia,
		link: Some("https://example.org"),
		host: None,
		place: None,
		cwd: "arara",
		program: "/bin/zsh",
		shell: &shell,
		size: (80, 24),
		theme: "arara",
		broadcast: false,
		paused: true,
	};
	let bar = status_bar(&input, (0, 0, 700, 26), (1, 12.0), &arara());
	assert_eq!(bar.left.0, "→ https://example.org");
	assert_eq!(bar.right.0, "paused  ·  arara");
}
