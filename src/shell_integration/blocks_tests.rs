//! Tests of reading commands back from their markers.
use super::{
	ShellIntegration,
	blocks::{Block, State},
};
use std::time::{Duration, Instant};

/// A shell fed `marks`: the marker and its options, its row, and the
/// milliseconds passed when it came.
fn shell(marks: &[(&str, usize, u64)]) -> ShellIntegration {
	let (start, mut shell) = (Instant::now(), ShellIntegration::default());
	for &(kind, row, at) in marks {
		let mut params: Vec<&[u8]> = vec![b"133"];
		params.extend(kind.split(';').map(str::as_bytes));
		shell.record(&params, row, 0, start + Duration::from_millis(at));
	}
	shell
}

/// The blocks of `marks` as `(prompt, end, state)`, the cursor far below.
fn spans(marks: &[(&str, usize, u64)]) -> Vec<(usize, Option<usize>, State)> {
	let blocks = shell(marks).blocks(usize::MAX);
	let span = |block: &Block| (block.prompt, block.end, block.state());
	blocks.iter().map(span).collect()
}

#[test]
fn a_session_reads_back_as_one_block_a_command() {
	let marks = [
		("D;0", 0, 0),
		("A", 0, 0),
		("B", 0, 0),
		("C;cmdline_url=echo%20hi", 1, 100),
		("D;0", 2, 140),
		("A", 2, 140),
		("B", 2, 140),
		("C;cmdline_url=fastfetch", 3, 200),
		("D;127", 4, 206),
		("A", 4, 206),
		("B", 4, 206),
	];
	let blocks = shell(&marks).blocks(4);
	assert_eq!(blocks.len(), 3);
	let echo = Block {
		prompt: 0,
		input: 0,
		output: Some((1, 0)),
		end: Some(2),
		exit_code: Some(0),
		took: Some(Duration::from_millis(40)),
		command: Some("echo hi".to_owned()),
	};
	assert_eq!(blocks[0], echo);
	assert_eq!(blocks[1].state(), State::Failed);
	assert_eq!(blocks[1].exit_code, Some(127));
	assert_eq!(blocks[1].took, Some(Duration::from_millis(6)));
	assert_eq!(blocks[1].command.as_deref(), Some("fastfetch"));
	assert_eq!(blocks[2].state(), State::Waiting);
	assert_eq!((blocks[2].output, blocks[2].end), (None, None));
}

#[test]
fn a_command_without_an_end_is_running() {
	let marks = [("A", 0, 0), ("B", 0, 0), ("C", 1, 0)];
	assert_eq!(spans(&marks), [(0, None, State::Running)]);
}

#[test]
fn a_shell_that_names_no_exit_code_is_taken_to_have_done_well() {
	let marks = [("A", 0, 0), ("C", 1, 0), ("D", 3, 9)];
	assert_eq!(spans(&marks), [(0, Some(3), State::Done)]);
}

#[test]
fn an_error_the_shell_names_fails_the_block_only_with_a_code() {
	let marks = [("A", 0, 0), ("C", 1, 0), ("D;0;err=7", 3, 9)];
	assert_eq!(spans(&marks), [(0, Some(3), State::Failed)]);
}

#[test]
fn a_prompt_drawn_again_takes_the_place_of_the_one_that_never_ran() {
	let marks = [("A", 0, 0), ("B", 0, 0), ("A", 1, 0), ("B", 1, 0)];
	assert_eq!(spans(&marks), [(1, None, State::Waiting)]);
}

#[test]
fn a_prompt_of_two_lines_is_told_from_the_line_typed_on() {
	let blocks = shell(&[("A", 5, 0), ("B", 6, 0), ("C", 7, 0), ("D;0", 9, 0)]).blocks(9);
	assert_eq!((blocks[0].prompt, blocks[0].input), (5, 6));
	assert_eq!(blocks[0].output, Some((7, 0)));
}

#[test]
fn commands_written_over_after_a_clear_are_left_out() {
	// Two commands, then `clear` puts the prompt back at the top.
	let marks = [
		("A", 0, 0),
		("C", 1, 0),
		("D;0", 2, 0),
		("A", 2, 0),
		("C", 3, 0),
		("D;0", 0, 0),
		("A", 0, 0),
	];
	assert_eq!(spans(&marks), [(0, None, State::Waiting)]);
}

#[test]
fn a_prompt_moved_up_by_ctrl_l_takes_its_command_along() {
	// The shell redraws its prompt without saying so: output starts above
	// the row the prompt was marked on.
	let marks = [("A", 9, 0), ("B", 9, 0), ("C", 1, 0), ("D;0", 4, 0)];
	assert_eq!(spans(&marks), [(0, Some(4), State::Done)]);
	assert_eq!(shell(&marks).blocks(4)[0].input, 0);
}

#[test]
fn rows_below_the_cursor_hold_no_blocks() {
	let marks = [("A", 0, 0), ("C", 1, 0), ("D;0", 5, 0), ("A", 5, 0)];
	let shell = shell(&marks);
	assert_eq!(shell.blocks(5).len(), 2);
	assert_eq!(shell.blocks(4).len(), 1);
	assert_eq!(shell.blocks(1).len(), 1);
	assert_eq!(shell.blocks(1)[0].end, Some(1), "written over from there");
	assert_eq!(shell.blocks(0), [], "the prompt is where it was");
}

#[test]
fn output_and_ends_without_a_prompt_are_nobodys() {
	assert_eq!(spans(&[("C", 1, 0), ("D;0", 2, 0)]), []);
	assert_eq!(spans(&[("D;1", 2, 0)]), []);
	// A second end changes nothing about the first.
	let marks = [("A", 0, 0), ("C", 1, 0), ("D;0", 2, 0), ("D;9", 3, 0)];
	assert_eq!(spans(&marks), [(0, Some(2), State::Done)]);
}

#[test]
fn marks_set_by_hand_split_no_block() {
	let mut shell = shell(&[("A", 0, 0), ("C", 1, 0)]);
	shell.set_mark(2, 0);
	assert_eq!(shell.blocks(9).len(), 1);
	assert_eq!(shell.blocks(9)[0].state(), State::Running);
}

#[test]
fn old_commands_are_forgotten_and_the_rest_stay_whole() {
	let rows = 0..400;
	let marks: Vec<(&str, usize, u64)> = rows
		.flat_map(|n| [("A", n, 0), ("B", n, 0), ("C", n + 1, 0), ("D;0", n + 1, 0)])
		.collect();
	let blocks = shell(&marks).blocks(usize::MAX);
	assert!((200..400).contains(&blocks.len()), "{}", blocks.len());
	assert_eq!(blocks.last().unwrap().prompt, 399);
	assert!(blocks.iter().all(|block| block.state() == State::Done));
	assert!(blocks.windows(2).all(|two| two[0].prompt < two[1].prompt));
}

#[test]
fn a_command_line_too_long_to_keep_is_dropped_but_not_its_block() {
	for (length, kept) in [(4096, true), (4097, false)] {
		let start = format!("C;cmdline_url={}", "x".repeat(length));
		let blocks = shell(&[("A", 0, 0), (&start, 1, 0), ("D;0", 2, 0)]).blocks(2);
		assert_eq!(blocks[0].command.is_some(), kept, "{length} bytes");
		assert_eq!(blocks[0].state(), State::Done);
	}
}
