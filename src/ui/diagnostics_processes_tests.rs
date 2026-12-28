//! Tests of the Processes section's model: programs, units, delegation,
//! and the rows the report lists.
use super::{
	Backend, Cgroup, Delegation, Facts, Processes, Shell, State, cpu, memory, processes, program,
	rows,
};
use crate::sys::process_tree::{MOST, Process};
use std::time::Duration;

fn cgroup(path: &str) -> Cgroup {
	Cgroup {
		path: path.into(),
		memory: None,
		cpu: None,
	}
}

fn fact(tab: usize, command: &str, pid: Option<u32>) -> Facts {
	Facts {
		tab,
		command: command.into(),
		pid,
		backend: if pid.is_some() {
			Backend::Pty
		} else {
			Backend::InProcess
		},
		cgroup: None,
		job: None,
		below: Vec::new(),
	}
}

#[test]
fn a_command_is_listed_by_its_program_alone() {
	assert_eq!(program("/usr/bin/fish"), "fish");
	assert_eq!(program("fish"), "fish");
	assert_eq!(program(""), "shell");
	assert_eq!(program("/"), "shell");
	assert_eq!(program("  "), "shell");
	// The app hands over the program, never its arguments.
	let shell = processes(vec![fact(1, "/bin/zsh", Some(7))], Delegation::Unsupported);
	assert_eq!(shell.shells[0].program, "zsh");
}

#[test]
fn shells_are_listed_in_tab_order_with_their_pids() {
	let facts = vec![
		fact(2, "/bin/bash", Some(20)),
		fact(1, "/bin/fish", Some(10)),
		fact(1, "built-in shell", None),
	];
	let listed = processes(facts, Delegation::Unsupported);
	let tabs: Vec<usize> = listed.shells.iter().map(|shell| shell.tab).collect();
	assert_eq!(tabs, [1, 1, 2]);
	assert_eq!(listed.shells[0].program, "fish");
	assert_eq!(listed.shells[1].pid_text(), "\u{2014}");
	assert_eq!(listed.shells[2].pid_text(), "20");
}

#[test]
fn each_backend_names_how_the_shell_runs() {
	let listed = processes(
		vec![
			fact(1, "/bin/bash", Some(10)),
			fact(2, "built-in shell", None),
		],
		Delegation::Unsupported,
	);
	assert_eq!(listed.shells[0].backend.name(), "Our PTY");
	assert_eq!(listed.shells[1].backend.name(), "In-process");
	assert_eq!(
		listed.shells[0].line(),
		"bash \u{b7} PID 10 \u{b7} Foreground \u{b7} Our PTY"
	);
	assert_eq!(
		listed.shells[1].line(),
		"built-in shell \u{b7} PID \u{2014} \u{b7} In-process"
	);
}

#[test]
fn memory_uses_binary_units() {
	assert_eq!(memory(0), "0 B");
	assert_eq!(memory(1023), "1023 B");
	assert_eq!(memory(1024), "1.0 KiB");
	assert_eq!(memory(1536), "1.5 KiB");
	assert_eq!(memory(12 * 1024 * 1024 + 300 * 1024), "12.3 MiB");
	assert_eq!(memory(3 * 1024 * 1024 * 1024), "3.0 GiB");
	// Larger than any u64 holds in TiB: TiB is the last unit.
	assert_eq!(memory(u64::MAX), "16777216.0 TiB");
}

#[test]
fn memory_rounds_into_the_next_unit_instead_of_saying_1024() {
	assert_eq!(memory(1024 * 1024 - 1), "1.0 MiB");
	assert_eq!(memory(1024 * 1024 * 1024 - 1), "1.0 GiB");
	// A value that only rounds up at one decimal stays below the next unit
	// when it does not carry.
	assert_eq!(memory(1024 * 1024 + 100 * 1024), "1.1 MiB");
}

#[test]
fn programs_lose_trailing_and_doubled_directories() {
	assert_eq!(program("/bin/"), "bin");
	assert_eq!(program("//usr///bin/zsh"), "zsh");
	assert_eq!(program("a b"), "a b");
	assert_eq!(program("\t"), "shell");
	assert_eq!(program("\u{0}"), "\u{0}");
}

#[test]
fn pid_text_keeps_every_pid_the_kernel_can_give() {
	for pid in [0, 1, 999, 4_194_304, u32::MAX] {
		let shell = Shell {
			tab: 1,
			program: "sh".into(),
			pid: Some(pid),
			state: None,
			backend: Backend::Pty,
			cgroup: None,
			programs: Vec::new(),
		};
		assert_eq!(shell.pid_text(), pid.to_string());
	}
}

