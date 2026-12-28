//! The commands a terminal has run, each a block from its prompt to the end
//! of its output, read back from the OSC 133 markers.
use std::time::Duration;

use super::{Phase, ShellIntegration};

/// How a block's command is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum State {
	/// The prompt waits for a command.
	Waiting,
	Running,
	/// It ended, and as far as the shell said, well.
	Done,
	Failed,
}

/// One command: absolute rows, as in [`super::markers::Marker`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Block {
	/// The first row of its prompt.
	pub prompt: usize,
	/// The row its command line starts on.
	pub input: usize,
	/// Where its output starts, once it runs.
	pub output: Option<(usize, usize)>,
	/// The row its output ended on (exclusive), once it finished.
	pub end: Option<usize>,
	pub exit_code: Option<i32>,
	pub took: Option<Duration>,
	/// Its command line, when the shell said it.
	pub command: Option<String>,
}

impl Block {
	fn at(prompt: usize) -> Self {
		Self {
			prompt,
			input: prompt,
			output: None,
			end: None,
			exit_code: None,
			took: None,
			command: None,
		}
	}

	pub(crate) fn state(&self) -> State {
		match (self.output, self.end, self.exit_code) {
			(None, ..) => State::Waiting,
			(Some(_), None, _) => State::Running,
			(Some(_), Some(_), None | Some(0)) => State::Done,
			(Some(_), Some(_), Some(_)) => State::Failed,
		}
	}
}

/// Leaves of `blocks` what is above absolute `row`: from there on, something
/// else was written over them.
fn cut(blocks: &mut Vec<Block>, row: usize) {
	blocks.retain(|block| block.prompt < row);
	for block in blocks {
		block.end = block.end.map(|end| end.min(row));
	}
}

impl ShellIntegration {
	/// The commands on or above absolute row `cursor`, oldest first. A
	/// screen cleared under older ones leaves out those it wrote over.
	pub(crate) fn blocks(&self, cursor: usize) -> Vec<Block> {
		let mut blocks: Vec<Block> = Vec::new();
		for marker in &self.markers {
			let row = marker.row;
			if marker.phase == Phase::Prompt {
				let waits = |block: &Block| block.output.is_none();
				blocks.pop_if(|last| waits(last));
				cut(&mut blocks, row);
				blocks.push(Block::at(row));
				continue;
			}
			let Some(block) = blocks.last_mut() else {
				continue;
			};
			match marker.phase {
				Phase::Command if block.output.is_none() => block.input = row.max(block.prompt),
				Phase::Output if block.output.is_none() => {
					block.output = Some((row, marker.col));
					block.command.clone_from(&marker.command);
					// The prompt was drawn again higher up (Ctrl+L).
					if row <= block.prompt {
						block.prompt = row.saturating_sub(1);
						block.input = block.prompt;
						let top = block.prompt;
						let moved = blocks.pop();
						cut(&mut blocks, top);
						blocks.extend(moved);
					}
				}
				Phase::Finished if block.output.is_some() && block.end.is_none() => {
					block.end = Some(row);
					(block.exit_code, block.took) = (marker.exit_code, marker.took);
				}
				_ => {}
			}
		}
		// A prompt that waits below the cursor was drawn again at the cursor.
		let moved = |block: &mut Block| block.output.is_none() && block.prompt > cursor;
		if blocks.pop_if(moved).is_some() {
			cut(&mut blocks, cursor);
		}
		blocks.retain(|block| block.prompt <= cursor);
		blocks
	}
}
