//! Tests of the Settings pages Harpia rearranged: every row and card where
//! it was designed, and what a click in each row does from end to end.
use super::{
	settings_hit::{LAYOUT_TOGGLES, SettingsPage, SettingsTarget, settings_target},
	settings_pen_tests::{record_in, texts},
	settings_rows_tests::editor,
	settings_view::{
		BLOCKS_ROW, BOTTOM_BAR_ROW, CHROME_STYLE_ROW, CHROME_STYLES, COMPACT_TABS_ROW, FINISH_ROW,
		FRAME_ROW, NEW_TAB_BUTTON_ROW, PADDING_ROW, PANE_ROWS, ROW_HEIGHT, SETTINGS_BUTTON_ROW,
		SHORTCUT_ROWS, SHOW_TABS_ROW, VERTICAL_TABS_ROW, compose_layout_settings,
		compose_main_settings, compose_shortcuts,
	},
};
use crate::{
	input::shortcuts::ShortcutAction,
	render::scene::{Command, Rect},
	theme::ThemeKind,
	ui::{
		bevel::Look,
		harpia::{Finish, PANEL},
	},
};

const HEIGHT: usize = 640;

/// The page's cards, each as its top and its bottom.
fn cards(commands: &[Command], width: usize) -> Vec<(usize, usize)> {
	let card = |command: &Command| match *command {
		Command::RoundRect((12, y, w, h), PANEL, _) if w == width - 24 => Some((y, y + h)),
		_ => None,
	};
	commands.iter().filter_map(card).collect()
}

fn layout(look: Look, width: usize) -> Vec<Command> {
	let mut model = editor();
	model.preferences.chrome_style = look;
	record_in((width, HEIGHT), 1, |pen, p, mut style| {
		style.look = look;
		compose_layout_settings(&model, style, p, pen);
	})
}

fn main_page(look: Look, width: usize, theme: ThemeKind) -> Vec<Command> {
	let mut model = editor();
	model.theme = theme;
	record_in((width, HEIGHT), 1, |pen, p, mut style| {
		style.look = look;
		compose_main_settings(&model, style, p, pen);
	})
}

fn shortcuts(rows: &[(ShortcutAction, usize)], look: Look) -> Vec<Command> {
	let model = editor();
	record_in((700, HEIGHT), 1, |pen, p, mut style| {
		style.look = look;
		let page = ("Shortcuts", "Click to change.", rows);
		compose_shortcuts(&model, page, style, p, pen, &|_, _, _, _| false);
	})
}

/// The top of the text `label`.
fn top_of(commands: &[Command], label: &str) -> usize {
	let found = texts(commands).into_iter().find(|(text, _)| text == label);
	found.unwrap_or_else(|| panic!("{label} is not drawn")).1.1
}

#[test]
fn the_layout_pages_rows_are_a_stride_apart_in_two_groups() {
	let tabs = [
		SHOW_TABS_ROW,
		VERTICAL_TABS_ROW,
		NEW_TAB_BUTTON_ROW,
		SETTINGS_BUTTON_ROW,
		BOTTOM_BAR_ROW,
		COMPACT_TABS_ROW,
	];
	let window = [
		PADDING_ROW,
		BLOCKS_ROW,
		FRAME_ROW,
		CHROME_STYLE_ROW,
		FINISH_ROW,
	];
	for group in [&tabs[..], &window] {
		for pair in group.windows(2) {
			assert_eq!(pair[1] - pair[0], ROW_HEIGHT);
		}
	}
	assert!(window[0] >= tabs[5] + ROW_HEIGHT, "with a gap between");
}

#[test]
fn the_layout_page_has_its_two_groups_on_two_cards() {
	for width in [390, 520, 700, 900] {
		let commands = layout(Look::Harpia, width);
		let found = cards(&commands, width);
		assert_eq!(found, [(95, 338), (343, 546)], "{width}");
		assert_eq!(cards(&layout(Look::Minimal, width), width), []);
	}
	let [first, second] = [(95, 338), (343, 546)];
	for row in [SHOW_TABS_ROW, COMPACT_TABS_ROW] {
		assert!(first.0 <= row && row + ROW_HEIGHT <= first.1, "{row}");
	}
	for row in [PADDING_ROW, FINISH_ROW] {
		assert!(second.0 <= row && row + ROW_HEIGHT <= second.1, "{row}");
	}
}

