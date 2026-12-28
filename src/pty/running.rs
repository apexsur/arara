//! Whether a program other than the shell has the terminal: the job in the
//! foreground, as `tcgetpgrp` reports it, is not the shell's own group.
//! Closing a tab then ends that program too, so the app asks first.

/// What names a program whose name the system does not give.
pub(crate) const UNNAMED: &str = "A program";

/// The program that has a terminal in its shell's place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Job {
	pub name: String,
	pub pid: i32,
}

/// The job in the foreground when it is not the shell's (`shell`, which
/// leads its own group), by the process `standing` for it; `None` while the
/// shell has the terminal, or when either is unknown, so a tab whose state
/// cannot be read closes as before.
pub(crate) fn job(
	shell: Option<u32>,
	foreground: Option<i32>,
	standing: impl FnOnce(i32, i32) -> Option<i32>,
	name: impl FnOnce(i32) -> Option<String>,
) -> Option<Job> {
	let (shell, group) = (i32::try_from(shell?).ok()?, foreground?);
	(group != shell).then(|| {
		let pid = standing(shell, group).unwrap_or(group);
		let name = name(pid).unwrap_or_else(|| UNNAMED.to_owned());
		Job { name, pid }
	})
}
