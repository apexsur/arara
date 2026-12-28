//! Tests of exactly where a block's rule, rail, mark and words go, as the
//! grid scrolls, the scale and the margins change and lines are forgotten.
use super::blocks::{Action, Blocks, Place, blocks, note, reusable};
use crate::shell_integration::blocks::{Block, State};
use std::time::Duration;

const AWAY: (f64, f64) = (-1.0, -1.0);
/// The width of every character of a word.
const LETTER: usize = 6;

/// Ten rows of eighty columns from line 100 on, the last of 200 kept.
fn place() -> Place {
	Place {
		origin: (20, 50),
		cell: (10, 20),
		cols: 80,
		rows: 10,
		top_line: 100,
		oldest: 0,
		newest: 199,
		margin: 20,
		right: 840,
		scale: 1,
	}
}

fn block(prompt: usize, output: Option<usize>, end: Option<usize>) -> Block {
	Block {
		prompt,
		input: prompt,
		output: output.map(|row| (row, 0)),
		end,
		exit_code: end.map(|_| 0),
		took: end.map(|_| Duration::from_millis(12)),
		command: Some("ls".to_owned()),
	}
}

fn done(prompt: usize, end: usize) -> Block {
	block(prompt, Some(prompt + 1), Some(end))
}

fn lay_at(found: &[Block], place: Place, used: usize, pointer: (f64, f64)) -> Blocks {
	let width = |text: &str| text.chars().count() * LETTER;
	blocks(found, place, |_| used, width, pointer)
}

fn lay(found: &[Block], place: Place) -> Blocks {
	lay_at(found, place, 10, AWAY)
}

fn labels(laid: &Blocks) -> Vec<&str> {
	laid.words.iter().map(|word| word.text.as_str()).collect()
}

#[test]
fn a_blocks_parts_are_where_they_were_drawn_for() {
	let laid = lay(&[done(102, 105)], place());
	assert_eq!(laid.rules, [(0, 90, 840, 1)], "over its prompt's row");
	let rail = (4, 93, 2, 54);
	assert_eq!(
		laid.rails,
		[(rail, State::Done)],
		"three rows, less its ends"
	);
	// Line 102 of 200 on 200 pixels, 10 wide, 3 from the window's edge.
	assert_eq!(laid.marks, [((827, 152, 10, 2), State::Done)]);
	let places: Vec<_> = laid.words.iter().map(|word| word.rect).collect();
	assert_eq!(
		places,
		[
			(812 - 5 * LETTER, 90, 5 * LETTER, 20),
			(766 - 11 * LETTER, 90, 11 * LETTER, 20),
			(684 - 9 * LETTER, 90, 9 * LETTER, 20),
		]
	);
	assert_eq!(labels(&laid), ["12 ms", "Copy output", "Use again"]);
}

#[test]
fn a_rail_shows_the_part_of_its_block_that_does() {
	for (prompt, end, top, rows) in [
		(100, 103, 0, 3),
		(104, 110, 4, 6),
		(104, 150, 4, 6),
		(90, 103, 0, 3),
		(50, 150, 0, 10),
		(109, 110, 9, 1),
	] {
		let laid = lay(&[done(prompt, end)], place());
		let rail = (4, 50 + top * 20 + 3, 2, rows * 20 - 6);
		assert_eq!(laid.rails, [(rail, State::Done)], "{prompt} to {end}");
	}
	for (prompt, end) in [(90, 100), (110, 120), (0, 3)] {
		let laid = lay(&[done(prompt, end)], place());
		assert_eq!(laid.rails, [], "{prompt} to {end}");
		assert_eq!(laid.words, [], "{prompt} to {end}");
		assert_eq!(laid.marks.len(), 1, "still on the map");
	}
}

#[test]
fn a_rule_shows_with_its_prompt_and_never_on_the_first_row() {
	for (prompt, y) in [
		(99, None),
		(100, None),
		(101, Some(70)),
		(109, Some(230)),
		(110, None),
	] {
		let laid = lay(&[done(prompt, prompt + 2)], place());
		let rules: Vec<_> = laid.rules.iter().map(|rule| rule.1).collect();
		assert_eq!(rules, Vec::from_iter(y), "{prompt}");
	}
}