#[test]
fn shells_of_one_tab_keep_their_order_when_neither_has_a_pid() {
	let facts = vec![fact(1, "/bin/first", None), fact(1, "/bin/second", None)];
	let listed = processes(facts, Delegation::Unsupported);
	let programs: Vec<&str> = listed.shells.iter().map(|s| s.program.as_str()).collect();
	assert_eq!(programs, ["first", "second"]);
}

#[test]
fn a_delegated_path_is_cleaned_like_every_other_line() {
	let line = Delegation::Tree("/scope\u{1b}[31m".into()).line().unwrap();
	assert!(!line.contains('\u{1b}'), "{line:?}");
	assert!(line.starts_with("systemd scope /scope"), "{line:?}");
}

#[test]
fn a_cgroup_path_is_cleaned_when_the_shell_is_built() {
	let facts = vec![Facts {
		cgroup: Some(Cgroup {
			path: "/tab\u{7}".into(),
			memory: None,
			cpu: None,
		}),
		..fact(1, "/bin/sh", Some(1))
	}];
	let listed = processes(facts, Delegation::Unsupported);
	let path = &listed.shells[0].cgroup.as_ref().unwrap().path;
	assert!(!path.contains('\u{7}'), "{path:?}");
}

#[test]
fn cpu_time_reads_in_ms_s_min_and_h() {
	assert_eq!(cpu(Duration::ZERO), "0 ms");
	assert_eq!(cpu(Duration::from_millis(999)), "999 ms");
	assert_eq!(cpu(Duration::from_millis(1000)), "1.0 s");
	assert_eq!(cpu(Duration::from_millis(1250)), "1.2 s");
	assert_eq!(cpu(Duration::from_secs(59)), "59.0 s");
	assert_eq!(cpu(Duration::from_secs(60)), "1 min 0 s");
	assert_eq!(cpu(Duration::from_secs(125)), "2 min 5 s");
	assert_eq!(cpu(Duration::from_secs(3600)), "1 h 0 min");
	assert_eq!(cpu(Duration::from_secs(7325)), "2 h 2 min");
}

#[test]
fn a_cgroup_reports_the_use_it_knows() {
	let mut group = cgroup("/user.slice/tab-1");
	assert_eq!(group.use_text(), None);
	group.memory = Some(1536);
	assert_eq!(group.use_text().as_deref(), Some("1.5 KiB"));
	group.cpu = Some(Duration::from_secs(2));
	assert_eq!(group.use_text().as_deref(), Some("1.5 KiB \u{b7} 2.0 s"));
	let only_cpu = Cgroup {
		path: "/tab-2".into(),
		memory: None,
		cpu: Some(Duration::from_millis(20)),
	};
	assert_eq!(only_cpu.use_text().as_deref(), Some("20 ms"));
}

#[test]
fn delegation_says_where_the_shells_cgroups_are() {
	assert_eq!(Delegation::Unsupported.line(), None);
	assert_eq!(
		Delegation::Tree("/user.slice/app-arara-terminal-1.scope".into())
			.line()
			.as_deref(),
		Some("systemd scope /user.slice/app-arara-terminal-1.scope")
	);
	assert_eq!(
		Delegation::FallingBack.line().as_deref(),
		Some("not delegated; each shell gets a systemd scope")
	);
}

#[test]
fn the_report_rows_put_the_delegation_first_and_a_cgroup_under_its_shell() {
	let mut group = cgroup("/user.slice/tab-1");
	group.memory = Some(1024);
	group.cpu = Some(Duration::from_millis(1500));
	let facts = vec![
		Facts {
			cgroup: Some(group),
			..fact(1, "/bin/bash", Some(10))
		},
		fact(2, "/bin/fish", Some(20)),
	];
	let listed = processes(facts, Delegation::Tree("scope".into()));
	let rows = rows(&listed);
	let labels: Vec<&str> = rows.iter().map(|(label, _)| label.as_str()).collect();
	assert_eq!(labels, ["Delegation", "Tab 1", "cgroup", "Tab 2"]);
	assert_eq!(rows[0].1, "systemd scope scope");
	assert_eq!(
		rows[1].1,
		"bash \u{b7} PID 10 \u{b7} Foreground \u{b7} Our PTY"
	);
	assert_eq!(rows[2].1, "/user.slice/tab-1 \u{b7} 1.0 KiB \u{b7} 1.5 s");
	assert_eq!(
		rows[3].1,
		"fish \u{b7} PID 20 \u{b7} Foreground \u{b7} Our PTY"
	);
}

#[test]
fn no_shells_means_no_section() {
	let empty = Processes::default();
	assert!(rows(&empty).is_empty());
	// A delegation alone is not a section either.
	let delegated = Processes {
		delegation: Delegation::FallingBack,
		shells: Vec::new(),
	};
	assert!(rows(&delegated).is_empty());
}

