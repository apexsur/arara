//! What the Diagnostics page reads from the app: every shell with its tab
//! and backend, the cgroup each sits in, and whether systemd delegated the
//! tree. The page's model formats it.
use super::App;
use crate::{
	sys::{
		process,
		process_tree::{self, Process},
	},
	ui::diagnostics_processes::{Backend, Cgroup, Delegation, Facts, Processes, processes as build},
};

/// Every shell in the app, focused pane or not, in tab order.
pub(super) fn processes(app: &App) -> Processes {
	let facts = app
		.all_sessions()
		.map(|session| Facts {
			tab: app.tab_of(session.id).map_or(0, |tab| tab + 1),
			command: session.command().to_owned(),
			pid: session.pid(),
			backend: if session.in_process() {
				Backend::InProcess
			} else {
				Backend::Pty
			},
			cgroup: session.pid().and_then(cgroup),
			job: session.job().map(|job| (job.pid, job.name)),
			below: below(session.id, session.pid()),
		})
		.collect();
	build(facts, delegation())
}

/// What runs below the shell `pid` of tab `tab`, with what each is called.
fn below(tab: u64, pid: Option<u32>) -> Vec<(Process, Option<String>)> {
	let Some(pid) = pid else {
		return Vec::new();
	};
	#[cfg(target_os = "linux")]
	let members = crate::cgroup::usage::members(tab, pid);
	#[cfg(not(target_os = "linux"))]
	let (_, members) = (tab, Vec::new());
	let programs = process_tree::below(pid as i32, &members).into_iter();
	programs
		.map(|program| (process::name(program.pid), program))
		.map(|(name, program)| (program, name))
		.collect()
}

/// The terminal's fonts, as the page names them.
pub(super) fn fonts(app: &App) -> crate::ui::diagnostics_fonts::Fonts {
	let facts = app.fonts.font_facts();
	crate::ui::diagnostics_fonts::fonts(&facts.primary, &facts.fallbacks, &facts.system)
}

#[cfg(target_os = "linux")]
fn delegation() -> Delegation {
	match crate::cgroup::delegated_path() {
		Some(path) => Delegation::Tree(path.display().to_string()),
		None => Delegation::FallingBack,
	}
}

#[cfg(not(target_os = "linux"))]
fn delegation() -> Delegation {
	Delegation::Unsupported
}

#[cfg(target_os = "linux")]
fn cgroup(pid: u32) -> Option<Cgroup> {
	let usage = crate::cgroup::usage::of(pid)?;
	Some(Cgroup {
		path: usage.path,
		memory: usage.memory,
		cpu: usage.cpu,
	})
}

#[cfg(not(target_os = "linux"))]
fn cgroup(_pid: u32) -> Option<Cgroup> {
	None
}

#[cfg(test)]
#[path = "diagnostics_data_tests.rs"]
mod tests;
