//! The Processes table: which rows fit, and what a tree looks like drawn.
use super::{INDENT, LEVELS, PROGRAM_ROW, Row, more, table, table_end};
use crate::{
	app::{
		settings_diagnostics::{PROCESS_COLUMNS, PROCESS_ROW, PROCESS_TOP},
		settings_diagnostics_tests::{COLORS, FG, draw, draw_in, rects, sample, text_at},
	},
	render::scene::Command,
	sys::process_tree::MOST,
	ui::{
		diagnostics::{Diagnostics, Drawing, report},
		diagnostics_page::Section,
		diagnostics_processes::{Backend, Delegation, Processes, Program, Shell, State},
		settings_layout::FOOTER,
	},
};

fn program(name: &str, pid: i32, depth: usize, state: Option<State>) -> Program {
	Program {
		name: name.into(),
		pid,
		depth,
		state,
	}
}

fn shell(tab: usize, programs: Vec<Program>) -> Shell {
	Shell {
		tab,
		program: "zsh".into(),
		pid: Some(100 * tab as u32),
		state: programs.is_empty().then_some(State::Foreground),
		backend: Backend::Pty,
		cgroup: None,
		programs,
	}
}

fn listed(shells: Vec<Shell>) -> Processes {
	Processes {
		delegation: Delegation::Unsupported,
		shells,
	}
}

/// `count` programs, each started by the shell.
fn many(count: i32) -> Vec<Program> {
	(1..=count).map(|pid| program("cc", pid, 1, None)).collect()
}

/// A page with room for exactly `rows` lines below `shells` shells.
fn page(shells: usize, rows: usize) -> usize {
	PROCESS_TOP + shells * PROCESS_ROW + rows * PROGRAM_ROW + 16 + FOOTER
}

/// The rows as words: the tab, a program's PID, or how many are missing.
fn words(processes: &Processes, height: usize) -> Vec<String> {
	let word = |row: Row| match (row.tab, row.pid) {
		(Some(tab), _) => format!("tab {tab}"),
		(None, pid) => pid.unwrap_or(row.name),
	};
	table(processes, height).into_iter().map(word).collect()
}

#[test]
fn programs_follow_the_shell_they_run_in() {
	let processes = listed(vec![shell(1, many(2)), shell(2, vec![]), shell(3, many(1))]);
	assert_eq!(
		words(&processes, page(3, 3)),
		["tab 1", "1", "2", "tab 2", "tab 3", "1"]
	);
	assert_eq!(
		table_end(&processes, page(3, 3)),
		Some(PROCESS_TOP + 3 * PROCESS_ROW + 3 * PROGRAM_ROW)
	);
}

#[test]
fn a_tree_too_tall_for_the_page_says_how_much_is_missing() {
	let processes = listed(vec![shell(1, many(40)), shell(2, many(2))]);
	assert_eq!(
		words(&processes, page(2, 6)),
		[
			"tab 1",
			"1",
			"2",
			"3",
			"37 more programs",
			"tab 2",
			"1",
			"2"
		],
		"the small tree keeps its rows"
	);
	// The one row there is counts them all; none leaves only the shells.
	assert_eq!(
		words(&processes, page(2, 2)),
		["tab 1", "40 more programs", "tab 2", "2 more programs"]
	);
	assert_eq!(words(&processes, page(2, 1)), ["tab 1", "tab 2"]);
}

#[test]
fn more_tabs_than_fit_are_counted_too() {
	let processes = listed((1..=30).map(|tab| shell(tab, many(3))).collect());
	assert_eq!(
		words(&processes, page(3, 1)),
		["tab 1", "tab 2", "tab 3", "27 more shells"]
	);
	assert_eq!(words(&processes, page(0, 1)), ["30 more shells"]);
}

