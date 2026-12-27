//! Tests of what a press on a block's words sends and copies, on terminals
//! fed what a shell prints, and of the Settings rows that turn them on.
use super::{
	blocks::{reuse_bytes, used_columns},
	settings_hit::{SettingsPage, SettingsTarget, settings_target},
	settings_pen_tests::record,
	settings_rows_tests::editor,
	settings_view::{BLOCKS_ROW, FINISH_ROW, MIN_SIZE, ROW_HEIGHT, compose_layout_settings},
};
use crate::{
	config::Preferences,
	parser::Parser,
	shell_integration::{Phase, blocks::State},
	term::{Frame, Term},
	theme::{Theme, ThemeKind},
	ui::harpia::Finish,
};

/// A terminal that ran `echo hi` and a command that failed, at a prompt.
const SESSION: &str = "\x1b]133;A\x07$ \x1b]133;B\x07echo hi\r\n\
	\x1b]133;C;cmdline_url=echo%20hi\x07hi  \r\nthere\r\n\x1b]133;D;0\x07\
	\x1b]133;A\x07$ \x1b]133;B\x07nope\r\n\
	\x1b]133;C;cmdline_url=nope\x07not found\r\n\x1b]133;D;127\x07\
	\x1b]133;A\x07$ \x1b]133;B\x07";

fn term(rows: usize, input: &str) -> Term {
	let mut term = Term::new(40, rows, Theme::from_kind(ThemeKind::Arara), "/".into());
	Parser::new().advance(&mut term, input.as_bytes());
	term
}

#[test]
fn a_terminals_blocks_copy_their_own_output_only() {
	// With all on screen, and with the first lines scrolled into history.
	for rows in [12, 3] {
		let term = term(rows, SESSION);
		let blocks = term.command_blocks();
		let states: Vec<State> = blocks.iter().map(|block| block.state()).collect();
		assert_eq!(states, [State::Done, State::Failed, State::Waiting]);
		let text = |index: usize| {
			let (start, end) = blocks[index].output.zip(blocks[index].end).unwrap();
			term.output_text(start, end)
		};
		assert_eq!(
			(text(0).as_str(), text(1).as_str()),
			("hi\nthere", "not found")
		);
		assert_eq!(term.last_command_output().as_deref(), Some("not found"));
	}
}

#[test]
fn a_full_screen_program_shows_no_blocks_until_it_ends() {
	let mut term = term(12, SESSION);
	let before = term.command_blocks();
	Parser::new().advance(&mut term, b"\x1b[?1049h");
	assert!(term.command_blocks().is_empty());
	Parser::new().advance(&mut term, b"\x1b[?1049l");
	assert_eq!(term.command_blocks(), before);
}

#[test]
fn a_command_is_put_back_at_the_prompt_and_not_run() {
	let blocks = term(12, SESSION).command_blocks();
	let at = |mode| reuse_bytes(&blocks, blocks[0].prompt, mode);
	assert_eq!(
		at((Phase::Command, false)).as_deref(),
		Some(&b"echo hi"[..])
	);
	let bracketed = at((Phase::Command, true)).unwrap();
	assert_eq!(bracketed, b"\x1b[200~echo hi\x1b[201~");
	for sent in [at((Phase::Command, false)), at((Phase::Command, true))] {
		let sent = sent.unwrap();
		assert!(!sent.contains(&b'\r') && !sent.contains(&b'\n'), "{sent:?}");
	}
}

#[test]
fn nothing_is_typed_into_a_program_or_for_a_block_that_is_gone() {
	let blocks = term(12, SESSION).command_blocks();
	for phase in [
		Phase::Unknown,
		Phase::Prompt,
		Phase::Output,
		Phase::Finished,
	] {
		let sent = reuse_bytes(&blocks, blocks[0].prompt, (phase, true));
		assert_eq!(sent, None, "{phase:?}");
	}
	assert_eq!(reuse_bytes(&blocks, 999, (Phase::Command, true)), None);
	let waiting = blocks[2].prompt;
	assert_eq!(reuse_bytes(&blocks, waiting, (Phase::Command, true)), None);
}

#[test]
fn a_command_line_with_control_characters_is_never_typed() {
	for line in ["rm%0Als", "a%0Db", "x%1B%5B201~y", "%07"] {
		let input = format!(
			"\x1b]133;A\x07\x1b]133;B\x07x\r\n\x1b]133;C;cmdline_url={line}\x07\
			\x1b]133;D;0\x07\x1b]133;A\x07\x1b]133;B\x07"
		);
		let blocks = term(12, &input).command_blocks();
		assert!(blocks[0].command.is_some(), "{line}");
		for bracketed in [false, true] {
			let sent = reuse_bytes(&blocks, blocks[0].prompt, (Phase::Command, bracketed));
			assert_eq!(sent, None, "{line}");
		}
	}
}

#[test]
fn a_row_is_used_up_to_its_last_character() {
	let mut frame = Frame::default();
	term(4, "ab  c\r\n\r\n世").snapshot(&mut frame);
	assert_eq!([0, 1, 3].map(|row| used_columns(&frame, row)), [5, 0, 0]);
	assert!(used_columns(&frame, 2) >= 1);
	term(4, &"x".repeat(40)).snapshot(&mut frame);
	assert_eq!(used_columns(&frame, 0), 40);
}

fn click(x: usize, row: usize) -> Option<SettingsTarget> {
	settings_target((x, row + 20), (760, 640), 1, SettingsPage::Layout)
}

#[test]
fn the_layout_page_turns_blocks_on_and_off() {
	assert_eq!(click(720, BLOCKS_ROW), Some(SettingsTarget::ToggleBlocks));
	let mut editor = editor();
	assert!(!editor.preferences.blocks);
	for on in [true, false, true] {
		editor.choose(SettingsTarget::ToggleBlocks);
		assert_eq!(editor.preferences.blocks, on);
		let saved = crate::config::updated("blocks = false\n", &editor.saved_values());
		assert_eq!(Preferences::parse(&saved).blocks, on, "{saved}");
	}
}

#[test]
fn every_finish_can_be_picked_and_is_saved() {
	let mut found: Vec<Finish> = Vec::new();
	for x in 0..760 {
		if let Some(SettingsTarget::SetFinish(finish)) = click(x, FINISH_ROW)
			&& found.last() != Some(&finish)
		{
			found.push(finish);
		}
	}
	assert_eq!(found, Finish::ALL, "left to right");
	let mut editor = editor();
	for finish in Finish::ALL {
		editor.choose(SettingsTarget::SetFinish(finish));
		let saved = crate::config::updated("", &editor.saved_values());
		assert_eq!(Preferences::parse(&saved).finish, finish, "{saved}");
	}
}

#[test]
fn both_rows_clear_the_footer_and_say_what_they_are() {
	const { assert!(FINISH_ROW + ROW_HEIGHT <= MIN_SIZE.1 - 52) };
	for width in [360, 390, 760] {
		let commands = record(1, |pen, p, style| {
			(p.width, p.height) = (width, 640);
			compose_layout_settings(&editor(), style, p, pen)
		});
		let said = super::settings_pen_tests::texts(&commands);
		let labels = [
			"Command blocks",
			"Finish",
			"Steel",
			"Line",
			"Soft",
			"Contrast",
		];
		for label in labels {
			let count = said.iter().filter(|text| text.0 == label).count();
			assert_eq!(count, 1, "{label} at {width}");
		}
	}
}
