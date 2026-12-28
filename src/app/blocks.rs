//! Command blocks in the window: laid out for the frame about to be drawn,
//! and what a press on their words does.
use super::{draw::UiFont, *};
use crate::{
	input::paste::paste_bytes,
	render::{blocks::draw_blocks, pen::Pen, scene::paint},
	shell_integration::{Phase, blocks::Block},
	term::Frame,
	ui::{
		blocks::{Action, Blocks, Place, blocks, reusable},
		ui_font::text_width,
	},
};

/// How many columns of visible `row` of `frame` hold text.
pub(super) fn used_columns(frame: &Frame, row: usize) -> usize {
	let cells = frame.row(row);
	(cells.iter().rposition(|cell| cell.ch != ' ')).map_or(0, |last| last + 1)
}

/// What puts the command of the block at absolute row `prompt` back at the
/// prompt, for the user to look at and run: a command line comes from the
/// program's output, so it is never run by itself. `None` unless the shell
/// is reading a command.
pub(super) fn reuse_bytes(
	blocks: &[Block],
	prompt: usize,
	(phase, bracketed): (Phase, bool),
) -> Option<Vec<u8>> {
	let block = blocks.iter().find(|block| block.prompt == prompt)?;
	let command = block.command.as_deref().filter(|line| reusable(line))?;
	(phase == Phase::Command).then(|| paste_bytes(command, bracketed))
}

impl App {
	/// Whether blocks are drawn: a tab split into panes keeps its room.
	fn shows_blocks(&self) -> bool {
		self.preferences.blocks && !self.is_split()
	}

	/// Lays out the blocks of the frame just copied.
	pub(super) fn lay_out_blocks(&mut self) {
		if !self.shows_blocks() {
			self.blocks = Blocks::default();
			return;
		}
		let (found, oldest) = {
			let term = self.active_term();
			(term.command_blocks(), term.history_base)
		};
		let scale = self.scale();
		let px = block_px(self.ui_font(scale));
		let (area, frame) = (self.focused_rect(), &self.frame);
		// pr-check: window glue: the window's sizes, for the tested layout
		let place = Place {
			origin: (area.x, area.y),
			cell: (self.cw, self.ch),
			cols: frame.cols,
			rows: frame.rows,
			top_line: frame.top_line,
			oldest,
			newest: frame.top_line + frame.scroll_offset + frame.rows.saturating_sub(1),
			margin: self.margin,
			right: (self.width as usize).saturating_sub(self.border + self.sides.1),
			scale,
		};
		// pr-check: end window glue
		let fonts = &mut self.ui_fonts;
		let width = |text: &str| text_width(text, |ch| fonts.advance(ch, px));
		let used = |row| used_columns(frame, row);
		self.blocks = blocks(&found, place, used, width, self.cursor_pos);
		let said = |&prompt: &usize| self.blocks.say_copied(prompt);
		self.copied_block = self.copied_block.filter(said);
	}

	/// Draws the blocks over the grid, their words only on `rows` if given.
	pub(super) fn draw_blocks(&mut self, p: &mut impl Pen, ui: UiFont, rows: Option<&[bool]>) {
		if self.blocks == Blocks::default() {
			return;
		}
		let (blocks, look) = (&self.blocks, (&self.theme, block_px(ui)));
		paint(p, &mut self.ui_fonts, |s, f| {
			draw_blocks(s, f, blocks, look, rows)
		});
	}

	/// Whether the pointer is on words a press would act on.
	pub(super) fn on_block_word(&self) -> bool {
		self.blocks.action_at(self.cursor_pos).is_some()
	}

	/// Redraws when the pointer moved from `previous` onto other words.
	pub(super) fn hover_blocks(&self, previous: (f64, f64)) {
		if self.blocks.action_at(previous) != self.blocks.action_at(self.cursor_pos) {
			self.request_redraw();
		}
	}

	/// Does what a press at the pointer asks of a block; false when there
	/// is nothing to press.
	pub(super) fn press_blocks(&mut self) -> bool {
		let Some((action, prompt)) = self.blocks.action_at(self.cursor_pos) else {
			return false;
		};
		let (found, mode) = {
			let term = self.active_term();
			(
				term.command_blocks(),
				(term.shell.phase, term.bracketed_paste),
			)
		};
		// pr-check: window glue: the tested text and bytes, to the clipboard and the shell
		match action {
			Action::Copy => self.copy_block(&found, prompt),
			Action::Reuse => {
				if let Some(bytes) = reuse_bytes(&found, prompt, mode) {
					self.active_term().scroll_offset = 0;
					self.active_session().write(&bytes);
				}
			}
		}
		// pr-check: end window glue
		self.request_redraw();
		true
	}

	// pr-check: window glue: puts the tested output text on the system's clipboard
	fn copy_block(&mut self, blocks: &[Block], prompt: usize) {
		let block = blocks.iter().find(|block| block.prompt == prompt);
		let Some((start, end)) = block.and_then(|block| block.output.zip(block.end)) else {
			return;
		};
		let text = self.active_term().output_text(start, end);
		match clipboard_write(&text) {
			Ok(()) => self.copied_block = Some(prompt),
			Err(error) => crate::warnings::warning!("could not copy command output: {error}"),
		}
	}
	// pr-check: end window glue
}

/// The size of a block's words beside the chrome's text.
fn block_px(ui: UiFont) -> f32 {
	ui.px * 0.76
}