#[test]
fn no_page_is_overrun_and_a_cut_tree_adds_up() {
	for (tabs, each) in [(1, 1), (1, 300), (4, 7), (9, 40), (25, 0), (25, 2)] {
		let processes = listed((1..=tabs).map(|tab| shell(tab, many(each))).collect());
		for height in (PROCESS_TOP + 100..1400).step_by(7) {
			let rows = table(&processes, height);
			let tall: usize = rows.iter().map(Row::height).sum();
			assert!(
				PROCESS_TOP + tall + FOOTER < height,
				"{tabs} x {each} on {height}"
			);
			let (mut told, mut hidden) = (vec![], 0);
			for row in &rows {
				let missing = || row.name.split(' ').rev().nth(2).unwrap().parse().unwrap();
				match (&row.pid, &row.guide) {
					(Some(_), None) => told.push(0),
					(Some(_), Some(_)) => *told.last_mut().unwrap() += 1,
					(None, Some(_)) => *told.last_mut().unwrap() += missing(),
					(None, None) => hidden = missing(),
				}
			}
			assert_eq!(told.len() + hidden, tabs);
			let all_or_none = |&told: &usize| told == each as usize || told == 0;
			assert!(told.iter().all(all_or_none), "{told:?} of {each}");
		}
	}
}

#[test]
fn nothing_running_is_no_table() {
	assert_eq!(table_end(&Processes::default(), 700), None);
	assert_eq!(table(&Processes::default(), 700), []);
}

#[test]
fn what_is_missing_is_counted_in_words() {
	let words = |count, what| more(count, what).map(|row| row.name);
	assert_eq!(words(1, "program").as_deref(), Some("1 more program"));
	assert_eq!(words(12, "shell").as_deref(), Some("12 more shells"));
	assert_eq!(words(0, "shell"), None);
}

/// The page with one tab: tmux's client in front of its server with a
/// pane running vim.
fn tmux() -> Diagnostics {
	let programs = vec![
		program("tmux: client", 11, 1, Some(State::Foreground)),
		program("tmux: server", 12, 1, Some(State::Detached)),
		program("bash", 13, 2, None),
		program("vim", 14, 3, None),
	];
	Diagnostics {
		processes: listed(vec![shell(1, programs)]),
		..sample(Drawing::Gpu, 0)
	}
}

#[test]
fn a_tree_is_drawn_indented_under_its_shell_with_pids_and_states() {
	let commands = draw(1, &tmux(), Section::Processes, "");
	let [_, program_x, pid_x, state_x] = PROCESS_COLUMNS;
	let text = |x, y| text_at(&commands, 1, (x, y));
	assert_eq!(text(program_x, PROCESS_TOP).as_deref(), Some("zsh"));
	assert_eq!(text(state_x, PROCESS_TOP), None, "it waits");
	assert_eq!(
		text(program_x, PROCESS_TOP + 22).as_deref(),
		Some("Our PTY"),
		"the shell's own line"
	);
	for (row, (name, depth, pid, state)) in [
		("tmux: client", 1, "11", Some("Foreground")),
		("tmux: server", 1, "12", Some("Detached")),
		("bash", 2, "13", None),
		("vim", 3, "14", None),
	]
	.into_iter()
	.enumerate()
	{
		let top = PROCESS_TOP + PROCESS_ROW + row * PROGRAM_ROW;
		let name_x = program_x + depth * INDENT;
		assert_eq!(text(name_x, top).as_deref(), Some(name));
		assert_eq!(text(pid_x, top).as_deref(), Some(pid), "{name}");
		assert_eq!(text(state_x, top).as_deref(), state, "{name}");
	}
}

