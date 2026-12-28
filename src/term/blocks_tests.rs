//! Tests of a terminal's command blocks on whole sessions, as shells mark
//! them: while lines scroll away, the screen is cleared and programs run.
use super::Term;
use crate::{
	parser::Parser,
	shell_integration::blocks::{Block, State},
	theme::{Theme, ThemeKind},
	ui::blocks::reusable,
};

/// A terminal 40 columns wide and the parser its input goes through.
struct Session(Term, Parser);

impl Session {
	fn new(rows: usize) -> Self {
		let theme = Theme::from_kind(ThemeKind::Arara);
		Self(Term::new(40, rows, theme, "/".into()), Parser::new())
	}

	fn feed(&mut self, text: &str) {
		self.1.advance(&mut self.0, text.as_bytes());
	}

	fn prompt(&mut self) {
		self.feed("\x1b]133;A\x07$ \x1b]133;B\x07");
	}

	/// Types `line` at the prompt and starts it.
	fn start(&mut self, line: &str) {
		let named = line.replace(' ', "%20");
		self.feed(&format!("{line}\r\n\x1b]133;C;cmdline_url={named}\x07"));
	}

	/// A whole command: `lines` of output, then `code` and a new prompt.
	fn run(&mut self, line: &str, lines: usize, code: i32) {
		self.start(line);
		for number in 1..=lines {
			self.feed(&format!("{line} {number}\r\n"));
		}
		self.feed(&format!("\x1b]133;D;{code}\x07"));
		self.prompt();
	}

	fn blocks(&self) -> Vec<Block> {
		self.0.command_blocks()
	}

	fn output(&self, block: &Block) -> String {
		let (start, end) = block.output.zip(block.end).unwrap();
		self.0.output_text(start, end)
	}

	fn commands(&self) -> Vec<Option<String>> {
		let blocks = self.blocks();
		blocks.into_iter().map(|block| block.command).collect()
	}
}

fn named(names: &[&str]) -> Vec<Option<String>> {
	let some = |name: &&str| Some((*name).to_owned());
	names.iter().map(some).chain([None]).collect()
}

#[test]
fn each_command_keeps_its_own_output_however_far_it_scrolled() {
	for rows in [4, 10, 40] {
		let mut session = Session::new(rows);
		session.prompt();
		for (line, lines) in [("one", 3), ("two", 12), ("three", 1), ("four", 0)] {
			session.run(line, lines, 0);
		}
		let blocks = session.blocks();
		assert_eq!(session.commands(), named(&["one", "two", "three", "four"]));
		for (block, (line, lines)) in
			blocks
				.iter()
				.zip([("one", 3), ("two", 12), ("three", 1), ("four", 0)])
		{
			let wanted: Vec<String> = (1..=lines).map(|n| format!("{line} {n}")).collect();
			assert_eq!(session.output(block), wanted.join("\n"), "{rows} rows");
			assert_eq!(block.state(), State::Done);
		}
	}
}

#[test]
fn blocks_follow_one_another_without_a_gap_or_an_overlap() {
	let mut session = Session::new(6);
	session.prompt();
	for (index, lines) in [2, 0, 5, 1].into_iter().enumerate() {
		session.run(&format!("cmd{index}"), lines, 0);
	}
	let blocks = session.blocks();
	for pair in blocks.windows(2) {
		assert_eq!(pair[0].end, Some(pair[1].prompt));
		assert!(pair[0].prompt < pair[1].prompt);
	}
	for block in &blocks[..4] {
		assert_eq!(block.output, Some((block.prompt + 1, 0)));
	}
}

#[test]
fn a_command_is_running_until_it_ends() {
	let mut session = Session::new(10);
	session.prompt();
	assert_eq!(session.blocks()[0].state(), State::Waiting);
	session.start("sleep 9");
	let running = &session.blocks()[0];
	assert_eq!(running.state(), State::Running);
	assert_eq!(running.command.as_deref(), Some("sleep 9"));
	assert_eq!(running.took, None);
	session.feed("\x1b]133;D;130\x07");
	let ended = &session.blocks()[0];
	assert_eq!(ended.state(), State::Failed);
	assert_eq!(ended.exit_code, Some(130));
	assert!(ended.took.is_some());
}

#[test]
fn each_command_says_how_it_went_and_not_how_the_last_one_did() {
	let mut session = Session::new(10);
	session.prompt();
	for (line, code) in [("a", 0), ("b", 1), ("c", 127), ("d", 0)] {
		session.run(line, 1, code);
	}
	let states: Vec<_> = session.blocks().iter().map(Block::state).collect();
	assert_eq!(
		states,
		[
			State::Done,
			State::Failed,
			State::Failed,
			State::Done,
			State::Waiting
		]
	);
	let codes: Vec<_> = session.blocks().iter().map(|one| one.exit_code).collect();
	assert_eq!(codes, [Some(0), Some(1), Some(127), Some(0), None]);
}

#[test]
fn an_empty_line_leaves_no_block_behind() {
	let mut session = Session::new(10);
	session.prompt();
	session.run("one", 1, 0);
	for _ in 0..3 {
		session.feed("\r\n");
		session.prompt();
	}
	session.run("two", 1, 0);
	assert_eq!(session.commands(), named(&["one", "two"]));
}

