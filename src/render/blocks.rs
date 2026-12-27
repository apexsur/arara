//! Draws the command blocks `ui::blocks` lays over the grid.
use super::{blend::blend, glyphs::FontSet, optical::label_top, scene::Scene};
use crate::{
	shell_integration::blocks::State,
	theme::Theme,
	ui::{
		blocks::Blocks,
		contrast::{TEXT, UI, readable, tab_text_colors},
	},
};

/// The color that says how a command is doing on `theme`'s ground.
pub(crate) fn state_color(theme: &Theme, state: State) -> u32 {
	let color = match state {
		State::Waiting => return blend(theme.bg, theme.fg, 90),
		// Most go well: said quietly, so what failed is seen first.
		State::Done => return blend(theme.bg, theme.fg, 70),
		State::Running => theme.palette[4],
		State::Failed => theme.palette[1],
	};
	readable(color, theme.fg, &[theme.bg], UI)
}

/// Draws `blocks` with words `px` large. With `rows`, only words on rows
/// drawn again: the others still show, and the rest covers itself.
pub(crate) fn draw_blocks(
	p: &mut Scene,
	fonts: &mut FontSet,
	blocks: &Blocks,
	(theme, px): (&Theme, f32),
	rows: Option<&[bool]>,
) {
	let rule = blend(theme.bg, theme.fg, 28);
	for &(x, y, w, h) in &blocks.rules {
		p.rect(x, y, w, h, rule);
	}
	for &((x, y, w, h), state) in blocks.rails.iter().chain(&blocks.marks) {
		p.rect(x, y, w, h, state_color(theme, state));
	}
	let quiet = readable(tab_text_colors(theme).0, theme.fg, &[theme.bg], TEXT);
	let drawn = |row: usize| rows.is_none_or(|rows| rows.get(row) == Some(&true));
	for word in blocks.words.iter().filter(|word| drawn(word.row)) {
		let (x, y, _, height) = word.rect;
		let (top, ascent) = label_top(fonts, px, (y, height));
		let color = if word.hovered { theme.fg } else { quiet };
		p.text(fonts, x, top, &word.text, px, ascent, color);
	}
}
