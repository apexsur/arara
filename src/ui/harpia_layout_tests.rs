//! Tests of what Harpia decides besides color: it lays the chrome out as
//! Minimal does, opens by default, and is kept or changed only as asked.
use crate::{
	config::Preferences,
	shell_integration::{Phase, ShellIntegration},
	theme::{Theme, ThemeKind},
	ui::{
		bevel::Look,
		overlays::{Place, palette_matches, palette_page},
		status_bar::{StatusInput, program_name, status_bar},
		tabs::{TabStripOptions, tab_layout_for_look},
	},
};

const LOOKS: [Look; 4] = [Look::Harpia, Look::Flat, Look::Bevel, Look::Minimal];
/// The looks a config or Settings can turn on.
const OFFERED: [Look; 3] = [Look::Harpia, Look::Flat, Look::Minimal];

fn options(active_tab: usize) -> TabStripOptions {
	TabStripOptions {
		left_reserve: 80,
		right_reserve: 0,
		scroll: 0,
		show_plus: true,
		show_settings: true,
		active_tab,
		compact_tabs: false,
	}
}

#[test]
fn quiet_looks_are_harpia_and_minimal() {
	let quiet = LOOKS.map(Look::quiet);
	assert_eq!(quiet, [true, false, false, true]);
}

#[test]
fn quiet_looks_write_the_chrome_a_little_smaller() {
	for scale in [1, 2, 3] {
		let sizes = LOOKS.map(|look| look.toolbar_px(scale) / scale as f32);
		assert_eq!(sizes, [16.2, 18.0, 18.0, 16.2]);
	}
}

#[test]
fn tabs_start_where_minimals_do_and_are_never_wider() {
	for scale in [1, 2] {
		for count in [1, 2, 5, 12] {
			for width in [480, 900, 1600] {
				let lay = |look| tab_layout_for_look(width * scale, count, scale, options(0), look);
				let (steel, minimal) = (lay(Look::Harpia), lay(Look::Minimal));
				let place = format!("{count} in {width} x{scale}");
				assert_eq!(steel.tab_x(0), minimal.tab_x(0), "{place}");
				assert!(steel.tab_width(0) <= minimal.tab_width(0), "{place}");
				assert!(steel.tab_width(0) <= 160 * scale, "{place}");
				assert_eq!(steel.visible_count, minimal.visible_count, "{place}");
			}
		}
	}
}

#[test]
fn the_two_buttons_stay_together_at_the_end() {
	for scale in [1, 2] {
		for count in 1..=6 {
			let layout = tab_layout_for_look(1400 * scale, count, scale, options(0), Look::Harpia);
			assert_eq!(
				layout.settings_x - layout.plus_x,
				40 * scale,
				"{count} tabs"
			);
			assert_eq!(layout.settings_x + 36 * scale, (1400 - 8) * scale);
			assert!(layout.tab_x(count) <= layout.plus_x, "{count} tabs");
		}
	}
}

fn palette(look: Look, query: &str, selected: usize) -> (usize, usize, Option<String>) {
	let place = Place {
		window: (900, 900),
		top: 40,
		scale: 1,
	};
	let theme = Theme::from_kind(ThemeKind::Arara);
	let (panel, first) = palette_page(place, (query, false), 14.0, &theme, (look, selected));
	(panel.rows.len(), first, panel.field.trailing)
}

#[test]
fn the_palette_shows_eight_commands_and_says_how_many_there_are() {
	let total = palette_matches("").len();
	assert!(total > 8);
	let (rows, first, trailing) = palette(Look::Harpia, "", 0);
	assert_eq!((rows, first), (8, 0));
	assert_eq!(trailing, Some(format!("1 of {total}")));
	let (flat, _, none) = palette(Look::Flat, "", 0);
	assert!(flat > 8 && none.is_none(), "{flat} {none:?}");
}

#[test]
fn moving_past_the_eighth_command_turns_the_page() {
	let total = palette_matches("").len();
	for selected in [0, 7, 8, total - 1] {
		let (rows, first, trailing) = palette(Look::Harpia, "", selected);
		assert!((first..first + rows).contains(&selected), "{selected}");
		assert_eq!(trailing, Some(format!("{} of {total}", selected + 1)));
	}
}

