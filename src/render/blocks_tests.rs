//! Tests of the command blocks as drawn: colors that read in every theme,
//! and a partial redraw that leaves the same picture as a whole one.
use super::{
	blocks::{draw_blocks, state_color},
	chrome_scene_tests::{fonts, texts, themes},
	painter::Painter,
	scene::{Command, Scene},
};
use crate::{
	shell_integration::blocks::State,
	theme::{Theme, ThemeKind},
	ui::{
		blocks::{Action, Blocks, Word},
		contrast::{TEXT, UI, ratio},
	},
};

const SIZE: (usize, usize) = (300, 80);

fn word(row: usize, text: &str, hovered: bool) -> Word {
	Word {
		rect: (120, row * 20, 120, 20),
		row,
		text: text.to_owned(),
		action: Some((Action::Copy, row)),
		hovered,
	}
}

fn sample() -> Blocks {
	Blocks {
		rules: vec![(0, 40, 300, 1)],
		rails: vec![
			((4, 3, 2, 34), State::Done),
			((4, 43, 2, 34), State::Failed),
		],
		marks: vec![
			((287, 10, 10, 2), State::Done),
			((287, 50, 10, 2), State::Failed),
		],
		words: vec![word(0, "Copy output", false), word(2, "Use again", true)],
	}
}

fn scene(theme: &Theme, rows: Option<&[bool]>) -> Scene {
	let mut scene = Scene::new(SIZE.0, SIZE.1);
	draw_blocks(&mut scene, &mut fonts(), &sample(), (theme, 12.0), rows);
	scene
}

#[test]
fn what_blocks_say_reads_in_every_theme() {
	for theme in themes() {
		let name = theme.kind.name();
		for command in &scene(&theme, None).commands {
			if let Command::Text { text, color, .. } = command {
				let seen = ratio(*color, theme.bg);
				// A theme whose own text falls short can say it no better.
				let least = TEXT.min(ratio(theme.fg, theme.bg));
				assert!(seen >= least - 0.01, "{name}: {text} at {seen:.2}");
			}
		}
		for state in [State::Running, State::Failed] {
			let seen = ratio(state_color(&theme, state), theme.bg);
			assert!(seen >= UI, "{name}: {state:?} at {seen:.2}");
		}
	}
}

#[test]
fn a_failure_stands_out_from_what_went_well() {
	for theme in themes() {
		let [done, failed] = [State::Done, State::Failed].map(|state| state_color(&theme, state));
		assert_ne!(done, failed, "{}", theme.kind.name());
		let (quiet, loud) = (ratio(done, theme.bg), ratio(failed, theme.bg));
		assert!(loud > quiet, "{}: {loud:.2} {quiet:.2}", theme.kind.name());
	}
}

#[test]
fn words_under_the_pointer_are_in_the_full_text_color() {
	let theme = Theme::from_kind(ThemeKind::Arara);
	let scene = scene(&theme, None);
	let color = |wanted: &str| {
		scene.commands.iter().find_map(|command| match command {
			Command::Text { text, color, .. } if text == wanted => Some(*color),
			_ => None,
		})
	};
	assert_eq!(color("Use again"), Some(theme.fg));
	assert_ne!(color("Copy output"), Some(theme.fg));
}

#[test]
fn only_rows_drawn_again_get_their_words_again() {
	let theme = Theme::from_kind(ThemeKind::Arara);
	let said = |rows: &[bool]| {
		let drawn = scene(&theme, Some(rows));
		let said = texts(&drawn).into_iter().map(str::to_owned);
		said.collect::<Vec<_>>()
	};
	assert_eq!(said(&[true, false, false, false]), ["Copy output"]);
	assert_eq!(said(&[false, true, true, true]), ["Use again"]);
	assert_eq!(said(&[false; 4]), [""; 0]);
	assert_eq!(said(&[]), [""; 0], "fewer rows than blocks");
}

#[test]
fn redrawing_any_rows_leaves_the_picture_of_a_whole_frame() {
	let paint = |pixels: &mut Vec<u32>, scene: &Scene| {
		let mut painter = Painter::new(pixels, SIZE.0, SIZE.1);
		scene.replay(&mut painter, &mut fonts());
	};
	for kind in [ThemeKind::Arara, ThemeKind::AraraLight, ThemeKind::Nord] {
		let theme = Theme::from_kind(kind);
		let mut whole = vec![theme.bg; SIZE.0 * SIZE.1];
		paint(&mut whole, &scene(&theme, None));
		for mask in 0..16usize {
			let rows: Vec<bool> = (0..4).map(|row| mask >> row & 1 == 1).collect();
			let mut again = whole.clone();
			for row in (0..4).filter(|&row| rows[row]) {
				again[row * 20 * SIZE.0..(row + 1) * 20 * SIZE.0].fill(theme.bg);
			}
			paint(&mut again, &scene(&theme, Some(&rows)));
			assert!(again == whole, "{}: rows {rows:?}", kind.name());
		}
	}
}
