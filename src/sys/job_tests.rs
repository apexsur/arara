//! Which process stands for a job, asked of real pipelines on real
//! terminals, and of the lines Linux describes processes with.
use super::standing;
use crate::{
	busy_tests::{read_all, retry_busy},
	sys::{
		process,
		pty::{self, Pair, WindowSize},
		spawn::{Child, Command, spawn},
	},
};
use std::time::{Duration, Instant};

/// Whether this system says who is in a group.
const LISTED: bool = cfg!(any(target_os = "linux", target_os = "macos"));

/// `script` in an interactive shell, which gives each job a group of its
/// own and that group the terminal. What it prints is read, as a window does.
fn interactive(script: &str) -> (Pair, Child) {
	let pair = pty::open(WindowSize::default()).unwrap();
	let shell = Command::new("/bin/sh")
		.env("ENV", "/dev/null")
		.arg("-i")
		.arg("-c")
		.arg(script);
	read_all(&pair.master);
	let shell = retry_busy(|| spawn(&shell, &pair.slave)).unwrap();
	(pair, shell)
}

/// The job's group, and the name of the process standing for it, once that
/// is `wanted` or five seconds have passed.
fn settled(pair: &Pair, shell: &Child, wanted: &str) -> (i32, Option<(i32, String)>) {
	let (start, shell) = (Instant::now(), shell.id() as i32);
	loop {
		let group = pty::foreground(&pair.master).unwrap_or(shell);
		let stands = standing(shell, group).and_then(|pid| Some((pid, process::name(pid)?)));
		let found = group != shell && stands.as_ref().is_some_and(|(_, name)| name == wanted);
		if found || start.elapsed() > Duration::from_secs(5) {
			return (group, stands);
		}
		std::thread::sleep(Duration::from_millis(10));
	}
}

fn end(mut shell: Child) {
	shell.hang_up().unwrap();
	shell.wait().unwrap();
}

#[test]
fn a_running_leader_stands_for_its_group() {
	if !LISTED {
		return;
	}
	for script in ["sleep 5; :", "sleep 5 | cat; :"] {
		let (pair, shell) = interactive(script);
		let (group, stands) = settled(&pair, &shell, "sleep");
		assert_eq!(stands, Some((group, "sleep".to_owned())), "{script}");
		end(shell);
	}
}

#[test]
fn the_oldest_program_left_stands_for_a_pipeline_whose_first_has_ended() {
	if !LISTED {
		return;
	}
	for (script, left) in [
		("true | sleep 5; :", "sleep"),
		("true | sleep 5 | cat; :", "sleep"),
		("true | true | cat < /dev/tty; :", "cat"),
	] {
		let (pair, shell) = interactive(script);
		let (group, stands) = settled(&pair, &shell, left);
		let (pid, name) = stands.expect(script);
		assert_eq!(name, left, "{script}");
		assert_ne!(pid, group, "{script}: the leader ended");
		end(shell);
	}
}

#[test]
fn a_shell_started_in_the_shell_has_its_jobs_found_too() {
	if !LISTED {
		return;
	}
	for (script, leads) in [("sleep 5; :", true), ("true | sleep 5; :", false)] {
		let (pair, shell) = interactive(&format!("/bin/sh -i -c '{script}'; :"));
		let (group, stands) = settled(&pair, &shell, "sleep");
		let (pid, name) = stands.expect(script);
		assert_eq!(name, "sleep", "{script}");
		assert_eq!(pid == group, leads, "{script}");
		end(shell);
	}
}

#[test]
fn nobody_stands_for_a_group_that_is_gone() {
	let (pair, mut shell) = interactive("exit 0");
	let pid = shell.id() as i32;
	shell.wait().unwrap();
	drop(pair);
	if LISTED {
		assert_eq!(standing(pid, pid), None);
	}
}

#[test]
fn only_the_shells_own_programs_are_searched_once_the_leader_has_ended() {
	if !cfg!(target_os = "linux") {
		return;
	}
	let (_other_pair, other) = interactive("sleep 5; :");
	for (script, stands_for_all) in [("sleep 5; :", true), ("true | sleep 5; :", false)] {
		let (pair, shell) = interactive(script);
		let (group, stands) = settled(&pair, &shell, "sleep");
		assert!(stands.is_some(), "{script}");
		// A running leader is known by its number alone.
		let asked_of_other = standing(other.id() as i32, group);
		assert_eq!(asked_of_other, stands_for_all.then_some(group), "{script}");
		end(shell);
	}
	end(other);
}

