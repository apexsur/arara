//! Tests of tabs, buttons and palette rows as Harpia draws them: the open
//! tab's lamp, a second line for the place, and what each state is made of.
use super::{
	blend::blend,
	chrome_scene_tests::{assert_inside, fonts},
	harpia::{middle, tab_plate},
	header::{
		Badge, HeaderButton, HeaderColors, HeaderTab, ITEM_HEIGHT, Icon, Rect, Style, TabShape, body,
		draw_button, draw_tab, tab_surface,
	},
	label::Label,
	popover::{Field, Popover, PopoverRow, draw_popover},
	scene::{Command, Scene},
	window_icons::WindowIcon,
};
use crate::ui::{
	bevel::Look,
	contrast::{TEXT, UI, ratio},
	harpia::{Lift, ink, lit, plate},
};

const RAISED: u32 = 0x0b0d10;
const FG: u32 = 0xebeff3;
const RECT: Rect = (20, 6, 200, 26);
const TALL: Rect = (20, 6, 200, 40);

fn colors(look: Look) -> HeaderColors {
	let mut colors = HeaderColors {
		bar: 0x15191e,
		separator: 0x2b343d,
		hover: 0x1c232b,
		raised: RAISED,
		fg: FG,
		dim: 0x8894a0,
		accent: 0xbcd0e4,
		look: Look::Flat,
	};
	colors.wear(look);
	colors
}

fn style(look: Look, scale: usize) -> Style {
	Style {
		scale,
		px: 13.0 * scale as f32,
		colors: colors(look),
	}
}