#[test]
fn a_block_whose_end_is_its_prompt_still_has_a_row() {
	let laid = lay(&[done(103, 103)], place());
	assert_eq!(laid.rails[0].0, (4, 113, 2, 14));
	assert_eq!(
		labels(&laid),
		["12 ms", "Use again"],
		"and no output to copy"
	);
}

#[test]
fn a_prompt_of_two_lines_puts_the_words_beside_what_was_typed() {
	let typed_below = Block {
		input: 104,
		..done(103, 107)
	};
	let laid = lay(&[typed_below], place());
	assert!(laid.words.iter().all(|word| word.row == 4));
	assert_eq!(laid.rules, [(0, 110, 840, 1)], "the rule is over both");
	assert_eq!(laid.words[1].action, Some((Action::Copy, 103)));
}

#[test]
fn a_command_scrolled_off_keeps_its_rail_and_loses_its_words() {
	let laid = lay(&[done(98, 104)], place());
	assert_eq!(laid.rails.len(), 1);
	assert_eq!(laid.words, []);
	assert_eq!(laid.rules, []);
}

#[test]
fn marks_go_down_the_window_in_the_order_the_commands_ran() {
	let found: Vec<Block> = (0..20).map(|at| done(at * 10, at * 10 + 9)).collect();
	let laid = lay(&found, place());
	let tops: Vec<usize> = laid.marks.iter().map(|mark| mark.0.1).collect();
	let wanted: Vec<usize> = (0..20).map(|at| 50 + at * 10).collect();
	assert_eq!(tops, wanted);
}

#[test]
fn the_last_mark_stays_over_the_grids_bottom() {
	let laid = lay(&[done(199, 200)], place());
	let (_, y, _, h) = laid.marks[0].0;
	assert!(y + h <= 50 + 200, "{y}");
}

#[test]
fn marks_do_not_move_while_scrolling() {
	let found = [done(20, 30), done(102, 110), block(190, Some(191), None)];
	let marks = |top_line| {
		lay(
			&found,
			Place {
				top_line,
				..place()
			},
		)
		.marks
	};
	let first = marks(0);
	assert_eq!(first.len(), 3);
	for top_line in [50, 100, 190] {
		assert_eq!(marks(top_line), first, "{top_line}");
	}
}

#[test]
fn forgotten_lines_leave_the_map_to_those_that_remain() {
	let found = [done(20, 30), done(150, 160)];
	let laid = lay(
		&found,
		Place {
			oldest: 100,
			..place()
		},
	);
	assert_eq!(laid.marks.len(), 1);
	// Half way through the hundred lines left.
	assert_eq!(laid.marks[0].0.1, 50 + 101);
}

#[test]
fn a_waiting_prompt_has_a_rule_and_nothing_else() {
	let laid = lay(&[block(105, None, None)], place());
	assert_eq!(laid.rules.len(), 1);
	assert_eq!((laid.rails.len(), laid.marks.len()), (0, 0));
	assert_eq!(laid.words, []);
}

#[test]
fn a_running_command_can_be_used_again_but_not_copied() {
	let laid = lay(&[block(105, Some(106), None)], place());
	assert_eq!(labels(&laid), ["running", "Use again"]);
	assert_eq!(laid.words[0].action, None);
	assert_eq!(laid.words[1].action, Some((Action::Reuse, 105)));
	assert_eq!(laid.rails[0].1, State::Running);
	assert_eq!(laid.rails[0].0.3, 5 * 20 - 6, "to the last line there is");
}

#[test]
fn a_command_with_no_output_has_nothing_to_copy() {
	for (output, end, offered) in [
		(Some(104), Some(104), false),
		(Some(104), Some(105), true),
		(Some(104), None, false),
	] {
		let laid = lay(&[block(103, output, end)], place());
		let copy = labels(&laid).contains(&Action::Copy.label());
		assert_eq!(copy, offered, "{output:?} to {end:?}");
	}
}

