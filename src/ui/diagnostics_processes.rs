//! The Diagnostics page's Processes section: each tab's shell with its PID
//! and PTY backend, on Linux its cgroup and use, and below it the tree of
//! programs running in it. Built from plain facts, so the page and the
//! report only format what they are given.
use super::process_tree::guides;
use crate::{
	sys::process_tree::{MOST, Process},
	warnings::clean,
};
use std::time::Duration;

/// How a shell's terminal is provided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Backend {
	/// Our own PTY (`posix_openpt`).
	Pty,
	/// The in-process shell, where no program may run.
	InProcess,
}

impl Backend {
	pub(crate) fn name(self) -> &'static str {
		match self {
			Self::Pty => "Our PTY",
			Self::InProcess => "In-process",
		}
	}
}

/// Where the shells' cgroups are, on Linux.
#[cfg_attr(
	not(target_os = "linux"),
	allow(dead_code, reason = "cgroups are a Linux feature; the page says so")
)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Delegation {
	/// Not Linux: there are no cgroups to report.
	#[default]
	Unsupported,
	/// systemd delegated this tree to Arara, and the shells are in its
	/// leaves.
	Tree(String),
	/// No delegated tree: each shell gets a systemd scope, or runs
	/// unaccounted without systemd.
	FallingBack,
}

impl Delegation {
	/// The line under the section's heading, where there is one.
	pub(crate) fn line(&self) -> Option<String> {
		match self {
			Self::Unsupported => None,
			Self::Tree(path) => Some(format!("systemd scope {}", clean(path))),
			Self::FallingBack => Some("not delegated; each shell gets a systemd scope".into()),
		}
	}
}

/// A shell's cgroup: its path under the mount, and what it has used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Cgroup {
	pub path: String,
	pub memory: Option<u64>,
	pub cpu: Option<Duration>,
}

impl Cgroup {
	/// Memory and CPU use, joined, or `None` when neither is known.
	pub(crate) fn use_text(&self) -> Option<String> {
		let parts: Vec<String> = [self.memory.map(memory), self.cpu.map(cpu)]
			.into_iter()
			.flatten()
			.collect();
		(!parts.is_empty()).then(|| parts.join(" \u{b7} "))
	}
}

/// How a program stands to its tab's terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
	/// It has the terminal: what is typed goes to it.
	Foreground,
	/// It left the shell that started it and runs on, as a server does.
	Detached,
}

impl State {
	pub(crate) fn name(self) -> &'static str {
		match self {
			Self::Foreground => "Foreground",
			Self::Detached => "Detached",
		}
	}
}

/// A program running below a shell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Program {
	pub name: String,
	pub pid: i32,
	/// How far below the shell: 1 for a program it started itself.
	pub depth: usize,
	pub state: Option<State>,
}

/// One shell, as the page lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Shell {
	/// The tab it runs in, counting from one.
	pub tab: usize,
	/// The program alone, without its path or arguments.
	pub program: String,
	pub pid: Option<u32>,
	pub state: Option<State>,
	pub backend: Backend,
	pub cgroup: Option<Cgroup>,
	/// What runs in it, each program before those it started.
	pub programs: Vec<Program>,
}

impl Shell {
	/// The PID, or why there is none.
	pub(crate) fn pid_text(&self) -> String {
		match self.pid {
			Some(pid) => pid.to_string(),
			None => "\u{2014}".into(),
		}
	}

	/// The line under the shell: its backend, and its cgroup's use before
	/// the path, which is long and may be cut.
	pub(crate) fn detail(&self) -> String {
		let used = self.cgroup.as_ref().and_then(Cgroup::use_text);
		let path = self.cgroup.as_ref().map(|cgroup| cgroup.path.clone());
		let parts = [Some(self.backend.name().to_owned()), used, path];
		let parts: Vec<String> = parts.into_iter().flatten().collect();
		parts.join(" \u{b7} ")
	}

	/// The report's line for the shell itself.
	pub(crate) fn line(&self) -> String {
		let line = line(&self.program, &self.pid_text(), self.state);
		format!("{line} \u{b7} {}", self.backend.name())
	}
}

/// A program's line in the report.
fn line(name: &str, pid: &str, state: Option<State>) -> String {
	let state = state.map_or(String::new(), |state| format!(" \u{b7} {}", state.name()));
	format!("{name} \u{b7} PID {pid}{state}")
}

/// What the app knows about a shell, before the page formats it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Facts {
	pub tab: usize,
	/// The command as started, which may be a path.
	pub command: String,
	pub pid: Option<u32>,
	pub backend: Backend,
	pub cgroup: Option<Cgroup>,
	/// The program that has the terminal in the shell's place, and its name.
	pub job: Option<(i32, String)>,
	/// What runs below the shell, with what each is called.
	pub below: Vec<(Process, Option<String>)>,
}

