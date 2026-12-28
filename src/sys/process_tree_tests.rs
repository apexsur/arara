//! Reading the programs below a shell: the order and depth on made-up
//! processes, and real shells with real programs.
use super::{MOST, tree};

/// The tree below shell 1 of `processes`, given as (id, parent), with
/// `members` in its cgroup.
fn made_up(processes: &[(i32, i32)], members: &[i32]) -> Vec<(i32, usize, bool)> {
	let children = |of: i32| -> Vec<i32> {
		let started = processes.iter().filter(|(_, parent)| *parent == of);
		started.map(|(pid, _)| *pid).collect()
	};
	let parent = |of: i32| {
		let found = processes.iter().find(|(pid, _)| *pid == of);
		found.map(|(_, parent)| *parent)
	};
	(tree(1, members, children, parent).into_iter())
		.map(|process| (process.pid, process.depth, process.detached))
		.collect()
}

#[test]
fn each_program_comes_before_what_it_started_oldest_first() {
	let processes = [(30, 1), (10, 1), (12, 10), (11, 10), (20, 11), (31, 30)];
	assert_eq!(
		made_up(&processes, &[]),
		[
			(10, 1, false),
			(11, 2, false),
			(20, 3, false),
			(12, 2, false),
			(30, 1, false),
			(31, 2, false),
		]
	);
}

#[test]
fn a_shell_at_its_prompt_has_nothing_below() {
	assert_eq!(made_up(&[], &[]), []);
	assert_eq!(made_up(&[(9, 2)], &[1]), [], "another shell's program");
}

#[test]
fn a_server_that_left_the_shell_is_found_in_its_cgroup_with_its_panes() {
	// `tmux`: the client 10 under the shell; the server 11, taken over by
	// init (0 here), with a pane 12 running 13.
	let processes = [(1, 5), (10, 1), (11, 0), (12, 11), (13, 12)];
	assert_eq!(
		made_up(&processes, &[1, 10, 11, 12, 13]),
		[
			(10, 1, false),
			(11, 1, true),
			(12, 2, false),
			(13, 3, false),
		]
	);
}

#[test]
fn a_server_found_twice_is_listed_once() {
	// 20 is in the shell's tree and its cgroup; 21, left behind, too.
	let processes = [(1, 5), (20, 1), (21, 0), (22, 21)];
	assert_eq!(
		made_up(&processes, &[22, 21, 20, 1]),
		[(20, 1, false), (21, 1, true), (22, 2, false)]
	);
	// One that ended meanwhile has no parent any more.
	assert_eq!(made_up(&processes, &[1, 20, 99]), [(20, 1, false)]);
}

#[test]
fn ids_used_again_while_reading_cannot_make_a_cycle() {
	assert_eq!(
		made_up(&[(2, 1), (3, 2), (2, 3), (1, 3)], &[]),
		[(2, 1, false), (3, 2, false)]
	);
}

