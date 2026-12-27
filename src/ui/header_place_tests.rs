//! Tests of tabs that also say where their shell is and how it is doing.
use super::*;
use crate::{
	config::Preferences,
	render::{
		chrome_scene_tests::{assert_inside, fonts, themes},
		header::{body, draw_header},
		scene::{Command, Scene},
	},
	shell_integration::ShellIntegration,
	ui::{
		scale::chrome,
		tabs::{TabStripOptions, shell_marker, tab_layout_for_look},
	},
};
use std::{path::Path, time::Instant};

const WITH_BLOCKS: &str = "blocks = true";

fn shell(marks: &[&str]) -> ShellIntegration {
	let mut shell = ShellIntegration::default();
	for kind in marks {
		let mut params: Vec<&[u8]> = vec![b"133"];
		params.extend(kind.split(';').map(str::as_bytes));
		shell.record(&params, 0, 0, Instant::now());
	}
	shell
}

fn info(place: Option<&str>) -> TabInfo {
	TabInfo {
		title: "Shell".to_owned(),
		style: TabStyle::default(),
		marker: None,
		progress: None,
		panes: 1,
		place: place.map(str::to_owned),
	}
}

#[test]
fn a_tab_says_how_its_shells_last_command_went() {
	for (marks, marker) in [
		(&[][..], None),
		(&["A", "B"], None),
		(&["A", "B", "C"], Some(Marker::Working)),
		(&["A", "C", "D;0", "A"], Some(Marker::Done)),
		(&["A", "C", "D;1", "A", "B"], Some(Marker::Error)),
		(&["A", "C", "D;1", "A", "C"], Some(Marker::Working)),
	] {
		assert_eq!(shell_marker(&shell(marks)), marker, "{marks:?}");
	}
}

#[test]
fn a_tabs_own_sign_goes_before_its_shells() {
	let failed = shell(&["A", "C", "D;1"]);
	for own in [None, Some(Marker::Bell), Some(Marker::Blocked)] {
		let mut tab = info(None);
		tab.marker = own;
		tab.add_shell(&failed, (Path::new("/srv/app"), None));
		assert_eq!(tab.marker, own.or(Some(Marker::Error)));
		assert_eq!(tab.place.as_deref(), Some("/srv/app"));
	}
}

#[cfg(unix)]
#[test]
fn places_are_whole_paths_with_the_home_folder_short() {
	use crate::ui::status_bar::place_label;
	let home = Some(Path::new("/home/ana"));
	for (cwd, said) in [
		("/home/ana", "~"),
		("/home/ana/", "~"),
		("/home/ana/src/arara", "~/src/arara"),
		("/home/anabel", "/home/anabel"),
		("/srv/app", "/srv/app"),
		("/", "/"),
		("/tmp/a\u{1b}b", "/tmp/ab"),
	] {
		assert_eq!(place_label(Path::new(cwd), home), said);
	}
	assert_eq!(place_label(Path::new("/home/ana"), None), "/home/ana");
	assert_eq!(place_label(Path::new("/srv"), Some(Path::new(""))), "/srv");
}

/// The tab strip's bounds in a window with settings `text`.
fn bounds(text: &str, macos: bool, scale: usize) -> (usize, usize) {
	let mut chrome = chrome(scale as f64, macos);
	chrome.fit_tabs(&Preferences::parse(text), scale);
	if macos {
		assert_eq!(chrome.titlebar_height, chrome.tab_height);
	} else {
		assert_eq!(chrome.titlebar_height, 0);
	}
	(0, chrome.tab_height)
}

#[test]
fn only_tabs_along_the_top_of_a_window_with_blocks_grow() {
	for macos in [false, true] {
		for scale in [1, 2] {
			let plain = bounds("", macos, scale).1;
			let with = |more: &str| bounds(&format!("{WITH_BLOCKS}\n{more}"), macos, scale).1;
			assert_eq!(with(""), plain + 12 * scale);
			assert_eq!(with("show_tabs = false"), plain);
			assert_eq!(with("vertical_tabs = true"), plain);
		}
	}
}

/// The header with one tab at `place`, in a strip `high` pixels tall.
fn strip(theme: &Theme, place: Option<&str>, high: usize, scale: usize) -> Scene {
	let options = TabStripOptions {
		left_reserve: 0,
		right_reserve: 0,
		scroll: 0,
		show_plus: true,
		show_settings: true,
		active_tab: 0,
		compact_tabs: false,
	};
	let layout = tab_layout_for_look(700 * scale, 1, scale, options, Look::Harpia);
	let tabs = [info(place)];
	let mut model = header(&HeaderInput {
		layout: &layout,
		tabs: &tabs,
		count: 1,
		active: 0,
		cursor: (-1.0, -1.0),
		bounds: (0, high),
		px: 13.0 * scale as f32,
		theme,
	});
	model.colors.wear(Look::Harpia);
	let mut scene = Scene::new(700 * scale, high);
	draw_header(&mut scene, &mut fonts(), &model);
	scene
}

#[test]
fn a_tall_strip_shows_the_place_under_the_title() {
	for theme in themes() {
		for (macos, scale) in [(false, 1), (true, 1), (false, 2), (true, 2)] {
			let (_, high) = bounds(WITH_BLOCKS, macos, scale);
			let scene = strip(&theme, Some("~/src"), high, scale);
			let top = |wanted: &str| {
				let at = |command: &Command| match command {
					Command::Text { text, at, .. } if text == wanted => Some(*at),
					_ => None,
				};
				scene.commands.iter().find_map(at).unwrap()
			};
			let (title, place) = (top("Shell"), top("~/src"));
			assert_eq!(title.0, place.0, "one left edge");
			assert!(place.1 >= title.1 + 12 * scale, "{title:?} {place:?}");
			assert_inside(&scene, (0, 0, 700 * scale, high), theme.kind.name());
		}
	}
}

#[test]
fn a_low_strip_keeps_to_the_title() {
	for (macos, scale) in [(false, 1), (true, 1), (true, 2)] {
		let (_, high) = bounds("", macos, scale);
		let theme = Theme::from_kind(crate::theme::ThemeKind::Arara);
		let (with, without) = (Some("~/src"), None);
		let drawn = [with, without].map(|place| strip(&theme, place, high, scale).commands);
		assert_eq!(drawn[0], drawn[1], "macos {macos} x{scale}");
	}
}

#[test]
fn a_tab_fills_a_tall_strip_and_keeps_its_height_in_a_low_one() {
	for scale in [1, 2, 3] {
		for low in [36, 40, 47] {
			assert_eq!(body(0, 100, (0, low * scale), scale).3, 26 * scale);
		}
		for tall in [48, 52] {
			let (_, y, _, h) = body(0, 100, (0, tall * scale), scale);
			assert_eq!((y, h), (6 * scale, (tall - 12) * scale));
		}
	}
}
