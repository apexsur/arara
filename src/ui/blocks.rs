//! Command blocks laid over the grid: a rule above each prompt, a rail down
//! each command's left side in the color of how it went, what can be done
//! with it at the end of its line, and a mark for it at the window's right.
//! Pure geometry; drawing is `render::blocks`.
use std::time::Duration;

use super::bevel::Rect;
use crate::shell_integration::blocks::{Block, State};

/// What a press on a block's words does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Action {
	/// Copies its output.
	Copy,
	/// Puts its command back at the prompt, for the user to run.
	Reuse,
}

impl Action {
	pub(crate) const fn label(self) -> &'static str {
		match self {
			Self::Copy => "Copy output",
			Self::Reuse => "Use again",
		}
	}
}

/// Words at the end of a command's line, on a row of the grid.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Word {
	pub rect: Rect,
	pub row: usize,
	pub text: String,
	/// What a press does and on which block (its prompt's absolute row);
	/// `None` for the time it took.
	pub action: Option<(Action, usize)>,
	pub hovered: bool,
}

/// Everything drawn over the grid for its blocks.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct Blocks {
	pub rules: Vec<Rect>,
	pub rails: Vec<(Rect, State)>,
	pub marks: Vec<(Rect, State)>,
	pub words: Vec<Word>,
}

/// Where the grid shows, in physical pixels, and which lines.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Place {
	/// The top-left cell's corner.
	pub origin: (usize, usize),
	pub cell: (usize, usize),
	pub cols: usize,
	pub rows: usize,
	/// The absolute row at the top, and how many rows are kept in all.
	pub top_line: usize,
	/// The oldest absolute row kept.
	pub oldest: usize,
	/// The newest absolute row there is.
	pub newest: usize,
	/// The room between the grid and the edges beside it.
	pub margin: usize,
	/// The window's right edge.
	pub right: usize,
	pub scale: usize,
}

/// What the word that copies says once it did.
const COPIED: &str = "Copied";
/// Between two words, in points.
const GAP: usize = 16;
/// The narrowest margin, in points, a rail or a mark is drawn in.
const MARGIN: usize = 8;

/// How long a command took: `6 ms`, `4.2 s`, `3m 07s`, `2h 05m`.
pub(crate) fn time(took: Duration) -> String {
	let seconds = took.as_secs();
	match seconds {
		0 if took.as_millis() == 0 => "<1 ms".to_owned(),
		0 => format!("{} ms", took.as_millis()),
		// Tenths, cut: 59.96 seconds are not yet a minute.
		1..60 => format!("{seconds}.{} s", took.subsec_millis() / 100),
		60..3600 => format!("{}m {:02}s", seconds / 60, seconds % 60),
		_ => format!("{}h {:02}m", seconds / 3600, seconds / 60 % 60),
	}
}

/// What a block says of its command: how it failed and how long it took.
pub(crate) fn note(block: &Block) -> Option<String> {
	let took = block.took.map(time);
	match (block.state(), block.exit_code) {
		(State::Waiting, _) => None,
		(State::Running, _) => Some("running".to_owned()),
		(State::Failed, Some(code)) => Some(match took {
			Some(took) => format!("exit {code} · {took}"),
			None => format!("exit {code}"),
		}),
		_ => took,
	}
}

impl Place {
	/// The visible row of absolute `row`, if it shows.
	fn visible(&self, row: usize) -> Option<usize> {
		row
			.checked_sub(self.top_line)
			.filter(|&row| row < self.rows)
	}

	fn y(&self, row: usize) -> usize {
		self.origin.1 + row * self.cell.1
	}
}

