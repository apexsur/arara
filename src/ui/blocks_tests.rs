//! Tests of how command blocks are laid over the grid.
use super::blocks::{Action, Blocks, Place, blocks, note, reusable, time};
use crate::shell_integration::blocks::{Block, State};
use std::time::Duration;

const AWAY: (f64, f64) = (-1.0, -1.0);

fn place() -> Place {
	Place {
		origin: (16, 60),
		cell: (10, 20),
		cols: 80,
		rows: 10,
		top_line: 100,
		oldest: 100,
		newest: 109,
		margin: 16,
		right: 832,
		scale: 1,
	}
}

/// A finished command: its prompt, end and exit code.
fn ran(prompt: usize, end: usize, code: i32) -> Block {
	Block {
		prompt,
		input: prompt,
		output: Some((prompt + 1, 0)),
		end: Some(end),
		exit_code: Some(code),
		took: Some(Duration::from_millis(6)),
		command: Some("make".to_owned()),
	}
}

fn waiting(prompt: usize) -> Block {
	Block {
		output: None,
		end: None,
		exit_code: None,
		took: None,
		command: None,
		..ran(prompt, prompt, 0)
	}
}

/// Lays `found` out with every row's text `used` columns wide and every
/// character of a word 6 pixels.
fn lay(found: &[Block], place: Place, used: usize) -> Blocks {
	blocks(
		found,
		place,
		|_| used,
		|text| text.chars().count() * 6,
		AWAY,
	)
}

fn words(laid: &Blocks) -> Vec<&str> {
	laid.words.iter().map(|word| word.text.as_str()).collect()
}

#[test]
fn times_are_said_in_the_unit_they_are_felt_in() {
	for (millis, said) in [
		(0, "<1 ms"),
		(1, "1 ms"),
		(999, "999 ms"),
		(1000, "1.0 s"),
		(4260, "4.2 s"),
		(59_990, "59.9 s"),
		(60_000, "1m 00s"),
		(187_000, "3m 07s"),
		(3_599_999, "59m 59s"),
		(3_600_000, "1h 00m"),
		(7_500_000, "2h 05m"),
	] {
		assert_eq!(time(Duration::from_millis(millis)), said);
	}
	assert_eq!(time(Duration::from_micros(900)), "<1 ms");
}

#[test]
fn a_note_says_what_failed_and_how_long_it_took() {
	assert_eq!(note(&ran(0, 2, 0)).as_deref(), Some("6 ms"));
	assert_eq!(note(&ran(0, 2, 127)).as_deref(), Some("exit 127 · 6 ms"));
	assert_eq!(note(&waiting(0)), None);
	let running = Block {
		end: None,
		..ran(0, 0, 0)
	};
	assert_eq!(note(&running).as_deref(), Some("running"));
	let untimed = Block {
		took: None,
		..ran(0, 2, 1)
	};
	assert_eq!(note(&untimed).as_deref(), Some("exit 1"));
}

#[test]
fn a_rule_goes_above_every_prompt_but_the_top_rows() {
	let laid = lay(
		&[ran(100, 103, 0), ran(103, 105, 1), waiting(105)],
		place(),
		9,
	);
	assert_eq!(laid.rules, [(0, 120, 832, 1), (0, 160, 832, 1)]);
}

#[test]
fn a_rail_runs_from_a_commands_prompt_to_its_end() {
	let laid = lay(
		&[ran(100, 103, 0), ran(103, 105, 1), waiting(105)],
		place(),
		9,
	);
	let rails = [
		((4, 63, 2, 54), State::Done),
		((4, 123, 2, 34), State::Failed),
	];
	assert_eq!(laid.rails, rails, "none beside the waiting prompt");
}

#[test]
fn a_rail_is_cut_to_the_rows_that_show() {
	let mut place = place();
	(place.oldest, place.newest) = (0, 300);
	let bottom = place.origin.1 + place.rows * place.cell.1;
	// Starts above, ends below, and wholly outside on either side.
	let found = [
		ran(10, 20, 0),
		ran(90, 104, 0),
		ran(106, 200, 1),
		ran(250, 260, 0),
	];
	let laid = lay(&found, place, 9);
	assert_eq!(laid.rails.len(), 2);
	for &((_, y, _, h), _) in &laid.rails {
		assert!(y >= place.origin.1 && y + h <= bottom, "{y} {h}");
	}
	assert_eq!(laid.rails[0].0.1, place.origin.1 + 3);
	assert_eq!(laid.rails[1].0.1 + laid.rails[1].0.3, bottom - 3);
}