#[test]
fn a_shell_with_thousands_of_programs_is_read_only_so_far() {
	let wide: Vec<(i32, i32)> = (2..3000).map(|pid| (pid, 1)).collect();
	let found = made_up(&wide, &[]);
	assert_eq!(found.len(), MOST);
	assert_eq!(found[MOST - 1], (MOST as i32 + 1, 1, false));
	let deep: Vec<(i32, i32)> = (2..3000).map(|pid| (pid, pid - 1)).collect();
	assert_eq!(made_up(&deep, &[]).len(), MOST);
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn a_real_shells_programs_are_found_with_their_depths() {
	use super::{Process, below};
	use crate::sys::process::name;
	use std::{process::Command, time::Duration};
	let mut shell = Command::new("/bin/sh")
		.args([
			"-c",
			"/bin/sh -c 'sleep 30; :' & sleep 31 & read line; kill 0",
		])
		.stdin(std::process::Stdio::piped())
		.spawn()
		.unwrap();
	let named = |process: &Process| (name(process.pid).unwrap_or_default(), process.depth);
	let wanted =
		[("sh", 1), ("sleep", 2), ("sleep", 1)].map(|(name, depth)| (name.to_owned(), depth));
	let found = (0..500).find_map(|_| {
		std::thread::sleep(Duration::from_millis(10));
		let mut found: Vec<_> = below(shell.id() as i32, &[]).iter().map(named).collect();
		found.iter_mut().for_each(|(name, _)| {
			// `sh` is bash, dash or another, by its own name.
			if name.ends_with("sh") {
				*name = "sh".into();
			}
		});
		(found == wanted).then_some(found)
	});
	for process in below(shell.id() as i32, &[]) {
		let _ = Command::new("kill").arg(process.pid.to_string()).status();
	}
	let _ = shell.kill();
	shell.wait().unwrap();
	assert!(found.is_some(), "sh and two sleeps");
	assert_eq!(below(shell.id() as i32, &[]), []);
}

#[cfg(target_os = "linux")]
#[test]
fn a_real_program_left_behind_is_found_by_its_cgroup() {
	use super::{Process, below};
	use std::process::Command;
	// The subshell starts `sleep` and ends, so init or systemd takes it.
	let output = Command::new("/bin/sh")
		.args(["-c", "(sleep 30 >/dev/null 2>&1 & echo $!)"])
		.output()
		.unwrap();
	let pid: i32 = String::from_utf8_lossy(&output.stdout)
		.trim()
		.parse()
		.unwrap();
	let ours = std::process::id() as i32;
	let found = below(ours, &[ours, pid]);
	let _ = Command::new("kill").arg(pid.to_string()).status();
	let left = Process {
		pid,
		depth: 1,
		detached: true,
	};
	assert!(found.contains(&left), "{found:?}");
}

/// The tree of `processes` below `pid`, by going through all of them again
/// for each: slow, and plain to see right.
fn plainly(processes: &[(i32, i32)], pid: i32, depth: usize, out: &mut Vec<(i32, usize, bool)>) {
	let mut started: Vec<i32> = (processes.iter())
		.filter(|(_, parent)| *parent == pid)
		.map(|(pid, _)| *pid)
		.collect();
	started.sort_unstable();
	for pid in started {
		out.push((pid, depth, false));
		plainly(processes, pid, depth + 1, out);
	}
}

#[test]
fn any_tree_is_read_as_a_plain_walk_reads_it() {
	let mut state = 0x9e37_79b9_7f4a_7c15u64;
	let mut random = |below: usize| {
		state ^= state << 13;
		state ^= state >> 7;
		state ^= state << 17;
		(state % below as u64) as usize
	};
	for case in 0..300 {
		// Each process is started by one before it: the shell, 1, by nobody.
		let count = 1 + random(60);
		let mut pids = vec![1];
		let mut processes = Vec::new();
		for i in 0..count {
			// Not in the order of their numbers, which start again at the end.
			let pid = 2 + ((i * 37 + case) % 61) as i32;
			processes.push((pid, pids[random(pids.len())]));
			pids.push(pid);
		}
		let mut expected = Vec::new();
		plainly(&processes, 1, 1, &mut expected);
		assert_eq!(made_up(&processes, &[]), expected, "{processes:?}");
		assert_eq!(expected.len(), count);
		// The shell's cgroup holds the same ones, so nothing is added.
		assert_eq!(made_up(&processes, &pids), expected, "{processes:?}");
	}
}

#[test]
fn two_servers_are_both_found_oldest_first() {
	// tmux and an ssh-agent; the pane 41 has a program that left it, 42.
	let processes = [(1, 5), (40, 0), (41, 40), (30, 0), (42, 0)];
	assert_eq!(
		made_up(&processes, &[42, 41, 40, 30, 1]),
		[(30, 1, true), (40, 1, true), (41, 2, false), (42, 1, true)]
	);
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn a_program_that_ended_is_not_listed_even_before_it_is_waited_for() {
	use super::below;
	use std::{process::Command, time::Duration};
	let ours = std::process::id() as i32;
	let mut child = Command::new("sleep").arg("0.2").spawn().unwrap();
	let pid = child.id() as i32;
	let listed = || below(ours, &[]).iter().any(|process| process.pid == pid);
	assert!(listed(), "running");
	let gone = (0..500).any(|_| {
		std::thread::sleep(Duration::from_millis(10));
		!listed()
	});
	assert!(gone, "ended");
	child.wait().unwrap();
	assert!(!listed(), "waited for");
}

#[cfg(target_os = "linux")]
#[test]
fn a_real_server_is_found_with_what_it_runs() {
	use super::{Process, below};
	use crate::sys::process::name;
	use std::{process::Command, time::Duration};
	// A shell left behind that runs a program, as tmux runs its panes.
	let output = Command::new("/bin/sh")
		.args(["-c", "(/bin/sh -c 'sleep 30; :' >/dev/null 2>&1 & echo $!)"])
		.output()
		.unwrap();
	let server: i32 = String::from_utf8_lossy(&output.stdout)
		.trim()
		.parse()
		.unwrap();
	let ours = std::process::id() as i32;
	let found = (0..500).find_map(|_| {
		std::thread::sleep(Duration::from_millis(10));
		let found = below(ours, &[ours, server]);
		let at = found.iter().position(|process| process.pid == server)?;
		let pane = found.get(at + 1).filter(|pane| pane.depth == 2)?.clone();
		(name(pane.pid)? == "sleep").then_some((found[at].clone(), pane))
	});
	let (left, pane) = found.expect("the server and its program");
	for pid in [pane.pid, server] {
		let _ = Command::new("kill").arg(pid.to_string()).status();
	}
	let expected = Process {
		pid: server,
		depth: 1,
		detached: true,
	};
	assert_eq!(left, expected);
	assert!(!pane.detached, "it is the server's own");
}