/// Lays `blocks` out at `place`. `used` tells how many columns of a visible
/// row hold text, `width` how wide a word is, and `pointer` where the
/// pointer is.
pub(crate) fn blocks(
	blocks: &[Block],
	place: Place,
	used: impl Fn(usize) -> usize,
	mut width: impl FnMut(&str) -> usize,
	pointer: (f64, f64),
) -> Blocks {
	let mut laid = Blocks::default();
	let s = place.scale;
	let (left, right) = (
		place.origin.0.saturating_sub(place.margin),
		place.origin.0 + place.cols * place.cell.0,
	);
	let roomy = place.margin >= MARGIN * s;
	let all = (place.newest + 1)
		.saturating_sub(place.oldest)
		.max(place.rows);
	for block in blocks.iter().filter(|block| block.prompt >= place.oldest) {
		let state = block.state();
		if roomy && state != State::Waiting {
			let tall = place.rows * place.cell.1;
			// The middle of its row's share of the height.
			let middle = (2 * (block.prompt - place.oldest) + 1) * tall / (2 * all);
			let y = place.origin.1 + middle.min(tall.saturating_sub(2 * s));
			let wide = (place.margin - 6 * s).min(10 * s);
			let x = place.right.saturating_sub(wide + 3 * s);
			laid.marks.push(((x, y, wide, 2 * s), state));
		}
		// The rows from its prompt to its end that show.
		let end = block.end.unwrap_or(place.newest + 1).max(block.prompt + 1);
		let first = block.prompt.max(place.top_line);
		let last = end.min(place.top_line + place.rows);
		if first < last && roomy && state != State::Waiting {
			let y = place.y(first - place.top_line);
			let high = (last - first) * place.cell.1;
			let rail = (left + 4 * s, y + 3 * s, 2 * s, high.saturating_sub(6 * s));
			laid.rails.push((rail, state));
		}
		if let Some(row) = place.visible(block.prompt).filter(|&row| row > 0) {
			let wide = place.right.saturating_sub(left);
			laid.rules.push((left, place.y(row), wide, s.div_ceil(2)));
		}
		let Some(row) = place.visible(block.input) else {
			continue;
		};
		let Some(note) = note(block) else {
			continue;
		};
		let reuse = block.command.as_deref().is_some_and(reusable);
		let copy = block
			.output
			.is_some_and(|(row, _)| block.end.is_some_and(|end| end > row));
		let wanted = [
			Some((note, None)),
			copy.then(|| (Action::Copy.label().to_owned(), Some(Action::Copy))),
			reuse.then(|| (Action::Reuse.label().to_owned(), Some(Action::Reuse))),
		];
		// From the right, as many as fit two cells clear of the text.
		let clear = place.origin.0 + (used(row) + 2) * place.cell.0;
		let mut end = right.saturating_sub(GAP * s / 2);
		for (text, action) in wanted.into_iter().flatten() {
			let wide = width(&text);
			let Some(x) = end.checked_sub(wide).filter(|&x| x >= clear) else {
				break;
			};
			let rect = (x, place.y(row), wide, place.cell.1);
			laid.words.push(Word {
				rect,
				row,
				text,
				action: action.map(|action| (action, block.prompt)),
				hovered: action.is_some() && super::header::contains(rect, pointer),
			});
			end = x.saturating_sub(GAP * s);
		}
	}
	laid
}

/// Whether `command` can be typed at a prompt again: something, and nothing
/// a terminal would act on, since any program can claim a command line.
pub(crate) fn reusable(command: &str) -> bool {
	!command.trim().is_empty() && !command.chars().any(char::is_control)
}

impl Blocks {
	/// A number that changes when what is drawn does.
	pub(crate) fn stamp(&self) -> u64 {
		use std::hash::{DefaultHasher, Hash, Hasher};
		let mut hasher = DefaultHasher::new();
		self.hash(&mut hasher);
		hasher.finish()
	}

	/// Has the word that copied the output of the block at `prompt` say so
	/// for as long as the pointer stays on it; whether it is.
	pub(crate) fn say_copied(&mut self, prompt: usize) -> bool {
		let copy = Some((Action::Copy, prompt));
		let word = (self.words.iter_mut()).find(|word| word.hovered && word.action == copy);
		word.map(|word| word.text = COPIED.to_owned()).is_some()
	}

	/// What a press at `point` does, and on which block.
	pub(crate) fn action_at(&self, point: (f64, f64)) -> Option<(Action, usize)> {
		let on = |word: &&Word| super::header::contains(word.rect, point);
		self.words.iter().filter(on).find_map(|word| word.action)
	}
}
