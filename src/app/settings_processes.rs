//! The rows of the Diagnostics page's Processes table: each tab's shell,
//! and below it the programs running in it as a tree, cut to what fits
//! over the footer.
use super::settings_diagnostics::{PROCESS_ROW, PROCESS_TOP};
use crate::{
	render::scene::Scene,
	sys::process_tree::MOST,
	ui::{
		diagnostics_processes::{Processes, Program, State},
		process_tree::{Guide, guides, share},
		settings_layout::FOOTER,
	},
};

/// The height of a line of the tree.
pub(super) const PROGRAM_ROW: usize = 22;
/// How far each level of the tree is indented, and how many levels are;
/// deeper programs stay at the last, so that their names have room.
pub(super) const INDENT: usize = 16;
pub(super) const LEVELS: usize = 7;
/// The room left between the table and the footer.
const GAP: usize = 16;

/// A row of the table: a shell, a program below it, or how many are missing,
/// which has no PID.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Row {
	pub tab: Option<usize>,
	pub name: String,
	pub pid: Option<String>,
	pub state: Option<State>,
	/// The line under a shell.
	pub detail: Option<String>,
	pub guide: Option<Guide>,
}

impl Row {
	pub(super) fn height(&self) -> usize {
		match self.detail {
			Some(_) => PROCESS_ROW,
			None => PROGRAM_ROW,
		}
	}
}

/// The rows that fit a page `height` tall, from [`PROCESS_TOP`] down: every
/// shell first, then as many programs as there is room for, shared so that
/// a tab with hundreds leaves the others theirs.
pub(super) fn table(processes: &Processes, height: usize) -> Vec<Row> {
	let shells = &processes.shells;
	let mut room = height.saturating_sub(PROCESS_TOP + FOOTER + GAP);
	if shells.len() * PROCESS_ROW > room {
		// For the row that counts the shells left out.
		room = room.saturating_sub(PROGRAM_ROW);
	}
	let shown = &shells[..shells.len().min(room / PROCESS_ROW)];
	let sizes: Vec<usize> = shown.iter().map(|shell| shell.programs.len()).collect();
	let most = share(&sizes, (room - shown.len() * PROCESS_ROW) / PROGRAM_ROW);
	let mut rows = Vec::new();
	for shell in shown {
		rows.push(Row {
			tab: Some(shell.tab),
			name: shell.program.clone(),
			pid: Some(shell.pid_text()),
			state: shell.state,
			detail: Some(shell.detail()),
			guide: None,
		});
		rows.extend(tree(&shell.programs, most));
	}
	rows.extend(more(shells.len() - shown.len(), "shell"));
	rows
}

/// At most `most` rows for `programs`; when that cuts them, the last says
/// how many are missing.
fn tree(programs: &[Program], most: usize) -> Vec<Row> {
	let shown = match programs.len() > most {
		true => most.saturating_sub(1),
		false => programs.len(),
	};
	let row = |program: &Program| Row {
		name: program.name.clone(),
		pid: Some(program.pid.to_string()),
		state: program.state,
		..Row::default()
	};
	let mut rows: Vec<Row> = programs[..shown].iter().map(row).collect();
	let mut depths: Vec<usize> = programs[..shown]
		.iter()
		.map(|p| p.depth.min(LEVELS))
		.collect();
	if most > 0 {
		rows.extend(more(programs.len() - shown, "program"));
		depths.resize(rows.len(), 1);
	}
	let counted = |row: &&mut Row| row.pid.is_none() && programs.len() >= MOST;
	if let Some(last) = rows.last_mut().filter(counted) {
		// They were not all read.
		last.name.insert_str(0, "at least ");
	}
	for (row, guide) in rows.iter_mut().zip(guides(&depths)) {
		row.guide = Some(guide);
	}
	rows
}

/// "1 more program", "12 more programs"; nothing for none.
fn more(count: usize, what: &str) -> Option<Row> {
	let plural = if count == 1 { "" } else { "s" };
	(count > 0).then(|| Row {
		name: format!("{count} more {what}{plural}"),
		..Row::default()
	})
}

/// The table's end on a page `height` tall, or `None` when it is empty.
pub(super) fn table_end(processes: &Processes, height: usize) -> Option<usize> {
	let rows = table(processes, height);
	let tall: usize = rows.iter().map(Row::height).sum();
	(tall > 0).then_some(PROCESS_TOP + tall)
}

/// The lines from the rows above to one whose text starts right of them:
/// `x` in physical pixels, `top` in logical ones.
pub(super) fn branch(p: &mut Scene, guide: &Guide, (x, top): (usize, usize), s: usize, color: u32) {
	let middle = PROGRAM_ROW / 2 - 2;
	let own = (true, if guide.last { middle + 1 } else { PROGRAM_ROW });
	let passing = guide.passing.iter().map(|&passes| (passes, PROGRAM_ROW));
	let line = |level: usize| x + (level * INDENT + 5) * s;
	for (level, (drawn, tall)) in passing.chain([own]).enumerate() {
		if drawn {
			p.rect(line(level), top * s, s, tall * s, color);
		}
	}
	p.rect(
		line(guide.passing.len()) + s,
		(top + middle) * s,
		6 * s,
		s,
		color,
	);
}

#[cfg(test)]
#[path = "settings_processes_tests.rs"]
mod tests;