#[test]
fn every_layout_row_says_what_it_changes() {
	let commands = layout(Look::Harpia, 700);
	for (row, label) in [
		(COMPACT_TABS_ROW, "Compact tabs"),
		(BOTTOM_BAR_ROW, "Show bottom bar"),
		(BLOCKS_ROW, "Command blocks"),
		(FINISH_ROW, "Finish"),
		(PADDING_ROW, "Padding"),
	] {
		let top = top_of(&commands, label);
		assert!((row..row + ROW_HEIGHT).contains(&top), "{label} at {top}");
	}
	for name in ["Steel", "Line", "Soft", "Contrast"] {
		let top = top_of(&commands, name);
		assert!((FINISH_ROW..FINISH_ROW + ROW_HEIGHT).contains(&top));
	}
	for name in ["Harpia", "Minimal"] {
		let top = top_of(&commands, name);
		assert!((CHROME_STYLE_ROW..CHROME_STYLE_ROW + ROW_HEIGHT).contains(&top));
	}
}

#[test]
fn the_styles_left_to_choose_are_the_quiet_ones() {
	assert_eq!(CHROME_STYLES, [Look::Harpia, Look::Minimal]);
	assert!(CHROME_STYLES.iter().all(|look| look.quiet()));
	for gone in ["Flat", "Bevel", "Glossy"] {
		let named = texts(&layout(Look::Harpia, 700))
			.into_iter()
			.any(|(text, _)| text == gone);
		assert!(!named, "{gone}");
	}
}

/// What a click at each pixel across `row` does, without repeats.
fn across(page: SettingsPage, width: usize, row: usize) -> Vec<Option<SettingsTarget>> {
	let at = |x| settings_target((x, row + ROW_HEIGHT / 2), (width, HEIGHT), 1, page);
	let mut found: Vec<_> = (0..width).map(at).collect();
	found.dedup();
	found
}

#[test]
fn a_switchs_row_does_one_thing_and_only_at_its_right_end() {
	for width in [390, 700] {
		for (row, target) in LAYOUT_TOGGLES {
			let found = across(SettingsPage::Layout, width, row);
			assert_eq!(found, [None, Some(target), None], "{row} on {width}");
		}
	}
}

#[test]
fn a_choices_row_offers_each_name_once_from_left_to_right() {
	for width in [390, 520, 700, 900] {
		let finishes = Finish::ALL.map(|finish| Some(SettingsTarget::SetFinish(finish)));
		let found = across(SettingsPage::Layout, width, FINISH_ROW);
		assert_eq!(found[0], None);
		assert_eq!(found[1..5], finishes, "{width}");
		assert_eq!(found[5..], [None]);
		let styles = CHROME_STYLES.map(|look| Some(SettingsTarget::SetChromeStyle(look)));
		let found = across(SettingsPage::Layout, width, CHROME_STYLE_ROW);
		assert_eq!(found[1..3], styles, "{width}");
	}
}

#[test]
fn choosing_a_finish_or_the_blocks_changes_that_alone() {
	for finish in Finish::ALL {
		let mut model = editor();
		let before = model.preferences;
		model.choose(SettingsTarget::SetFinish(finish));
		assert_eq!(model.preferences.finish, finish);
		assert_eq!(model.preferences.chrome_style, before.chrome_style);
		assert_eq!(model.preferences.blocks, before.blocks);
	}
	let mut model = editor();
	assert!(!model.preferences.blocks, "off until asked for");
	for on in [true, false, true] {
		model.choose(SettingsTarget::ToggleBlocks);
		assert_eq!(model.preferences.blocks, on);
	}
}