#[test]
fn the_branches_join_each_program_to_the_one_it_hangs_from() {
	let left = PROCESS_COLUMNS[1] + 5;
	for s in [1, 2] {
		let commands = draw(s, &tmux(), Section::Processes, "");
		let lines: Vec<_> = (rects(&commands).into_iter())
			.filter(|((x, _, w, h), color)| {
				*color == COLORS.muted && *x >= left * s && (*w == s || *h == s)
			})
			.map(|((x, y, w, h), _)| {
				assert_eq!([x % s, y % s, w % s, h % s], [0; 4]);
				(
					x / s - left,
					y / s - PROCESS_TOP - PROCESS_ROW,
					w / s,
					h / s,
				)
			})
			.collect();
		let row = PROGRAM_ROW;
		assert_eq!(
			lines,
			[
				// The client, with the line going on to the server.
				(0, 0, 1, row),
				(1, 9, 6, 1),
				(0, row, 1, 10),
				(1, row + 9, 6, 1),
				// bash under the server, vim under bash: nothing passes.
				(INDENT, 2 * row, 1, 10),
				(INDENT + 1, 2 * row + 9, 6, 1),
				(2 * INDENT, 3 * row, 1, 10),
				(2 * INDENT + 1, 3 * row + 9, 6, 1),
			],
			"x{s}"
		);
	}
}

#[test]
fn a_deep_tree_keeps_room_for_its_names() {
	let programs = (1..=12)
		.map(|depth| program("sh", depth as i32, depth, None))
		.collect();
	let diagnostics = Diagnostics {
		processes: listed(vec![shell(1, programs)]),
		..sample(Drawing::Gpu, 0)
	};
	let commands = draw(1, &diagnostics, Section::Processes, "");
	for depth in 1..=12 {
		let top = PROCESS_TOP + PROCESS_ROW + (depth - 1) * PROGRAM_ROW;
		let x = PROCESS_COLUMNS[1] + depth.min(LEVELS) * INDENT;
		assert_eq!(text_at(&commands, 1, (x, top)).as_deref(), Some("sh"));
	}
}

#[test]
fn a_long_name_deep_in_the_tree_stops_before_the_pid() {
	let diagnostics = Diagnostics {
		processes: listed(vec![shell(
			1,
			vec![program(&"n".repeat(200), 7, LEVELS, None)],
		)]),
		..sample(Drawing::Gpu, 0)
	};
	let commands = draw(1, &diagnostics, Section::Processes, "");
	let top = PROCESS_TOP + PROCESS_ROW;
	let x = PROCESS_COLUMNS[1] + LEVELS * INDENT;
	let name = text_at(&commands, 1, (x, top)).unwrap();
	assert!(name.ends_with('\u{2026}') && name.len() > 8, "{name:?}");
	let pid = text_at(&commands, 1, (PROCESS_COLUMNS[2], top));
	assert_eq!(pid.as_deref(), Some("7"));
}

/// Each text drawn, where and in which color.
fn colored(commands: &[Command]) -> Vec<(String, (usize, usize), u32)> {
	let text = |command: &Command| match command {
		Command::Text {
			at, text, color, ..
		} => Some((text.clone(), *at, *color)),
		_ => None,
	};
	commands.iter().filter_map(text).collect()
}

#[test]
fn a_tree_not_read_to_its_end_claims_no_exact_count() {
	for (count, said) in [(MOST - 1, false), (MOST, true)] {
		let diagnostics = Diagnostics {
			processes: listed(vec![shell(1, many(count as i32))]),
			..sample(Drawing::Gpu, 0)
		};
		let commands = draw(1, &diagnostics, Section::Processes, "");
		let texts = colored(&commands).into_iter().map(|(text, ..)| text);
		let more = (texts.into_iter()).find(|text| text.contains("more programs"));
		let more = more.expect("cut");
		let missing = more.split(' ').rev().nth(2).unwrap().parse::<usize>();
		assert!(missing.unwrap() < count, "{more}");
		assert_eq!(more.starts_with("at least "), said, "{count}: {more}");
	}
}

#[test]
fn a_cut_tree_says_so_in_the_muted_color_over_the_footer() {
	let diagnostics = Diagnostics {
		processes: listed(vec![shell(1, many(200))]),
		..sample(Drawing::Gpu, 0)
	};
	let commands = draw(1, &diagnostics, Section::Processes, "");
	let (text, (x, y), color) = (colored(&commands).into_iter())
		.find(|(text, ..)| text.contains("more programs"))
		.expect("a row that counts the rest");
	let shown = (colored(&commands).iter())
		.filter(|(text, _, color)| text == "cc" && *color == FG)
		.count();
	assert_eq!(text, format!("{} more programs", 200 - shown));
	assert_eq!(color, COLORS.muted);
	assert_eq!(x, PROCESS_COLUMNS[1] + INDENT);
	assert!(y + PROGRAM_ROW + FOOTER < 600, "{y}");
}

