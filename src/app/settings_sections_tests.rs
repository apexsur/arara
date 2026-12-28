//! Tests of the Diagnostics page's section buttons and cards, and of the
//! Fonts page's list, as Harpia lays them out on every width.
use super::{
	settings_diagnostics::{
		CONTENT_TOP, DEVICE_TOP, FACT_STRIDE, FEATURES_TOP, FONT_STRIDE, HEADING_GAP, PROCESS_ROW,
		PROCESS_TOP, ROW, compose_diagnostics, diagnostics_target, page_colors,
	},
	settings_diagnostics_tests::{busy, sample},
	settings_harpia::card_ground,
	settings_hit::SettingsTarget,
	settings_pen_tests::{STYLE, record_in, texts},
	settings_processes::{PROGRAM_ROW, table_end},
};
use crate::{
	render::{
		painter::ButtonStyle,
		scene::{Command, Rect},
	},
	theme::{Theme, ThemeKind},
	ui::{
		bevel::Look,
		contrast::{TEXT, ratio},
		diagnostics::{Diagnostics, Drawing, Reason},
		diagnostics_page::Section,
		harpia::{PANEL, groove},
	},
};

const HEIGHT: usize = 640;

fn style(theme: &Theme) -> ButtonStyle {
	ButtonStyle {
		look: Look::Harpia,
		background: theme.bg,
		..STYLE
	}
}

fn page(diagnostics: &Diagnostics, section: Section, width: usize) -> Vec<Command> {
	let theme = Theme::from_kind(ThemeKind::Arara);
	let style = style(&theme);
	let colors = page_colors(&theme, style);
	record_in((width, HEIGHT), 1, |pen, p, _| {
		let away = |_: usize, _: usize, _: usize, _: usize| false;
		compose_diagnostics(diagnostics, section, "", &colors, style, p, pen, &away);
	})
}

fn data() -> Diagnostics {
	busy(Drawing::Software(Reason::Asked), 3)
}

/// The cards on a page, each as its top and its bottom.
fn cards(commands: &[Command], width: usize) -> Vec<(usize, usize)> {
	let card = |command: &Command| match *command {
		Command::RoundRect((12, y, w, h), PANEL, _) if w == width - 24 => Some((y, y + h)),
		_ => None,
	};
	commands.iter().filter_map(card).collect()
}

fn focusable(commands: &[Command]) -> Vec<Rect> {
	let focus = |command: &Command| match *command {
		Command::Focusable(rect) => Some(rect),
		_ => None,
	};
	commands.iter().filter_map(focus).collect()
}

#[test]
fn the_sections_stand_side_by_side_and_shrink_together_on_a_phone() {
	for (width, wide) in [(900, 104), (520, 104), (390, 79), (360, 72), (320, 62)] {
		let commands = page(&data(), Section::Graphics, width);
		let buttons = &focusable(&commands)[..Section::ALL.len()];
		for (index, &rect) in buttons.iter().enumerate() {
			let left = 24 + index * (wide + 8);
			assert_eq!(rect, (left, 76, wide, 32), "{index} on {width}");
		}
		let (x, _, w, _) = buttons[Section::ALL.len() - 1];
		assert!(x + w <= width - 24, "{width}");
	}
}

#[test]
fn a_press_on_a_section_shows_it_at_every_width() {
	for width in [320, 360, 390, 520, 900] {
		let commands = page(&data(), Section::Log, width);
		let buttons = focusable(&commands);
		for (section, (x, y, w, h)) in Section::ALL.into_iter().zip(buttons) {
			for point in [(x, y), (x + w / 2, y + h / 2), (x + w - 1, y + h - 1)] {
				let found = diagnostics_target(point, (width, HEIGHT), 1);
				assert_eq!(found, Some(SettingsTarget::Section(section)), "{width}");
			}
			assert_eq!(diagnostics_target((x + w, y), (width, HEIGHT), 1), None);
		}
	}
}