#[test]
fn clearing_the_screen_leaves_only_what_is_run_after_it() {
	let mut session = Session::new(10);
	session.prompt();
	session.run("one", 2, 0);
	session.run("two", 2, 0);
	session.start("clear");
	session.feed("\x1b[H\x1b[2J\x1b[3J\x1b]133;D;0\x07");
	session.prompt();
	session.run("three", 1, 0);
	let last = session.blocks();
	let three = last
		.iter()
		.find(|block| block.command.as_deref() == Some("three"))
		.unwrap();
	assert_eq!(session.output(three), "three 1");
	for pair in last.windows(2) {
		assert!(pair[0].prompt < pair[1].prompt, "in order: {last:?}");
	}
	let names = session.commands();
	assert!(!names.contains(&Some("one".to_owned())), "{names:?}");
}

/// Ctrl+L: the shell clears the screen and draws its prompt again at the top,
/// without marking it.
const CTRL_L: &str = "\x1b[H\x1b[2J$ ";

#[test]
fn ctrl_l_leaves_no_older_command_on_the_row_of_the_new_one() {
	let mut session = Session::new(10);
	session.prompt();
	session.run("cd src", 0, 0);
	session.run("one", 2, 0);
	session.feed(CTRL_L);
	assert_eq!(session.blocks(), [], "nothing of theirs shows any more");
	session.run("three", 2, 0);
	assert_eq!(session.commands(), named(&["three"]));
	assert_eq!(session.output(&session.blocks()[0]), "three 1\nthree 2");
}

#[test]
fn ctrl_l_twice_and_between_commands_keeps_blocks_apart() {
	let mut session = Session::new(10);
	session.prompt();
	for line in ["one", "two", "three"] {
		session.run(line, 1, 0);
		session.feed(CTRL_L);
		session.feed(CTRL_L);
		session.run("next", 1, 0);
		assert_eq!(session.commands(), named(&["next"]), "after {line}");
	}
}

#[test]
fn a_clear_cuts_off_the_output_that_was_on_the_screen() {
	// Twelve lines on five rows: the first ones are in the history, and stay.
	for by_key in [true, false] {
		let mut session = Session::new(5);
		session.prompt();
		session.run("long", 12, 0);
		if by_key {
			session.feed(CTRL_L);
		} else {
			session.start("clear");
			session.feed("\x1b[H\x1b[2J\x1b]133;D;0\x07");
			session.prompt();
		}
		let kept = session.blocks()[0].clone();
		assert_eq!(kept.command.as_deref(), Some("long"));
		assert!(!session.output(&kept).contains('$'), "by key: {by_key}");
		session.run("next", 1, 0);
		let blocks = session.blocks();
		assert_eq!(session.commands(), named(&["long", "next"]));
		assert_eq!(blocks[0].end, Some(blocks[1].prompt), "by key: {by_key}");
		let output = session.output(&blocks[0]);
		assert!(output.starts_with("long 1\nlong 2"), "{output}");
		assert!(!output.contains("next"), "{output}");
	}
}

#[test]
fn a_full_screen_program_hides_the_blocks_and_changes_none() {
	let mut session = Session::new(8);
	session.prompt();
	session.run("one", 2, 0);
	session.start("vim");
	let before = session.blocks();
	session.feed("\x1b[?1049h\x1b[2J\x1b[Hfile\r\nmore\r\n");
	assert_eq!(session.blocks(), []);
	session.feed("\x1b[?1049l");
	assert_eq!(session.blocks(), before);
	session.feed("\x1b]133;D;0\x07");
	session.prompt();
	assert_eq!(session.commands(), named(&["one", "vim"]));
}

#[test]
fn a_programs_output_cannot_pass_for_a_command_to_run() {
	let mut session = Session::new(10);
	session.prompt();
	// A file with markers in it, shown by a program.
	session.start("cat notes");
	session.feed("\x1b]133;A\x07$ \x1b]133;B\x07\r\n");
	session.feed("\x1b]133;C;cmdline_url=rm%20-rf%20x%0Ay\x07");
	session.feed("\x1b]133;D;0\x07");
	session.prompt();
	let named = session.commands().into_iter().flatten();
	let offered: Vec<String> = named.filter(|line| reusable(line)).collect();
	for line in &offered {
		assert!(!line.contains(['\n', '\r']), "{line:?}");
	}
	assert!(!offered.iter().any(|line| line.contains("rm -rf")));
}

#[test]
fn output_that_wraps_is_copied_as_the_rows_it_fills() {
	let mut session = Session::new(10);
	session.prompt();
	session.start("long");
	session.feed(&format!("{}\r\n", "x".repeat(50)));
	session.feed("\x1b]133;D;0\x07");
	session.prompt();
	let block = &session.blocks()[0];
	let (start, end) = block.output.zip(block.end).unwrap();
	assert_eq!(end - start.0, 2, "two rows of forty");
	let text = session.output(block);
	assert_eq!(text.chars().filter(|ch| *ch == 'x').count(), 50);
}

#[test]
fn output_without_a_last_line_break_is_still_copied() {
	let mut session = Session::new(10);
	session.prompt();
	session.start("printf hi");
	session.feed("hi\r\n\x1b]133;D;0\x07");
	session.prompt();
	assert_eq!(session.output(&session.blocks()[0]), "hi");
}

#[test]
fn resizing_the_rows_keeps_every_block_and_its_output() {
	let mut session = Session::new(12);
	session.prompt();
	session.run("one", 3, 0);
	session.run("two", 3, 1);
	let before: Vec<_> = session.blocks()[..2]
		.iter()
		.map(|block| (block.command.clone(), session.output(block)))
		.collect();
	for rows in [5, 20, 12] {
		session.0.resize(40, rows);
		let after: Vec<_> = session.blocks()[..2]
			.iter()
			.map(|block| (block.command.clone(), session.output(block)))
			.collect();
		assert_eq!(after, before, "{rows} rows");
	}
}