#[test]
fn a_window_tall_enough_shows_every_program_read() {
	let processes = listed(vec![shell(1, many(MOST as i32))]);
	let rows = table(&processes, page(1, MOST));
	assert_eq!(rows.len(), 1 + MOST);
	assert_eq!(rows[MOST].name, "cc", "a program keeps its name");
	assert_eq!(rows[MOST].pid.as_deref(), Some("256"));
	assert!(rows[MOST].guide.as_ref().unwrap().last);
}

#[test]
fn a_cut_branch_is_closed_by_the_row_that_counts_the_rest() {
	// Cut in the middle of the server's panes.
	let programs = (1..=9)
		.map(|pid| program("sh", pid, if pid == 1 { 1 } else { 2 }, None))
		.collect();
	let processes = listed(vec![shell(1, programs)]);
	let rows = table(&processes, page(1, 4));
	let guides: Vec<(usize, bool)> = (rows.iter().filter_map(|row| row.guide.as_ref()))
		.map(|guide| (guide.passing.len(), guide.last))
		.collect();
	assert_eq!(guides, [(0, false), (1, false), (1, true), (0, true)]);
	assert_eq!(rows[4].name, "6 more programs");
	assert_eq!(rows[3].guide.as_ref().unwrap().passing, [true]);
}

/// Two tabs, the first with tmux in it, the second with a build.
fn two_tabs() -> Diagnostics {
	let mut diagnostics = tmux();
	let build = vec![
		program("cargo", 21, 1, Some(State::Foreground)),
		program("rustc", 22, 2, None),
	];
	diagnostics.processes.shells.push(shell(2, build));
	diagnostics
}

#[test]
fn a_rule_runs_under_each_tab_and_not_through_its_tree() {
	let (width, height) = (700, 600);
	for s in [1, 2] {
		let size = (width * s, height * s);
		let commands = draw_in(
			s,
			size,
			&two_tabs(),
			Section::Processes,
			"",
			&|_, _, _, _| false,
		);
		let rules: Vec<_> = (rects(&commands).into_iter())
			.filter_map(|(rect, color)| (color == COLORS.rule).then_some(rect))
			.collect();
		let first = PROCESS_TOP + PROCESS_ROW + 4 * PROGRAM_ROW;
		let second = first + PROCESS_ROW + 2 * PROGRAM_ROW;
		let expected = [first, second].map(|end| (24 * s, (end - 1) * s, (width - 48) * s, s));
		assert_eq!(rules, expected, "x{s}");
	}
}

#[test]
fn only_a_shell_is_numbered_and_a_programs_line_is_like_the_shells() {
	let commands = draw(1, &two_tabs(), Section::Processes, "");
	let below_head = |&(_, (_, y), _): &(String, (usize, usize), u32)| {
		(PROCESS_TOP..PROCESS_TOP + 2 * PROCESS_ROW + 6 * PROGRAM_ROW).contains(&y)
	};
	let texts: Vec<_> = colored(&commands).into_iter().filter(below_head).collect();
	let tabs: Vec<(&str, usize)> = (texts.iter())
		.filter(|(_, (x, _), _)| *x == PROCESS_COLUMNS[0])
		.map(|(text, (_, y), _)| (text.as_str(), *y))
		.collect();
	let second = PROCESS_TOP + PROCESS_ROW + 4 * PROGRAM_ROW;
	assert_eq!(tabs, [("1", PROCESS_TOP), ("2", second)]);
	// Only the shells' second lines are muted.
	for (text, _, color) in &texts {
		let muted = text == "Our PTY";
		assert_eq!(*color, if muted { COLORS.muted } else { FG }, "{text}");
	}
}