#[test]
fn a_command_the_shell_did_not_name_is_not_offered_again() {
	for (command, offered) in [
		(None, false),
		(Some(""), false),
		(Some("  \t "), false),
		(Some("ls"), true),
		(Some("échó ❯"), true),
		(Some("rm -r x\n"), false),
		(Some("a\u{1b}[31m"), false),
		(Some("a\u{7f}"), false),
		(Some("a\u{9b}m"), false),
	] {
		let found = Block {
			command: command.map(str::to_owned),
			..done(103, 105)
		};
		let laid = lay(&[found], place());
		let again = labels(&laid).contains(&Action::Reuse.label());
		assert_eq!(again, offered, "{command:?}");
		assert_eq!(command.is_some_and(reusable), offered, "{command:?}");
	}
}

#[test]
fn words_leave_one_by_one_as_the_line_grows() {
	// Where each word starts, in cells from the grid's left, less the two
	// cells kept clear.
	let shown = |used| labels(&lay_at(&[done(103, 105)], place(), used, AWAY)).len();
	for (used, count) in [
		(0, 3),
		(59, 3),
		(60, 2),
		(66, 2),
		(67, 1),
		(74, 1),
		(75, 0),
		(80, 0),
	] {
		assert_eq!(shown(used), count, "{used} columns used");
	}
	let mut before = 3;
	for used in 0..=80 {
		assert!(shown(used) <= before, "{used}");
		before = shown(used);
	}
}

#[test]
fn each_row_is_asked_for_its_own_text() {
	let found = [done(101, 103), done(103, 105), done(105, 107)];
	let width = |text: &str| text.chars().count() * LETTER;
	// The middle command's line is full.
	let used = |row: usize| if row == 3 { 80 } else { 5 };
	let laid = blocks(&found, place(), used, width, AWAY);
	let rows: Vec<usize> = laid.words.iter().map(|word| word.row).collect();
	assert_eq!(rows, [1, 1, 1, 5, 5, 5]);
}

#[test]
fn only_a_word_that_does_something_is_lit_and_only_one() {
	let found = [done(101, 103), done(104, 106)];
	let laid = lay(&found, place());
	for (index, word) in laid.words.iter().enumerate() {
		let (x, y, w, h) = word.rect;
		let middle = ((x + w / 2) as f64, (y + h / 2) as f64);
		let under = lay_at(&found, place(), 10, middle);
		let lit: Vec<usize> = (0..under.words.len())
			.filter(|&at| under.words[at].hovered)
			.collect();
		let wanted = word.action.map(|_| index);
		assert_eq!(lit, Vec::from_iter(wanted), "{}", word.text);
		assert_eq!(under.action_at(middle), word.action, "{}", word.text);
	}
}

#[test]
fn a_press_answers_up_to_a_words_edges() {
	let laid = lay(&[done(103, 105)], place());
	let word = &laid.words[1];
	let (x, y, w, h) = word.rect;
	let [x, y, w, h] = [x, y, w, h].map(|at| at as f64);
	for (point, on) in [
		((x, y), true),
		((x + w - 0.5, y + h - 0.5), true),
		((x - 0.5, y), false),
		((x + w, y), false),
		((x, y - 0.5), false),
		((x, y + h), false),
	] {
		let found = laid.action_at(point);
		assert_eq!(found, on.then_some((Action::Copy, 103)), "{point:?}");
	}
}

#[test]
fn a_narrow_margin_drops_rails_and_marks_but_no_rule() {
	for (margin, scale, roomy) in [
		(8, 1, true),
		(7, 1, false),
		(0, 1, false),
		(16, 2, true),
		(15, 2, false),
	] {
		let place = Place {
			margin,
			scale,
			..place()
		};
		let laid = lay(&[done(103, 105)], place);
		assert_eq!(laid.rails.len(), usize::from(roomy), "{margin} at {scale}x");
		assert_eq!(laid.marks.len(), usize::from(roomy), "{margin} at {scale}x");
		assert_eq!(laid.rules.len(), 1);
		assert_eq!(laid.words.len(), 3);
	}
}

#[test]
fn a_mark_is_no_wider_than_its_margin_leaves_it() {
	for (margin, wide) in [(8, 2), (12, 6), (16, 10), (40, 10)] {
		let laid = lay(&[done(103, 105)], Place { margin, ..place() });
		let (x, _, w, h) = laid.marks[0].0;
		assert_eq!((w, h), (wide, 2), "{margin}");
		assert_eq!(x + w + 3, 840, "three from the window's edge");
	}
}