#[test]
fn a_job_three_shells_deep_is_found() {
	if !LISTED {
		return;
	}
	let innermost = "/bin/sh -i -c \"true | sleep 5; :\"; :";
	let (pair, shell) = interactive(&format!("/bin/sh -i -c '{innermost}'; :"));
	let (group, stands) = settled(&pair, &shell, "sleep");
	let (pid, name) = stands.expect("the job of the innermost shell");
	assert_eq!(name, "sleep");
	assert_ne!(pid, group);
	end(shell);
}

#[cfg(target_os = "linux")]
#[test]
fn a_program_that_ended_stands_for_nothing_even_before_it_is_waited_for() {
	use super::group_of;
	// Not /bin/true, which a Nix sandbox does not have.
	let mut child = std::process::Command::new("/bin/sh")
		.args(["-c", ":"])
		.spawn()
		.unwrap();
	let pid = child.id() as i32;
	let start = Instant::now();
	while group_of(pid).is_some() && start.elapsed() < Duration::from_secs(5) {
		std::thread::sleep(Duration::from_millis(5));
	}
	// Its name can still be read, so the name alone would not tell.
	assert!(process::name(pid).is_some(), "not waited for yet");
	assert_eq!(group_of(pid), None);
	child.wait().unwrap();
	assert_eq!(group_of(pid), None);
}

#[cfg(target_os = "linux")]
#[test]
fn programs_started_by_any_thread_are_children() {
	use super::children;
	let ours = std::process::id() as i32;
	let (started, pid) = std::sync::mpsc::channel();
	let (stop, stopped) = std::sync::mpsc::channel::<()>();
	let starter = std::thread::spawn(move || {
		let mut sleep = std::process::Command::new("sleep")
			.arg("30")
			.spawn()
			.unwrap();
		started.send(sleep.id() as i32).unwrap();
		stopped.recv().unwrap();
		sleep.kill().unwrap();
		sleep.wait().unwrap();
	});
	let pid = pid.recv().unwrap();
	assert!(children(ours).any(|child| child == pid));
	assert_eq!(children(pid).next(), None, "sleep starts nothing");
	stop.send(()).unwrap();
	starter.join().unwrap();
	assert!(!children(ours).any(|child| child == pid));
	assert_eq!(children(pid).next(), None, "gone");
}

#[cfg(target_os = "linux")]
#[test]
fn a_stat_line_gives_parent_and_group_whatever_the_program_is_called() {
	use super::{Stat, living};
	let less = Some(Stat {
		parent: 42,
		group: 70,
	});
	for (line, stat) in [
		("77 (less) S 42 70 42 34816 70 4194304", less),
		("77 (a b) S 42 70 42", less),
		("77 (evil) S 1 2) R 42 70 42", less),
		("77 (()) T 42 70 42", less),
		// Ended, and not yet waited for.
		("77 (seq) Z 42 70 42", None),
		("77 (seq) X 42 70 42", None),
		// Cut short, or not a line of the kind.
		("77 (less) S 42", None),
		("77 (less) S 42 group", None),
		("77 (less) S parent 70", None),
		("77 (less", None),
		("", None),
	] {
		assert_eq!(living(line), stat, "{line:?}");
	}
}

#[cfg(target_os = "linux")]
#[test]
fn our_own_stat_agrees_with_the_system() {
	use super::stat;
	let ours = std::process::id() as i32;
	let found = stat(ours).unwrap();
	assert_eq!(found.parent, std::os::unix::process::parent_id() as i32);
	let mut child = std::process::Command::new("sleep")
		.arg("30")
		.spawn()
		.unwrap();
	let started = stat(child.id() as i32).unwrap();
	assert_eq!(started.parent, ours);
	assert_eq!(started.group, found.group, "it was given no other group");
	child.kill().unwrap();
	child.wait().unwrap();
	assert_eq!(stat(child.id() as i32), None);
}