#[test]
fn a_shell_without_a_cgroup_has_no_cgroup_row() {
	let listed = processes(
		vec![Facts {
			cgroup: None,
			..fact(1, "/bin/bash", Some(10))
		}],
		Delegation::Unsupported,
	);
	let rows = rows(&listed);
	assert_eq!(rows.len(), 1);
	assert_eq!(rows[0].0, "Tab 1");
	assert_eq!(
		listed.shells,
		[Shell {
			tab: 1,
			program: "bash".into(),
			pid: Some(10),
			state: Some(State::Foreground),
			backend: Backend::Pty,
			cgroup: None,
			programs: Vec::new(),
		}]
	);
}

/// A process as the system lists it below a shell.
fn process(pid: i32, depth: usize, name: &str) -> (Process, Option<String>) {
	let process = Process {
		pid,
		depth,
		detached: name.ends_with("server"),
	};
	(process, Some(name.to_owned()))
}

/// The rows below tab 1's shell when it runs `below` with `job` in front:
/// each name, its depth and its state.
fn listed(
	job: Option<(i32, &str)>,
	below: Vec<(Process, Option<String>)>,
) -> Vec<(String, usize, Option<State>)> {
	let facts = Facts {
		job: job.map(|(pid, name)| (pid, name.to_owned())),
		below,
		..fact(1, "/usr/bin/zsh", Some(42))
	};
	let listed = processes(vec![facts], Delegation::Unsupported);
	let programs = listed.shells[0].programs.iter();
	programs
		.map(|program| (program.name.clone(), program.depth, program.state))
		.collect()
}

#[test]
fn the_program_that_has_the_terminal_says_so_and_the_shell_does_not() {
	let front = Some(State::Foreground);
	let below = vec![process(50, 1, "sleep"), process(77, 1, "btop")];
	assert_eq!(
		listed(Some((77, "btop")), below.clone()),
		[("sleep".into(), 1, None), ("btop".into(), 1, front)]
	);
	let facts = |job: Option<(i32, String)>| Facts {
		job,
		below: below.clone(),
		..fact(1, "/usr/bin/zsh", Some(42))
	};
	let state = |job| processes(vec![facts(job)], Delegation::Unsupported).shells[0].state;
	assert_eq!(state(Some((77, "btop".into()))), None, "it waits for btop");
	assert_eq!(state(None), front, "at its prompt, sleep in the background");
}

#[test]
fn the_shells_line_says_its_use_before_a_path_that_may_be_cut() {
	let detail = |cgroup| {
		let facts = Facts {
			cgroup,
			..fact(1, "/usr/bin/zsh", Some(42))
		};
		processes(vec![facts], Delegation::Unsupported).shells[0].detail()
	};
	let mut group = cgroup("/user.slice/tab-1");
	assert_eq!(detail(None), "Our PTY");
	assert_eq!(
		detail(Some(group.clone())),
		"Our PTY \u{b7} /user.slice/tab-1"
	);
	group.memory = Some(1536);
	assert_eq!(
		detail(Some(group)),
		"Our PTY \u{b7} 1.5 KiB \u{b7} /user.slice/tab-1"
	);
}

#[test]
fn a_built_in_shell_has_no_state_to_tell() {
	let listed = processes(vec![fact(1, "shell", None)], Delegation::Unsupported);
	assert_eq!(listed.shells[0].state, None);
	assert_eq!(listed.shells[0].detail(), "In-process");
}

#[test]
fn a_server_that_left_the_shell_is_detached_and_its_panes_are_its_own() {
	let below = vec![
		process(10, 1, "tmux: client"),
		process(11, 1, "tmux: server"),
		process(12, 2, "zsh"),
	];
	assert_eq!(
		listed(Some((10, "tmux: client")), below),
		[
			("tmux: client".into(), 1, Some(State::Foreground)),
			("tmux: server".into(), 1, Some(State::Detached)),
			("zsh".into(), 2, None),
		]
	);
}

#[test]
fn a_job_the_system_does_not_list_is_still_shown() {
	// FreeBSD, or a program that started between the two questions.
	assert_eq!(
		listed(Some((77, "vim")), vec![]),
		[("vim".into(), 1, Some(State::Foreground))]
	);
	let below = vec![process(50, 1, "sleep")];
	assert_eq!(
		listed(Some((77, "vim")), below),
		[
			("vim".into(), 1, Some(State::Foreground)),
			("sleep".into(), 1, None)
		]
	);
}