fn tab(active: bool, badge: Option<Badge>, place: Option<&'static str>) -> HeaderTab<'static> {
	HeaderTab {
		x: RECT.0,
		width: RECT.2,
		label: Label {
			title: "Shell",
			status: None,
			colors: (FG, 0x8894a0),
		},
		place,
		fill: active.then_some(RAISED),
		badge,
		panes: None,
		shape: TabShape::Floating,
		progress: None,
		close: None,
		active,
	}
}

fn drawn(look: Look, rect: Rect, tab: &HeaderTab) -> Scene {
	let mut scene = Scene::new(400, 60);
	draw_tab(&mut scene, &mut fonts(), style(look, 1), rect, tab);
	scene
}

fn texts(scene: &Scene) -> Vec<(String, (usize, usize), f32, u32)> {
	let text = |command: &Command| match command {
		Command::Text {
			text,
			at,
			px,
			color,
			..
		} => Some((text.clone(), *at, *px, *color)),
		_ => None,
	};
	scene.commands.iter().filter_map(text).collect()
}

/// The little round lamps on a tab, and their colors.
fn dots(scene: &Scene) -> Vec<(Rect, u32)> {
	let dot = |command: &Command| match *command {
		Command::RoundRect(rect @ (_, _, 6, 6), 3, color) => Some((rect, color)),
		_ => None,
	};
	scene.commands.iter().filter_map(dot).collect()
}

fn outline(scene: &Scene, rect: Rect) -> Option<u32> {
	scene.commands.iter().find_map(|command| match *command {
		Command::RoundRect(there, _, color) if there == rect => Some(color),
		_ => None,
	})
}

#[test]
fn harpias_bar_is_the_terminals_own_ground() {
	let (steel, minimal) = (colors(Look::Harpia), colors(Look::Minimal));
	assert_eq!(steel.bar, RAISED);
	assert_eq!(steel.hover, blend(RAISED, FG, 18));
	assert_eq!((minimal.bar, minimal.hover), (0x15191e, 0x1c232b));
	for look in [Look::Harpia, Look::Minimal, Look::Bevel] {
		let worn = colors(look);
		assert_eq!(worn.look, look);
		assert_eq!((worn.fg, worn.dim), (FG, 0x8894a0), "text is the theme's");
	}
}

#[test]
fn the_open_tab_alone_has_a_plate_and_a_lamp() {
	let open = drawn(Look::Harpia, RECT, &tab(true, None, None));
	let steel = tab_plate(colors(Look::Harpia), RAISED);
	assert_eq!(outline(&open, RECT), Some(steel.edge));
	let [(lamp, color)] = dots(&open)[..] else {
		panic!("one lamp");
	};
	assert_eq!(lamp, (32, 16, 6, 6), "12 in, half way down");
	assert!(ratio(color, middle(steel)) >= UI);
	let other = drawn(Look::Harpia, RECT, &tab(false, None, None));
	assert_eq!(outline(&other, RECT), None);
	assert_eq!(dots(&other), []);
}

#[test]
fn a_title_moves_over_for_a_lamp_and_not_without() {
	let left = |scene: &Scene| texts(scene)[0].1.0;
	let open = drawn(Look::Harpia, RECT, &tab(true, None, None));
	let other = drawn(Look::Harpia, RECT, &tab(false, None, None));
	assert_eq!(left(&other), 32);
	assert_eq!(left(&open), 32 + 6 + 8);
	let marked = drawn(
		Look::Harpia,
		RECT,
		&tab(false, Some(Badge::Dot(0xd98a85)), None),
	);
	assert_eq!(left(&marked), 32 + 6 + 8);
}

#[test]
fn a_mark_takes_the_lamps_place() {
	let color = 0xd98a85;
	let scene = drawn(
		Look::Harpia,
		RECT,
		&tab(true, Some(Badge::Dot(color)), None),
	);
	assert_eq!(dots(&scene), [((32, 16, 6, 6), color)]);
	let bell = drawn(
		Look::Harpia,
		RECT,
		&tab(true, Some(Badge::Bell(0xbcd0e4)), None),
	);
	assert_eq!(dots(&bell), []);
	assert_eq!(texts(&bell)[0].0, "!");
}

#[test]
fn a_tall_tab_says_the_place_under_its_title_and_smaller() {
	for look in [Look::Harpia, Look::Minimal] {
		let scene = drawn(look, TALL, &tab(true, None, Some("~/src")));
		let found = texts(&scene);
		let [title, place] = &found[..] else {
			panic!("{look:?}: {found:?}");
		};
		assert_eq!((title.0.as_str(), place.0.as_str()), ("Shell", "~/src"));
		assert_eq!(title.1.0, place.1.0, "{look:?}: from the same left");
		assert!(title.1.1 < place.1.1, "{look:?}");
		assert!(place.2 < title.2, "{look:?}");
		assert!(ratio(place.3, tab_surface(colors(look), &tab(true, None, None))) >= UI);
	}
}

#[test]
fn a_low_tab_or_one_without_a_place_has_one_line() {
	let low = drawn(Look::Harpia, RECT, &tab(true, None, Some("~/src")));
	assert_eq!(texts(&low).len(), 1);
	let nowhere = drawn(Look::Harpia, TALL, &tab(true, None, None));
	assert_eq!(texts(&nowhere).len(), 1);
}

#[test]
fn a_tab_keeps_everything_inside_itself() {
	let long = "a title much longer than the tab it is written on has room for";
	for rect in [RECT, TALL, (20, 6, 60, 26), (20, 6, 60, 40)] {
		for badge in [None, Some(Badge::Bell(0xbcd0e4))] {
			let mut tab = tab(true, badge, Some("~/a/place/much/longer/than/the/tab"));
			tab.label.title = long;
			let scene = drawn(Look::Harpia, rect, &tab);
			assert_inside(&scene, rect, "tab");
		}
	}
}

#[test]
fn tabs_take_the_spare_height_only_where_a_second_line_fits() {
	for scale in [1, 2] {
		for (strip, tall) in [(32, 26), (40, 26), (47, 26), (48, 36), (52, 40), (60, 48)] {
			let (x, y, w, h) = body(10, 100, (0, strip * scale), scale);
			assert_eq!((x, w), (10, 100));
			assert_eq!(h, tall * scale, "in a strip of {strip} at {scale}x");
			assert_eq!(y, (strip * scale - h) / 2);
		}
		let (_, _, _, h) = body(10, 100, (0, 20 * scale), scale);
		assert_eq!(h, 20 * scale, "never more than there is");
	}
	assert_eq!(ITEM_HEIGHT, 26);
}

#[test]
fn a_tabs_marks_blend_from_the_middle_of_its_steel() {
	let own = colors(Look::Harpia);
	let steel = middle(tab_plate(own, RAISED));
	assert_eq!(tab_surface(own, &tab(true, None, None)), steel);
	assert_eq!(tab_surface(own, &tab(false, None, None)), own.bar);
	let flat = colors(Look::Flat);
	assert_eq!(tab_surface(flat, &tab(true, None, None)), RAISED);
}

fn button(icon: Icon, (hovered, pressed, enabled): (bool, bool, bool)) -> Scene {
	let mut scene = Scene::new(400, 60);
	let button = HeaderButton {
		rect: (100, 6, 32, 26),
		icon,
		hovered,
		enabled,
		pressed,
	};
	draw_button(&mut scene, &mut fonts(), style(Look::Harpia, 1), &button);
	scene
}

#[test]
fn a_button_rises_under_the_pointer_and_more_when_pressed() {
	let bar = colors(Look::Harpia).bar;
	for (state, lift) in [
		((false, false, true), None),
		((true, false, true), Some(Lift::Rest)),
		((true, true, true), Some(Lift::High)),
		((true, false, false), None),
	] {
		let scene = button(Icon::Menu, state);
		// The edge is the ground's; the light is each lift's own.
		let wanted = lift.map(|lift| plate(bar, lift).light);
		let found = scene
			.commands
			.iter()
			.any(|command| matches!(*command, Command::RoundRect(_, _, color) if Some(color) == wanted));
		assert_eq!(found, lift.is_some(), "{state:?}");
		assert_eq!(outline(&scene, (100, 6, 32, 26)).is_some(), lift.is_some());
	}
}

#[test]
fn the_menu_is_three_short_lines_one_under_the_other() {
	let scene = button(Icon::Menu, (false, false, true));
	let lines: Vec<Rect> = scene
		.commands
		.iter()
		.filter_map(|command| match *command {
			Command::Rect(rect, _) | Command::RoundRect(rect, ..) => Some(rect),
			_ => None,
		})
		.collect();
	assert_eq!(lines.len(), 3);
	for line in &lines {
		assert_eq!((line.0, line.2), (110, 12), "twelve wide, in the middle");
	}
	assert_eq!(lines[1].1 - lines[0].1, 4);
	assert_eq!(lines[2].1 - lines[1].1, 4);
}

#[test]
fn a_button_at_rest_is_quieter_than_the_text_and_close_stays_red() {
	let bar = colors(Look::Harpia).bar;
	let color = |scene: &Scene| {
		scene.commands.iter().find_map(|command| match *command {
			Command::Icon { color, .. } => Some(color),
			_ => None,
		})
	};
	let minimize = Icon::Window(WindowIcon::Minimize);
	let rest = color(&button(minimize, (false, false, true))).unwrap();
	let under = color(&button(minimize, (true, false, true))).unwrap();
	assert_eq!((rest, under), (blend(bar, FG, 190), FG));
	assert!(ratio(rest, bar) >= TEXT);
	let close = button(Icon::Window(WindowIcon::Close), (true, false, true));
	assert_eq!(color(&close), Some(0xffffff));
	let [r, g, b] = [16, 8, 0].map(|shift| {
		let fill = outline(&close, (100, 6, 32, 26)).unwrap();
		fill >> shift & 0xff
	});
	assert!(r > 2 * g && r > 2 * b, "{r} {g} {b}");
}

fn palette(selected: usize) -> Scene {
	let mut scene = Scene::new(400, 200);
	let row = |index: usize| PopoverRow {
		rect: (30, 70 + index * 34, 340, 32),
		text: ["New tab", "Search"][index],
		hint: Some(["⌘T", "⌘F"][index].to_owned()),
		selected: index == selected,
	};
	let popover = Popover {
		rect: (20, 20, 360, 130),
		style: style(Look::Harpia, 1),
		field: Field {
			search: true,
			rect: (30, 30, 340, 32),
			text: "",
			placeholder: "Search commands",
			trailing: None,
		},
		rows: vec![row(0), row(1)],
		note: None,
		buttons: Vec::new(),
	};
	draw_popover(&mut scene, &mut fonts(), &popover);
	scene
}

#[test]
fn the_selected_row_and_its_keycap_are_written_in_the_steels_ink() {
	for selected in [0, 1] {
		let scene = palette(selected);
		let found = texts(&scene);
		let color = |wanted: &str| found.iter().find(|text| text.0 == wanted).unwrap().3;
		// What the sheet is made of, as the popover's text lies on it.
		let sheet = middle(plate(RAISED, Lift::Low));
		let written = ink(sheet, FG);
		for (index, (name, hint)) in [("New tab", "⌘T"), ("Search", "⌘F")]
			.into_iter()
			.enumerate()
		{
			if index == selected {
				assert_eq!((color(name), color(hint)), (written, written), "{name}");
				let steel = lit(sheet, FG, false);
				assert!(ratio(color(hint), middle(steel)) >= TEXT, "{hint}");
			} else {
				assert_eq!(color(name), FG, "{name}");
				assert!(ratio(color(hint), sheet) >= TEXT, "{hint}");
			}
		}
	}
}

#[test]
fn hints_end_at_the_same_right_edge() {
	let scene = palette(0);
	let caps: Vec<Rect> = scene
		.commands
		.iter()
		.filter_map(|command| match *command {
			Command::RoundRect(rect @ (.., 20), ..) => Some(rect),
			_ => None,
		})
		.collect();
	assert_eq!(caps.len(), 2);
	assert_eq!(caps[0].0 + caps[0].2, caps[1].0 + caps[1].2);
	for (index, cap) in caps.iter().enumerate() {
		assert_eq!(cap.1, 70 + index * 34 + 6, "in the middle of its row");
	}
}