#[test]
fn the_page_and_the_report_show_the_same_programs() {
	let diagnostics = two_tabs();
	let commands = draw(1, &diagnostics, Section::Processes, "");
	let report = report(&diagnostics);
	let section = report.split("\nProcesses\n").nth(1).unwrap();
	let section = section.split("\n\n").next().unwrap();
	let mut lines = section.lines();
	let [_, _, pid_x, state_x] = PROCESS_COLUMNS;
	for row in table(&diagnostics.processes, 600) {
		let line = lines.next().unwrap();
		let pid = row.pid.unwrap();
		assert!(
			line.contains(&format!("{} \u{b7} PID {pid}", row.name)),
			"{line}"
		);
		let (_, (_, y), _) = (colored(&commands).into_iter())
			.find(|(text, (x, _), _)| *text == pid && *x == pid_x)
			.expect("its PID on the page");
		let state = text_at(&commands, 1, (state_x, y));
		assert_eq!(state.as_deref(), row.state.map(State::name), "{line}");
		assert_eq!(
			line.contains("Foreground"),
			row.state == Some(State::Foreground)
		);
	}
	assert_eq!(lines.next(), None);
}

#[test]
fn a_phones_page_draws_nothing_past_its_edge_or_over_the_pids() {
	let width = 390;
	let commands = draw_in(
		1,
		(width, 640),
		&two_tabs(),
		Section::Processes,
		"",
		&|_, _, _, _| false,
	);
	for (text, (x, y), _) in colored(&commands) {
		let programs = PROCESS_TOP + PROCESS_ROW..PROCESS_TOP + PROCESS_ROW + 4 * PROGRAM_ROW;
		if programs.contains(&y) && !text.is_empty() {
			assert!(x < width - 24, "{text:?} at {x}");
		}
	}
	for ((x, _, w, _), color) in rects(&commands) {
		if color == COLORS.muted || color == COLORS.rule {
			assert!(x + w <= width - 24, "a line to {}", x + w);
		}
	}
	let name = (PROCESS_COLUMNS[1] + INDENT, PROCESS_TOP + PROCESS_ROW);
	assert_eq!(text_at(&commands, 1, name).as_deref(), Some("tmux: client"));
}

#[test]
fn a_page_exactly_full_of_shells_leaves_none_out() {
	let shells = |count: usize| listed((1..=count).map(|tab| shell(tab, many(2))).collect());
	for count in 1..8 {
		let tabs: Vec<String> = (1..=count).map(|tab| format!("tab {tab}")).collect();
		assert_eq!(words(&shells(count), page(count, 0)), tabs);
		// One pixel less, and the last one gives way to a row that says so.
		let short = words(&shells(count), page(count, 0) - 1);
		assert_eq!(short.last().unwrap(), "1 more shell");
		let shown = short.iter().filter(|word| word.starts_with("tab "));
		assert!(shown.eq(&tabs[..count - 1]), "{short:?}");
	}
}

#[test]
fn a_scaled_window_fits_as_much_as_its_logical_height_and_no_more() {
	let diagnostics = Diagnostics {
		processes: listed(vec![shell(1, many(90))]),
		..sample(Drawing::Gpu, 0)
	};
	for (s, height) in [(1, 600), (2, 600), (3, 480)] {
		let size = (700 * s, height * s);
		let commands = draw_in(
			s,
			size,
			&diagnostics,
			Section::Processes,
			"",
			&|_, _, _, _| false,
		);
		let rows = table(&diagnostics.processes, height);
		let pids = PROCESS_COLUMNS[2] * s;
		let drawn = colored(&commands).into_iter();
		let drawn = drawn.filter(|(_, (x, y), _)| *x == pids && *y >= PROCESS_TOP * s);
		// Every row but the one that counts the rest has a PID.
		assert_eq!(drawn.count(), rows.len() - 1, "x{s}");
	}
}
