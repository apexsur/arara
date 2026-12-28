//! A shell's cgroup and its use: the path from `/proc/<pid>/cgroup`, and
//! `memory.current` and `cpu.stat` from the cgroup2 mount. Everything is
//! best effort, since a shell may exit or its leaf be removed while the
//! Diagnostics page reads it.
use std::{fs, path::Path, time::Duration};

/// The cgroup2 mount systemd uses.
const MOUNT: &str = "/sys/fs/cgroup";

/// Where a shell is, and what its cgroup has used so far.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Usage {
	/// The path under the mount, as `/proc` writes it.
	pub path: String,
	pub memory: Option<u64>,
	pub cpu: Option<Duration>,
}

/// The cgroup of `pid` and its use; `None` when it has no unified cgroup
/// or is already gone.
pub(crate) fn of(pid: u32) -> Option<Usage> {
	let text = fs::read_to_string(format!("/proc/{pid}/cgroup")).ok()?;
	let path = path(&text)?;
	let dir = Path::new(MOUNT).join(path.trim_start_matches('/'));
	let memory = fs::read_to_string(dir.join("memory.current"))
		.ok()
		.and_then(|text| memory(&text));
	let cpu = fs::read_to_string(dir.join("cpu.stat"))
		.ok()
		.and_then(|text| cpu(&text));
	Some(Usage { path, memory, cpu })
}

/// The processes in the cgroup of tab `tab`'s shell `pid`, which has them
/// all even when they left the shell; none when the cgroup is not the
/// tab's own.
pub(crate) fn members(tab: u64, pid: u32) -> Vec<i32> {
	let path = fs::read_to_string(format!("/proc/{pid}/cgroup"))
		.ok()
		.and_then(|text| path(&text))
		.filter(|path| is_tabs_own(path, tab, pid));
	path.map_or_else(Vec::new, |path| {
		processes(&Path::new(MOUNT).join(path.trim_start_matches('/')))
	})
}

/// The processes the cgroup at `dir` lists; none when it is gone.
fn processes(dir: &Path) -> Vec<i32> {
	let list = fs::read_to_string(dir.join("cgroup.procs")).unwrap_or_default();
	list.lines().filter_map(|pid| pid.parse().ok()).collect()
}

/// Whether `path` is a cgroup made for one tab: its leaf in the delegated
/// tree, or the scope of its shell.
fn is_tabs_own(path: &str, tab: u64, pid: u32) -> bool {
	let name = path.rsplit('/').next().unwrap_or_default();
	name == crate::cgroup_tree::leaf_name(tab) || name == super::shell_scope_name(pid)
}

/// The unified path in a `/proc/<pid>/cgroup` file: only cgroup2, and only
/// when it is the whole hierarchy and absolute.
pub(crate) fn path(proc_cgroup: &str) -> Option<String> {
	let mut lines = proc_cgroup.lines();
	let (Some(line), None) = (lines.next(), lines.next()) else {
		return None;
	};
	let path = line.strip_prefix("0::")?;
	path.starts_with('/').then(|| path.to_owned())
}

/// A `memory.current` file's bytes.
pub(crate) fn memory(text: &str) -> Option<u64> {
	text.trim().parse().ok()
}

/// The `usage_usec` total in a `cpu.stat` file.
pub(crate) fn cpu(text: &str) -> Option<Duration> {
	let micros = text
		.lines()
		.find_map(|line| line.strip_prefix("usage_usec "))?
		.trim()
		.parse::<u64>()
		.ok()?;
	Some(Duration::from_micros(micros))
}

#[cfg(test)]
#[path = "usage_property_tests.rs"]
mod property_tests;
#[cfg(test)]
#[path = "usage_tests.rs"]
mod tests;