#[test]
fn rules_get_thicker_only_with_whole_pixels() {
	for (scale, thick) in [(1, 1), (2, 1), (3, 2), (4, 2)] {
		let laid = lay(&[done(103, 105)], Place { scale, ..place() });
		assert_eq!(laid.rules[0].3, thick, "{scale}");
	}
}

#[test]
fn a_failed_command_says_so_everywhere_it_shows() {
	let failed = Block {
		exit_code: Some(2),
		..done(103, 105)
	};
	let laid = lay(std::slice::from_ref(&failed), place());
	assert_eq!(laid.rails[0].1, State::Failed);
	assert_eq!(laid.marks[0].1, State::Failed);
	assert_eq!(laid.words[0].text, "exit 2 · 12 ms");
	assert_eq!(note(&failed).as_deref(), Some("exit 2 · 12 ms"));
}

#[test]
fn a_stamp_changes_with_anything_drawn() {
	let base = lay(&[done(103, 105)], place());
	assert_eq!(base.stamp(), base.clone().stamp());
	let failed = Block {
		exit_code: Some(1),
		..done(103, 105)
	};
	let (x, y, ..) = base.words[1].rect;
	let others = [
		lay(&[done(103, 106)], place()),
		lay(&[done(102, 105)], place()),
		lay(&[failed], place()),
		lay_at(&[done(103, 105)], place(), 10, (x as f64, y as f64)),
		lay_at(&[done(103, 105)], place(), 80, AWAY),
		Blocks::default(),
	];
	for (index, other) in others.iter().enumerate() {
		assert_ne!(other.stamp(), base.stamp(), "{index}");
	}
}

#[test]
fn no_two_words_share_a_place_after_the_prompt_moved_up() {
	use crate::shell_integration::ShellIntegration;
	// `cd` at the top, another command below, Ctrl+L, then one more.
	let mut shell = ShellIntegration::default();
	for (letter, row) in [
		("A", 100),
		("C", 101),
		("D", 101),
		("A", 101),
		("C", 102),
		("D", 104),
		("A", 104),
		("C", 101),
		("D", 106),
		("A", 106),
	] {
		let params: [&[u8]; 3] = [b"133", letter.as_bytes(), b"cmdline_url=ls"];
		shell.record(&params, row, 0, std::time::Instant::now());
	}
	let laid = lay(&shell.blocks(106), place());
	assert_eq!(labels(&laid).len(), 3, "{:?}", labels(&laid));
	for (at, word) in laid.words.iter().enumerate() {
		for other in &laid.words[at + 1..] {
			let apart = other.rect.0 + other.rect.2 <= word.rect.0;
			assert!(word.row != other.row || apart, "{word:?} {other:?}");
		}
	}
}

/// Two commands with output, the pointer on `Copy output` of the first.
fn on_copy(pointer: Option<(f64, f64)>) -> Blocks {
	let found = [done(102, 105), done(105, 108)];
	let (x, y, wide, high) = lay(&found, place()).words[1].rect;
	let middle = ((x + wide / 2) as f64, (y + high / 2) as f64);
	lay_at(&found, place(), 10, pointer.unwrap_or(middle))
}

#[test]
fn the_word_that_copied_says_so_and_no_other() {
	let mut laid = on_copy(None);
	let before = laid.clone();
	assert!(laid.say_copied(102));
	let wanted = ["12 ms", "Copied", "Use again"];
	assert_eq!(labels(&laid)[..3], wanted);
	assert_eq!(labels(&laid)[3..], ["12 ms", "Copy output", "Use again"]);
	assert_ne!(laid.stamp(), before.stamp(), "so it is drawn");
	for (now, then) in laid.words.iter().zip(&before.words) {
		assert_eq!(
			(now.rect, now.action),
			(then.rect, then.action),
			"nothing moves"
		);
	}
}

#[test]
fn copied_goes_away_with_the_pointer_and_with_the_block() {
	let mut away = on_copy(Some(AWAY));
	assert!(!away.say_copied(102), "the pointer left");
	assert_eq!(labels(&away)[1], "Copy output");
	let mut other = on_copy(None);
	assert!(!other.say_copied(105), "the pointer is on another block's");
	assert!(!other.say_copied(7), "a block that is gone");
	assert_eq!(other, on_copy(None));
	assert!(!Blocks::default().say_copied(102));
}