#[test]
fn a_programs_name_is_cleaned_and_a_missing_one_replaced() {
	// A program names itself (`prctl`), so its name is untrusted.
	let nameless = (process(8, 2, "").0, None);
	let below = vec![process(7, 1, "bt\u{1b}[31mop\n"), nameless];
	let names = listed(None, below);
	assert!(names[0].0.starts_with("bt"), "{names:?}");
	assert!(!names[0].0.contains(['\u{1b}', '\n']), "{names:?}");
	assert_eq!(names[1].0, "A program");
	let names = listed(Some((9, "\u{7}vim")), vec![]);
	assert!(!names[0].0.contains('\u{7}'), "{names:?}");
}

#[test]
fn the_report_draws_the_tree_under_its_tab() {
	let facts = Facts {
		job: Some((10, "tmux: client".into())),
		below: vec![
			process(10, 1, "tmux: client"),
			process(11, 1, "tmux: server"),
			process(12, 2, "zsh"),
			process(13, 3, "vim"),
			process(14, 2, "zsh"),
		],
		..fact(1, "/usr/bin/zsh", Some(42))
	};
	let facts = vec![facts, fact(2, "/bin/bash", Some(50))];
	let rows = rows(&processes(facts, Delegation::Unsupported));
	let lines: Vec<String> = rows
		.into_iter()
		.map(|(label, line)| format!("{label}|{line}"))
		.collect();
	assert_eq!(
		lines,
		[
			"Tab 1|zsh \u{b7} PID 42 \u{b7} Our PTY",
			"|├─ tmux: client \u{b7} PID 10 \u{b7} Foreground",
			"|└─ tmux: server \u{b7} PID 11 \u{b7} Detached",
			"|   ├─ zsh \u{b7} PID 12",
			"|   │  └─ vim \u{b7} PID 13",
			"|   └─ zsh \u{b7} PID 14",
			"Tab 2|bash \u{b7} PID 50 \u{b7} Foreground \u{b7} Our PTY",
		]
	);
}

#[test]
fn a_report_that_stops_reading_says_so() {
	let rows_for = |count: usize| {
		let below = (0..count as i32).map(|pid| process(pid, 1, "cc")).collect();
		let facts = Facts {
			below,
			..fact(1, "/bin/sh", Some(42))
		};
		rows(&processes(vec![facts], Delegation::Unsupported))
	};
	assert_eq!(rows_for(MOST - 1).len(), MOST);
	let rows = rows_for(MOST);
	assert_eq!(rows.len(), MOST + 2);
	assert_eq!(rows[MOST + 1].1, format!("at most {MOST} are listed"));
}

#[test]
fn panes_of_one_tab_each_have_their_own_tree() {
	let pane = |shell: u32, pid: i32, name: &str| Facts {
		job: Some((pid, name.to_owned())),
		below: vec![process(pid, 1, name)],
		..fact(2, "/bin/bash", Some(shell))
	};
	let facts = vec![pane(30, 31, "vim"), pane(20, 21, "make")];
	let listed = processes(facts, Delegation::Unsupported);
	let trees: Vec<(usize, &str, &str)> = (listed.shells.iter())
		.map(|shell| {
			(
				shell.tab,
				shell.program.as_str(),
				shell.programs[0].name.as_str(),
			)
		})
		.collect();
	assert_eq!(trees, [(2, "bash", "make"), (2, "bash", "vim")]);
	let labels: Vec<String> = rows(&listed).into_iter().map(|(label, _)| label).collect();
	assert_eq!(labels, ["Tab 2", "", "Tab 2", ""]);
}

#[test]
fn a_program_deep_in_the_tree_can_have_the_terminal() {
	// vim in a bash started in the tab's zsh.
	let below = vec![process(10, 1, "bash"), process(11, 2, "vim")];
	assert_eq!(
		listed(Some((11, "vim")), below),
		[
			("bash".into(), 1, None),
			("vim".into(), 2, Some(State::Foreground))
		]
	);
}

#[test]
fn a_server_brought_to_the_front_is_not_called_detached() {
	let below = vec![process(10, 1, "emacs server")];
	assert_eq!(
		listed(Some((10, "emacs server")), below),
		[("emacs server".into(), 1, Some(State::Foreground))]
	);
}

#[test]
fn the_program_in_front_is_shown_even_past_the_most_that_are_read() {
	let below: Vec<_> = (1..=MOST as i32).map(|pid| process(pid, 1, "cc")).collect();
	let programs = listed(Some((9999, "less")), below);
	assert_eq!(programs.len(), MOST + 1);
	assert_eq!(
		programs[0],
		("less".into(), 1, Some(State::Foreground)),
		"first, so that a page too short for the rest has it"
	);
	let mut others = programs[1..].iter();
	assert!(others.all(|(name, _, state)| name == "cc" && state.is_none()));
}