#[test]
fn a_few_matches_are_all_shown_and_not_counted() {
	let query = "tab";
	let found = palette_matches(query).len();
	if found <= 8 {
		let (rows, _, trailing) = palette(Look::Harpia, query, 0);
		assert_eq!((rows, trailing), (found, None));
	}
}

fn status(look: Look, shell: &ShellIntegration, broadcast: bool) -> (String, String) {
	let theme = Theme::from_kind(ThemeKind::Arara);
	let input = StatusInput {
		look,
		link: None,
		host: None,
		place: None,
		cwd: "arara",
		program: "/bin/zsh",
		shell,
		size: (100, 30),
		theme: "arara",
		broadcast,
		paused: false,
	};
	let bar = status_bar(&input, (0, 0, 900, 26), (1, 12.0), &theme);
	(bar.left.0, bar.right.0)
}

#[test]
fn the_status_bar_leaves_out_the_themes_name() {
	let shell = ShellIntegration::default();
	assert_eq!(status(Look::Harpia, &shell, false).1, "arara");
	assert_eq!(status(Look::Minimal, &shell, false).1, "100 × 30");
	assert_eq!(status(Look::Flat, &shell, false).1, "100 × 30  ·  arara");
}

#[test]
fn the_status_bar_still_warns_of_typing_into_every_pane() {
	let shell = ShellIntegration::default();
	let (_, right) = status(Look::Harpia, &shell, true);
	assert!(right.contains("broadcasting to all panes"), "{right}");
}

#[test]
fn a_config_without_a_style_opens_in_harpia_and_one_with_a_style_keeps_it() {
	assert_eq!(Preferences::parse("").chrome_style, Look::Harpia);
	assert_eq!(Preferences::default().chrome_style, Look::Harpia);
	for look in [Look::Harpia, Look::Minimal] {
		let text = format!("chrome_style = \"{}\"", look.name());
		assert_eq!(Preferences::parse(&text).chrome_style, look);
	}
	assert_eq!(
		Preferences::parse("chrome_style = \" HARPIA \"").chrome_style,
		Look::Harpia
	);
}

#[test]
fn every_look_has_a_name_of_its_own_that_reads_back() {
	for (index, look) in OFFERED.into_iter().enumerate() {
		let opens = match look {
			Look::Flat => Look::Harpia,
			look => look,
		};
		assert_eq!(Look::named(look.name()), Some(opens));
		for other in &OFFERED[index + 1..] {
			assert_ne!(look.name(), other.name());
		}
	}
}

#[test]
fn a_config_that_still_names_bevel_opens_in_harpia() {
	for text in ["\"bevel\"", "bevel", "\" Bevel \" # glossy"] {
		let preferences = Preferences::parse(&format!("chrome_style = {text}"));
		assert_eq!(preferences.chrome_style, Look::Harpia, "{text}");
	}
}

#[test]
fn a_program_is_named_by_its_file_alone() {
	for (command, name) in [
		("/bin/zsh", "zsh"),
		("-zsh", "zsh"),
		("fish", "fish"),
		("/opt/homebrew/bin/bash", "bash"),
		("C:\\Windows\\System32\\cmd.exe", "cmd"),
		("/home/me/.exe", ""),
		("", ""),
	] {
		assert_eq!(program_name(command), name, "{command}");
	}
}

#[test]
fn the_left_end_names_the_program_and_its_size() {
	let shell = ShellIntegration::default();
	assert_eq!(status(Look::Harpia, &shell, false).0, "zsh    100 × 30");
	assert_eq!(status(Look::Minimal, &shell, false).0, "arara");
	assert_eq!(status(Look::Flat, &shell, false).0, "arara");
}

#[test]
fn a_running_command_is_named_after_the_place() {
	let mut shell = ShellIntegration::default();
	shell.phase = Phase::Output;
	shell.command_line = Some("cargo test".to_owned());
	let (left, right) = status(Look::Harpia, &shell, false);
	assert_eq!(left, "zsh    100 × 30");
	assert_eq!(right, "arara  ·  running cargo test");
}