#[test]
fn a_shortcut_pages_card_holds_its_rows_with_a_rule_between_each() {
	for rows in [&SHORTCUT_ROWS[..], &PANE_ROWS] {
		let commands = shortcuts(rows, Look::Harpia);
		let (first, last) = (rows[0].1, rows[rows.len() - 1].1);
		assert_eq!(cards(&commands, 700), [(first - 4, last + ROW_HEIGHT + 4)]);
		let ruled = |y: usize| {
			commands
				.iter()
				.any(|command| matches!(*command, Command::Rect((24, top, 652, 1), _) if top == y))
		};
		assert!(!ruled(first - 2), "none over the first");
		for &(action, row) in &rows[1..] {
			assert!(ruled(row - 2), "{action:?}");
		}
	}
}

#[test]
fn a_shortcuts_label_is_level_with_its_key() {
	let commands = shortcuts(&SHORTCUT_ROWS, Look::Harpia);
	for (action, row) in SHORTCUT_ROWS {
		assert_eq!(top_of(&commands, action.label()), row + 8, "{action:?}");
	}
	let commands = shortcuts(&SHORTCUT_ROWS, Look::Minimal);
	for (action, row) in SHORTCUT_ROWS {
		assert_eq!(top_of(&commands, action.label()), row + 10, "{action:?}");
	}
}

#[test]
fn appearance_is_three_cards_that_keep_apart_at_every_width() {
	for width in [360, 390, 430, 520, 700, 900] {
		for theme in [ThemeKind::Arara, ThemeKind::CatppuccinMocha] {
			let commands = main_page(Look::Harpia, width, theme);
			let found = cards(&commands, width);
			assert_eq!(found.len(), 3, "{width}");
			for pair in found.windows(2) {
				assert!(pair[0].1 < pair[1].0, "{pair:?} on {width}");
			}
			let last = found[2].1;
			assert!(last <= HEIGHT - 60, "{last} clears the footer on {width}");
		}
	}
}

#[test]
fn the_theme_is_credited_beside_its_label_where_there_is_room() {
	let line = ThemeKind::CatppuccinMocha.credit().line();
	let level = |width| {
		let commands = main_page(Look::Harpia, width, ThemeKind::CatppuccinMocha);
		let credit = texts(&commands)
			.into_iter()
			.find(|(text, _)| line.starts_with(text.trim_end_matches('…')) && text.len() > 5);
		let (_, (_, y)) = credit.unwrap_or_else(|| panic!("no credit on {width}"));
		y == top_of(&commands, "Color theme")
	};
	assert!(level(900));
	assert!(!level(300), "under it on a narrow page");
}

#[test]
fn the_page_is_called_appearance_in_the_quiet_looks() {
	for (look, title) in [
		(Look::Harpia, "Appearance"),
		(Look::Minimal, "Appearance"),
		(Look::Flat, "Settings"),
	] {
		let commands = main_page(look, 700, ThemeKind::Arara);
		assert_eq!(texts(&commands)[0].0, title, "{look:?}");
	}
}

#[test]
fn harpias_buttons_have_their_names_in_the_middle() {
	let commands = main_page(Look::Harpia, 700, ThemeKind::Arara);
	let buttons: Vec<Rect> = commands
		.iter()
		.filter_map(|command| match *command {
			Command::Button(rect @ (.., 32), ..) => Some(rect),
			_ => None,
		})
		.collect();
	assert_eq!(buttons.len(), 2, "Choose and Clear");
	let found = texts(&commands);
	for (x, y, w, h) in buttons {
		let (label, (left, top)) = found
			.iter()
			.find(|(_, at)| (x..x + w).contains(&at.0) && (y..y + h).contains(&at.1))
			.unwrap();
		let mut wide = 0;
		record_in((700, HEIGHT), 1, |pen, _, _| wide = pen.width(label, 0.72));
		let (before, after) = (left - x, x + w - left - wide);
		assert!(before.abs_diff(after) <= 1, "{label}: {before} and {after}");
		assert!(*top > y && *top < y + h / 2, "{label}");
	}
}
