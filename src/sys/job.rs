//! Which process stands for a job. A terminal knows a job by its process
//! group, named after the process that leads it, a pipeline's first
//! program. That one often ends first (`dmesg | less`), and then its number
//! finds nothing: no name, no directory.

/// The process that stands for `group`, a job `shell` started: its leader
/// while it runs, else the oldest program still in it. `None` when none is
/// left, or none can be seen.
#[cfg(target_os = "linux")]
pub(crate) fn standing(shell: i32, group: i32) -> Option<i32> {
	if group_of(group) == Some(group) {
		return Some(group);
	}
	// The job may be another shell's, started in this one.
	let (mut found, mut parents) = (None, vec![shell]);
	while let Some(parent) = parents.pop() {
		for pid in children(parent) {
			if group_of(pid) == Some(group) {
				found = Some(found.map_or(pid, |oldest: i32| oldest.min(pid)));
			}
			parents.push(pid);
		}
	}
	found
}

#[cfg(target_os = "macos")]
pub(crate) fn standing(_shell: i32, group: i32) -> Option<i32> {
	// The list may hold programs that ended; those have no name any more.
	let mut members = members(group);
	members.retain(|&pid| super::process::name(pid).is_some());
	let leader = members.contains(&group).then_some(group);
	leader.or_else(|| members.into_iter().min())
}

/// Where a group's members cannot be listed, its leader; on Windows the
/// foreground is a process to begin with.
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) fn standing(_shell: i32, group: i32) -> Option<i32> {
	Some(group)
}

/// The group process `pid` is in, unless it has ended.
#[cfg(target_os = "linux")]
fn group_of(pid: i32) -> Option<i32> {
	stat(pid).map(|stat| stat.group)
}

/// What `/proc/<pid>/stat` says of a running process.
#[cfg(target_os = "linux")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Stat {
	pub parent: i32,
	pub group: i32,
}

/// Process `pid`'s parent and group, unless it has ended.
#[cfg(target_os = "linux")]
pub(super) fn stat(pid: i32) -> Option<Stat> {
	living(&std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?)
}

/// The parent and group in a `/proc/<pid>/stat` line, `pid (name) state
/// parent group …`, unless the process is a zombie or gone. The name may
/// hold anything, parentheses and spaces included.
#[cfg(target_os = "linux")]
fn living(stat: &str) -> Option<Stat> {
	let mut fields = stat.rsplit_once(')')?.1.split_ascii_whitespace();
	let state = fields.next()?;
	let mut number = || fields.next()?.parse().ok();
	let (parent, group) = (number()?, number()?);
	(!matches!(state, "Z" | "X" | "x")).then_some(Stat { parent, group })
}

/// Every process that `parent` started, from any of its threads.
#[cfg(target_os = "linux")]
pub(super) fn children(parent: i32) -> impl Iterator<Item = i32> {
	let threads = std::fs::read_dir(format!("/proc/{parent}/task"))
		.into_iter()
		.flatten();
	let lists = threads
		.flatten()
		.filter_map(|thread| std::fs::read_to_string(thread.path().join("children")).ok());
	lists.flat_map(|list| {
		let pids = list
			.split_ascii_whitespace()
			.filter_map(|pid| pid.parse().ok());
		pids.collect::<Vec<i32>>()
	})
}

/// The processes in `group`.
#[cfg(target_os = "macos")]
fn members(group: i32) -> Vec<i32> {
	listed(|buffer, size| {
		// SAFETY: `listed` gives a buffer of `size` bytes to write process
		// IDs into; returns how many it wrote.
		unsafe { libc::proc_listpgrppids(group, buffer, size) }
	})
}

/// The process IDs `list` writes into the buffer it is given with its size
/// in bytes, at most 256; it returns how many, or 0 or less for an error.
#[cfg(target_os = "macos")]
pub(super) fn listed(list: impl FnOnce(*mut libc::c_void, i32) -> i32) -> Vec<i32> {
	let mut pids = [0i32; 256];
	let count = list(pids.as_mut_ptr().cast(), size_of_val(&pids) as i32);
	let count = usize::try_from(count).unwrap_or(0).min(pids.len());
	pids[..count].to_vec()
}

#[cfg(all(test, unix))]
#[path = "job_tests.rs"]
mod tests;
