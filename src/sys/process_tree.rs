//! The programs a shell started, and those they started in turn, in the
//! order a tree lists them: each one before its own.
use std::collections::HashSet;

/// Most programs read for one shell: a build can start hundreds.
pub(crate) const MOST: usize = 256;

/// A program somewhere below a shell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Process {
	pub pid: i32,
	/// How far below the shell: 1 for a program it started itself.
	pub depth: usize,
	/// Whether it left the shell that started it, as a server does.
	pub detached: bool,
}

/// Every program below `shell`, oldest first at each level, then the ones
/// among `members`, the processes of the shell's cgroup, that left it.
pub(crate) fn below(shell: i32, members: &[i32]) -> Vec<Process> {
	tree(shell, members, listing(shell), parent)
}

/// [`below`], with what each process started from `children` and who
/// started it from `parent`, `None` for one that has ended.
fn tree(
	shell: i32,
	members: &[i32],
	children: impl Fn(i32) -> Vec<i32>,
	parent: impl Fn(i32) -> Option<i32>,
) -> Vec<Process> {
	let (mut found, mut seen) = (Vec::new(), HashSet::from([shell]));
	branch(children(shell), false, &children, &mut seen, &mut found);
	let left = |pid: &i32| {
		let outside = |parent| !members.contains(&parent);
		// The ones found already need no look at who started them.
		!seen.contains(pid) && parent(*pid).is_some_and(outside)
	};
	let left = members.iter().copied().filter(left).collect();
	branch(left, true, &children, &mut seen, &mut found);
	found
}

/// Adds `roots` to `found`, each with everything below it from `children`
/// but what was `seen` before.
fn branch(
	mut roots: Vec<i32>,
	detached: bool,
	children: impl Fn(i32) -> Vec<i32>,
	seen: &mut HashSet<i32>,
	found: &mut Vec<Process>,
) {
	// On the stack the oldest lies on top.
	let newest_first = |a: &i32, b: &i32| b.cmp(a);
	roots.sort_unstable_by(newest_first);
	let mut stack: Vec<(i32, usize)> = roots.into_iter().map(|pid| (pid, 1)).collect();
	while let Some((pid, depth)) = stack.pop() {
		// An ID given to a new process while we read could make a cycle.
		if found.len() == MOST || !seen.insert(pid) {
			continue;
		}
		found.push(Process {
			pid,
			depth,
			detached: detached && depth == 1,
		});
		let mut started = children(pid);
		started.sort_unstable_by(newest_first);
		stack.extend(started.into_iter().map(|pid| (pid, depth + 1)));
	}
}

/// What each process started, as the system lists it now.
#[cfg(target_os = "linux")]
fn listing(_shell: i32) -> impl Fn(i32) -> Vec<i32> {
	|pid| {
		super::job::children(pid)
			.filter(|&pid| parent(pid).is_some())
			.collect()
	}
}

#[cfg(target_os = "macos")]
fn listing(_shell: i32) -> impl Fn(i32) -> Vec<i32> {
	|pid| {
		let mut children = super::job::listed(|buffer, size| {
			// SAFETY: `listed` gives a buffer of `size` bytes to write
			// process IDs into; returns how many it wrote.
			unsafe { libc::proc_listchildpids(pid, buffer, size) }
		});
		children.retain(|&pid| super::process::name(pid).is_some());
		children
	}
}

/// On Windows one list of every process answers for all of them.
#[cfg(windows)]
fn listing(shell: i32) -> impl Fn(i32) -> Vec<i32> {
	let started = super::pty::started_below(shell);
	move |pid| {
		let by_it = started.iter().filter(|&&(_, parent)| parent == pid);
		by_it.map(|&(child, _)| child).collect()
	}
}

/// Where the system's list is not read yet, no process has any.
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn listing(_shell: i32) -> impl Fn(i32) -> Vec<i32> {
	|_| Vec::new()
}

/// Who started `pid`, or took it over; `None` once it has ended.
#[cfg(target_os = "linux")]
fn parent(pid: i32) -> Option<i32> {
	super::job::stat(pid).map(|stat| stat.parent)
}

/// Only Linux has cgroups to find detached programs by.
#[cfg(not(target_os = "linux"))]
fn parent(_pid: i32) -> Option<i32> {
	None
}

#[cfg(test)]
#[path = "process_tree_tests.rs"]
mod tests;