#[test]
fn every_sections_name_is_whole_in_its_button() {
	for width in [360, 390, 520, 900] {
		let commands = page(&data(), Section::Graphics, width);
		let buttons = focusable(&commands);
		let found = texts(&commands);
		for (section, (x, y, w, h)) in Section::ALL.into_iter().zip(buttons) {
			let inside = |at: (usize, usize)| (x..x + w).contains(&at.0) && (y..y + h).contains(&at.1);
			let named = found
				.iter()
				.any(|(text, at)| text == section.label() && inside(*at));
			assert!(named, "{} on {width}", section.label());
		}
	}
}

#[test]
fn graphics_has_its_features_and_its_device_on_two_cards() {
	for facts in [1, 2, 5] {
		let mut data = data();
		data.facts = vec![("Device", "a card".into()); facts];
		let commands = page(&data, Section::Graphics, 900);
		let device = DEVICE_TOP + HEADING_GAP - 4;
		assert_eq!(
			cards(&commands, 900),
			[
				(FEATURES_TOP, FEATURES_TOP + 5 * ROW),
				(device, device + facts * FACT_STRIDE + 10)
			]
		);
	}
}

#[test]
fn processes_and_fonts_have_one_card_as_long_as_their_rows() {
	let commands = page(&data(), Section::Processes, 900);
	let programs = data().processes.shells[0].programs.len();
	let bottom = PROCESS_TOP + 2 * PROCESS_ROW + programs * PROGRAM_ROW;
	assert_eq!(cards(&commands, 900), [(PROCESS_TOP - 5, bottom)]);
	let commands = page(&data(), Section::Fonts, 900);
	let [(top, bottom)] = cards(&commands, 900)[..] else {
		panic!("one card");
	};
	assert_eq!(top, CONTENT_TOP + HEADING_GAP);
	assert_eq!((bottom - top) % FONT_STRIDE, 0, "whole rows");
	assert!(bottom > top);
}

#[test]
fn a_cut_trees_card_ends_with_its_last_row_at_every_scale() {
	let mut data = data();
	let programs = &mut data.processes.shells[0].programs;
	*programs = programs.iter().cycle().take(200).cloned().collect();
	let end = table_end(&data.processes, HEIGHT).unwrap();
	let theme = Theme::from_kind(ThemeKind::Arara);
	for scale in [1, 2, 3] {
		let style = ButtonStyle {
			scale,
			..style(&theme)
		};
		let colors = page_colors(&theme, style);
		let commands = record_in((900, HEIGHT), scale, |pen, p, _| {
			let away = |_: usize, _: usize, _: usize, _: usize| false;
			compose_diagnostics(&data, Section::Processes, "", &colors, style, p, pen, &away);
		});
		let cards: Vec<Rect> = (commands.iter())
			.filter_map(|command| match *command {
				Command::RoundRect(rect, round, _) if round == PANEL * scale => Some(rect),
				_ => None,
			})
			.collect();
		let top = PROCESS_TOP - 5;
		let card = [12, top, 876, end - top].map(|side| side * scale);
		assert_eq!(cards, [card.into()], "x{scale}");
	}
}

#[test]
fn what_is_empty_or_the_log_gets_no_card() {
	let empty = sample(Drawing::Software(Reason::Asked), 0);
	assert_eq!(cards(&page(&empty, Section::Processes, 900), 900), []);
	for data in [empty, data()] {
		assert_eq!(cards(&page(&data, Section::Log, 900), 900), []);
	}
}

#[test]
fn the_pages_colors_are_made_for_the_cards_they_lie_on() {
	for kind in [ThemeKind::Arara, ThemeKind::AraraLight, ThemeKind::Nord] {
		let theme = Theme::from_kind(kind);
		let colors = page_colors(&theme, style(&theme));
		let card = card_ground(theme.bg);
		for (what, color) in [
			("accelerated", colors.accelerated),
			("limited", colors.limited),
			("software", colors.software),
		] {
			assert!(ratio(color, card) >= 3.0, "{kind:?}: {what}");
		}
		assert!(ratio(colors.muted, groove(theme.bg).bottom) >= TEXT);
		assert_eq!(colors.well, groove(theme.bg).bottom, "{kind:?}");
		assert_ne!(colors.border, colors.well, "{kind:?}");
	}
}