#[test]
fn a_running_commands_rail_reaches_the_last_line() {
	let running = Block {
		end: None,
		..ran(104, 0, 0)
	};
	let laid = lay(&[running], place(), 9);
	assert_eq!(laid.rails[0], ((4, 143, 2, 6 * 20 - 6), State::Running));
}

#[test]
fn words_line_up_from_the_right_on_the_commands_own_row() {
	let laid = lay(&[ran(102, 104, 0)], place(), 9);
	assert_eq!(words(&laid), ["6 ms", "Copy output", "Use again"]);
	let right = 16 + 80 * 10;
	assert_eq!(laid.words[0].rect, (right - 8 - 24, 100, 24, 20));
	for two in laid.words.windows(2) {
		assert_eq!(two[1].rect.0 + two[1].rect.2 + 16, two[0].rect.0);
		assert_eq!(two[1].rect.1, two[0].rect.1);
	}
	assert!(laid.words.iter().all(|word| word.row == 2));
}

#[test]
fn words_never_touch_the_text_and_leave_from_the_left() {
	let mut last = 4;
	for used in 0..=80 {
		let laid = lay(&[ran(102, 104, 3)], place(), used);
		let text_end = 16 + used * 10;
		for word in &laid.words {
			assert!(word.rect.0 >= text_end + 20, "{used}: {word:?}");
		}
		assert!(laid.words.len() <= last, "{used} columns");
		last = laid.words.len();
		let all = ["exit 3 · 6 ms", "Copy output", "Use again"];
		assert_eq!(words(&laid), all[..last], "{used} columns");
	}
	assert_eq!(last, 0, "none on a full row");
}

#[test]
fn only_what_can_be_done_is_offered() {
	let quiet = Block {
		output: Some((103, 0)),
		..ran(102, 103, 0)
	};
	assert_eq!(
		words(&lay(&[quiet], place(), 9)),
		["6 ms", "Use again"],
		"no output"
	);
	let unnamed = Block {
		command: None,
		..ran(102, 104, 0)
	};
	assert_eq!(words(&lay(&[unnamed], place(), 9)), ["6 ms", "Copy output"]);
	let running = Block {
		end: None,
		..ran(102, 104, 0)
	};
	assert_eq!(
		words(&lay(&[running], place(), 9)),
		["running", "Use again"]
	);
	assert_eq!(words(&lay(&[waiting(102)], place(), 9)), [""; 0]);
}

#[test]
fn a_command_that_would_act_on_the_terminal_is_not_offered_again() {
	for good in ["ls", "echo 'a;b'", "grep é *.rs | wc -l"] {
		assert!(reusable(good), "{good}");
	}
	for bad in [
		"",
		"  ",
		"ls\n",
		"a\rb",
		"\x1b[201~rm",
		"x\x07",
		"a\tb",
		"\u{9b}31m",
	] {
		assert!(!reusable(bad), "{bad:?}");
	}
}

#[test]
fn a_press_finds_the_words_it_is_on_and_their_block() {
	let laid = lay(&[ran(100, 102, 0), ran(102, 104, 0)], place(), 9);
	for word in &laid.words {
		let (x, y, w, h) = word.rect;
		let (left, top) = (x as f64, y as f64);
		let (right, bottom) = ((x + w - 1) as f64, (y + h - 1) as f64);
		for point in [(left, top), (right, bottom)] {
			assert_eq!(laid.action_at(point), word.action, "{word:?}");
		}
		assert_eq!(laid.action_at((left - 1.0, top)), None);
		assert_eq!(laid.action_at((right + 1.0, bottom)), None);
	}
	let blocks: Vec<_> = laid.words.iter().filter_map(|word| word.action).collect();
	let each = [100, 102].map(|at| [(Action::Copy, at), (Action::Reuse, at)]);
	assert_eq!(blocks, each.concat());
	assert_eq!(laid.action_at(AWAY), None);
}

