//! Tests of reading a shell's cgroup and use from `/proc` and cgroupfs.
use super::{MOUNT, cpu, is_tabs_own, members, memory, of, path, processes};
use crate::scratch_tests::Scratch;
use std::time::Duration;

#[test]
fn a_cgroup_path_comes_from_the_unified_hierarchy_alone() {
	assert_eq!(
		path("0::/user.slice/app-arara-terminal-1.scope/tab-3\n").as_deref(),
		Some("/user.slice/app-arara-terminal-1.scope/tab-3")
	);
	assert_eq!(path("0::/\n").as_deref(), Some("/"));
	// Hybrid hierarchies list more than the unified one.
	assert_eq!(path("0::/user.slice\n1:cpu:/user.slice\n"), None);
	// Not cgroup2, not absolute, or missing.
	assert_eq!(path("2:cpu:/user.slice\n"), None);
	assert_eq!(path("0::user.slice\n"), None);
	assert_eq!(path(""), None);
}

#[test]
fn memory_current_is_the_number_it_holds() {
	assert_eq!(memory("0\n"), Some(0));
	assert_eq!(memory("1536\n"), Some(1536));
	assert_eq!(memory(" 42 "), Some(42));
	assert_eq!(memory(""), None);
	assert_eq!(memory("12 KiB"), None);
	assert_eq!(memory("-1"), None);
}

#[test]
fn our_own_process_has_a_unified_cgroup() {
	// The kernel gives every Linux process a cgroup2 path, even the root.
	let usage = of(std::process::id()).expect("our own cgroup");
	assert!(usage.path.starts_with('/'), "{usage:?}");
	// Whatever the mount grants, the numbers are absent or parsable.
	let _ = (usage.memory, usage.cpu);
}

#[test]
fn a_process_that_is_gone_has_no_cgroup() {
	// A pid no process can have: u32::MAX is above pid_max.
	assert_eq!(of(u32::MAX), None);
}

#[test]
fn cpu_use_is_the_usage_usec_total() {
	let stat = "usage_usec 2500\nuser_usec 1000\nsystem_usec 1500\nnr_periods 0\n";
	assert_eq!(cpu(stat), Some(Duration::from_micros(2500)));
	assert_eq!(cpu("usage_usec 0\n"), Some(Duration::ZERO));
	// Other keys around it, and no key at all.
	assert_eq!(
		cpu("user_usec 1\nusage_usec 9\nsystem_usec 2\n"),
		Some(Duration::from_micros(9))
	);
	assert_eq!(cpu("user_usec 1\n"), None);
	assert_eq!(cpu("usage_usec nope\n"), None);
	assert_eq!(cpu(""), None);
}

#[test]
fn only_a_cgroup_made_for_the_tab_is_searched_for_its_programs() {
	let scope = "/user.slice/app.slice/app-arara-terminal-9.scope";
	for (path, own) in [
		(format!("{scope}/tab-2"), true),
		(format!("{scope}/tab-3"), false),
		(format!("{scope}/tab-22"), false),
		(
			"/user.slice/app-arara.slice/app-arara-42.scope".into(),
			true,
		),
		(
			"/user.slice/app-arara.slice/app-arara-43.scope".into(),
			false,
		),
		// The whole session's, when nothing gave the shell one of its own:
		// everything the user runs would be listed.
		("/user.slice/user-1000.slice/session-1.scope".into(), false),
		(format!("{scope}/terminal"), false),
		("/".into(), false),
	] {
		assert_eq!(is_tabs_own(&path, 2, 42), own, "{path}");
	}
}

#[test]
fn a_shell_that_shares_its_cgroup_or_is_gone_has_no_members() {
	// These tests run in no tab's cgroup of their own.
	assert_eq!(members(u64::MAX, std::process::id()), []);
	assert_eq!(members(1, u32::MAX), []);
}

#[test]
fn the_leaf_a_tree_makes_for_a_tab_is_known_as_the_tabs_own() {
	use crate::cgroup_tree::leaf_name;
	for tab in [0, 1, 7, u64::MAX] {
		let path = format!("/app-arara-terminal-9.scope/{}", leaf_name(tab));
		assert!(is_tabs_own(&path, tab, 42), "{path}");
		assert!(!is_tabs_own(&path, tab ^ 1, 42), "{path}");
		assert!(!is_tabs_own(&format!("{path}/inner"), tab, 42), "below it");
	}
}

#[test]
fn a_cgroups_processes_are_all_the_kernel_lists() {
	let dir = Scratch::new("cgroup-usage", "procs");
	assert_eq!(processes(&dir), [], "a cgroup that is gone");
	let list = |text: &str| {
		std::fs::write(dir.join("cgroup.procs"), text).unwrap();
		processes(&dir)
	};
	assert_eq!(list(""), [], "one that is empty");
	assert_eq!(list("4101\n"), [4101]);
	assert_eq!(list("4180\n4101\n4181\n"), [4180, 4101, 4181]);
}

#[test]
fn the_kernels_own_list_of_our_cgroup_has_us_in_it() {
	let ours = std::process::id() as i32;
	let text = std::fs::read_to_string("/proc/self/cgroup").unwrap();
	let Some(path) = path(&text) else {
		return eprintln!("skipped: not on cgroup2 alone");
	};
	let dir = std::path::Path::new(MOUNT).join(path.trim_start_matches('/'));
	if !dir.join("cgroup.procs").exists() {
		return eprintln!("skipped: the cgroup is not mounted here");
	}
	assert!(processes(&dir).contains(&ours), "{}", dir.display());
}