/// Every shell, in tab order, with the program alone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Processes {
	pub delegation: Delegation,
	pub shells: Vec<Shell>,
}

/// The page's processes, from the app's facts: tab order, each command's
/// program alone, and the delegation as it is.
pub(crate) fn processes(mut facts: Vec<Facts>, delegation: Delegation) -> Processes {
	facts.sort_by_key(|fact| (fact.tab, fact.pid.unwrap_or(u32::MAX)));
	let shells = facts
		.into_iter()
		.map(|fact| Shell {
			tab: fact.tab,
			program: clean(&program(&fact.command)),
			pid: fact.pid,
			state: (fact.pid.is_some() && fact.job.is_none()).then_some(State::Foreground),
			programs: programs(fact.below, fact.job),
			backend: fact.backend,
			cgroup: fact.cgroup.map(|cgroup| Cgroup {
				path: clean(&cgroup.path),
				..cgroup
			}),
		})
		.collect();
	Processes { delegation, shells }
}

/// The programs `below` a shell, and the `job` that has its terminal, which
/// is one of them unless the system does not list them.
fn programs(below: Vec<(Process, Option<String>)>, job: Option<(i32, String)>) -> Vec<Program> {
	let front = job.as_ref().map(|(pid, _)| *pid);
	let listed = below.iter().any(|(process, _)| Some(process.pid) == front);
	let missing = job.filter(|_| !listed).map(|(pid, name)| Program {
		name: clean(&name),
		pid,
		depth: 1,
		state: Some(State::Foreground),
	});
	let below = below.into_iter().map(|(process, name)| Program {
		name: name.map_or_else(|| "A program".into(), |name| clean(&name)),
		pid: process.pid,
		depth: process.depth,
		state: if Some(process.pid) == front {
			Some(State::Foreground)
		} else {
			process.detached.then_some(State::Detached)
		},
	});
	missing.into_iter().chain(below).collect()
}

/// The program a command names, without its directory or arguments.
pub(crate) fn program(command: &str) -> String {
	let name = command
		.rsplit('/')
		.find(|part| !part.is_empty())
		.unwrap_or_default()
		.trim();
	if name.is_empty() {
		"shell".into()
	} else {
		name.to_owned()
	}
}

/// Bytes in binary units, one decimal from KiB up.
pub(crate) fn memory(bytes: u64) -> String {
	const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
	if bytes < 1024 {
		return format!("{bytes} B");
	}
	let mut value = bytes as f64;
	let mut unit = 0;
	while value >= 1024.0 && unit + 1 < UNITS.len() {
		value /= 1024.0;
		unit += 1;
	}
	// Rounding can carry into the next unit: 1 MiB - 1 B is 1024.0 KiB
	// before it is 1.0 MiB.
	if unit + 1 < UNITS.len() && format!("{value:.1}").parse::<f64>() == Ok(1024.0) {
		value /= 1024.0;
		unit += 1;
	}
	format!("{value:.1} {}", UNITS[unit])
}

/// A duration of CPU time: milliseconds under a second, seconds under a
/// minute, then minutes and hours.
pub(crate) fn cpu(time: Duration) -> String {
	let millis = time.as_millis();
	if millis < 1000 {
		return format!("{millis} ms");
	}
	let seconds = time.as_secs();
	if seconds < 60 {
		return format!("{:.1} s", time.as_secs_f64());
	}
	let minutes = seconds / 60;
	if minutes < 60 {
		return format!("{minutes} min {} s", seconds % 60);
	}
	format!("{} h {} min", minutes / 60, minutes % 60)
}

/// The report's rows for the section, empty when there are no shells.
pub(crate) fn rows(processes: &Processes) -> Vec<(String, String)> {
	if processes.shells.is_empty() {
		return Vec::new();
	}
	let mut rows = Vec::new();
	if let Some(line) = processes.delegation.line() {
		rows.push(("Delegation".into(), line));
	}
	for shell in &processes.shells {
		rows.push((format!("Tab {}", shell.tab), shell.line()));
		if let Some(cgroup) = &shell.cgroup {
			let value = match cgroup.use_text() {
				Some(used) => format!("{} \u{b7} {used}", cgroup.path),
				None => cgroup.path.clone(),
			};
			rows.push(("cgroup".into(), value));
		}
		let depths: Vec<usize> = shell.programs.iter().map(|program| program.depth).collect();
		for (program, guide) in shell.programs.iter().zip(guides(&depths)) {
			let line = line(&program.name, &program.pid.to_string(), program.state);
			rows.push((String::new(), format!("{}{line}", guide.text())));
		}
		if shell.programs.len() >= MOST {
			rows.push((String::new(), format!("at most {MOST} are listed")));
		}
	}
	rows
}

#[cfg(test)]
#[path = "diagnostics_processes_property_tests.rs"]
mod property_tests;
#[cfg(test)]
#[path = "diagnostics_processes_tests.rs"]
mod tests;