#[test]
fn only_words_that_do_something_light_up_under_the_pointer() {
	let found = [ran(102, 104, 0)];
	let plain = lay(&found, place(), 9);
	for (index, word) in plain.words.iter().enumerate() {
		let at = (word.rect.0 as f64 + 1.0, word.rect.1 as f64 + 1.0);
		let laid = blocks(&found, place(), |_| 9, |text| text.chars().count() * 6, at);
		let lit: Vec<bool> = laid.words.iter().map(|word| word.hovered).collect();
		let expected = |other| other == index && word.action.is_some();
		assert_eq!(lit, (0..3).map(expected).collect::<Vec<_>>());
		assert_eq!(laid.stamp() != plain.stamp(), word.action.is_some());
	}
}

#[test]
fn marks_sit_beside_their_commands_while_everything_fits() {
	let laid = lay(
		&[ran(100, 103, 0), ran(103, 105, 1), waiting(105)],
		place(),
		9,
	);
	let marks = [
		((819, 70, 10, 2), State::Done),
		((819, 130, 10, 2), State::Failed),
	];
	assert_eq!(laid.marks, marks);
}

#[test]
fn marks_map_the_whole_history_onto_the_window() {
	let mut place = place();
	(place.oldest, place.top_line, place.newest) = (0, 990, 999);
	let found: Vec<Block> = (0..100).map(|n| ran(n * 10, n * 10 + 5, 0)).collect();
	let laid = lay(&found, place, 9);
	assert_eq!(laid.marks.len(), 100, "those scrolled away too");
	let bottom = place.origin.1 + place.rows * place.cell.1;
	let tops: Vec<usize> = laid.marks.iter().map(|mark| mark.0.1).collect();
	assert!(tops.is_sorted());
	assert!(tops[0] >= place.origin.1 && tops[99] + 2 <= bottom);
	// Half way through the history is half way down.
	assert_eq!(tops[50], place.origin.1 + 100);
}

#[test]
fn commands_whose_lines_are_gone_leave_nothing() {
	let mut place = place();
	place.oldest = 101;
	assert_eq!(
		lay(&[ran(50, 60, 1), ran(100, 101, 0)], place, 9),
		Blocks::default()
	);
}

#[test]
fn a_window_without_margins_keeps_the_words_and_drops_the_rails() {
	for margin in 0..8 {
		let place = Place { margin, ..place() };
		let laid = lay(&[ran(102, 104, 1)], place, 9);
		assert!(laid.rails.is_empty() && laid.marks.is_empty(), "{margin}");
		assert_eq!((laid.rules.len(), laid.words.len()), (1, 3), "{margin}");
	}
	let narrow = Place {
		margin: 8,
		right: 824,
		..place()
	};
	let laid = lay(&[ran(102, 104, 1)], narrow, 9);
	let ((x, _, w, _), _) = laid.marks[0];
	assert!(w > 0 && x >= 816 && x + w <= 824, "{x} {w}");
	let ((x, _, w, _), _) = laid.rails[0];
	assert!(x >= 8 && x + w < 16, "beside the text: {x} {w}");
}

#[test]
fn everything_grows_with_the_scale() {
	let twice = Place {
		origin: (32, 120),
		cell: (20, 40),
		margin: 32,
		right: 1664,
		scale: 2,
		..place()
	};
	let found = [ran(100, 103, 0), ran(103, 105, 1)];
	let (one, two) = (lay(&found, place(), 9), lay(&found, twice, 9));
	let double = |(x, y, w, h): (usize, usize, usize, usize)| (2 * x, 2 * y, 2 * w, 2 * h);
	for (a, b) in one.rails.iter().zip(&two.rails) {
		assert_eq!((double(a.0), a.1), *b);
	}
	for (a, b) in one.marks.iter().zip(&two.marks) {
		assert_eq!((double(a.0), a.1), *b);
	}
}

#[test]
fn the_stamp_tells_two_layouts_apart() {
	let base = lay(&[ran(102, 104, 0)], place(), 9);
	assert_eq!(base.stamp(), lay(&[ran(102, 104, 0)], place(), 9).stamp());
	for other in [ran(103, 104, 0), ran(102, 105, 0), ran(102, 104, 1)] {
		assert_ne!(base.stamp(), lay(&[other], place(), 9).stamp());
	}
}
