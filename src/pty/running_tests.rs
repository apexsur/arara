//! Telling a running program from the shell at its prompt: the decision
//! on plain values, and the foreground group and names read from real
//! terminals and processes.
use super::{
	device::{self, WindowSize},
	running::{Job, UNNAMED, job},
	spawn::{self, Command},
};
use crate::sys::{job::standing, process};
use std::{
	fs::File,
	time::{Duration, Instant},
};

/// The job of group `group` in shell 42, whose leader runs as `name`.
fn led(group: i32, name: Option<&str>) -> Option<Job> {
	let name = name.map(str::to_owned);
	job(Some(42), Some(group), |_, group| Some(group), |_| name)
}

fn called(name: &str, pid: i32) -> Option<Job> {
	let name = name.to_owned();
	Some(Job { name, pid })
}

#[test]
fn the_shell_at_its_prompt_is_not_a_job() {
	assert_eq!(led(42, Some("zsh")), None);
}

#[test]
fn another_group_in_the_foreground_is_a_job_with_its_leaders_name() {
	assert_eq!(led(77, Some("vim")), called("vim", 77));
}

#[test]
fn a_program_without_a_name_is_still_running() {
	assert_eq!(led(77, None), called(UNNAMED, 77));
}

#[test]
fn whoever_stands_for_the_group_gives_the_name_and_the_pid() {
	// `dmesg | less` once dmesg, 77, has ended: less is 78.
	let mut asked = None;
	let standing = |shell, group| {
		asked = Some((shell, group));
		Some(78)
	};
	let name = |pid| (pid == 78).then(|| "less".to_owned());
	assert_eq!(job(Some(42), Some(77), standing, name), called("less", 78));
	assert_eq!(asked, Some((42, 77)));
}

#[test]
fn a_group_nobody_stands_for_is_asked_by_its_own_number() {
	let name = |pid| (pid == 77).then(|| "vim".to_owned());
	let job = job(Some(42), Some(77), |_, _| None, name);
	assert_eq!(job, called("vim", 77));
}

#[test]
fn unknown_shells_or_groups_close_without_asking() {
	let ask = |shell, group| {
		let standing = |_, _| panic!("nothing to look up");
		job(shell, group, standing, |_| Some("vim".to_owned()))
	};
	assert_eq!(ask(None, Some(77)), None, "shell gone");
	assert_eq!(ask(Some(42), None), None, "no foreground group");
	// A pid that no group can match is refused rather than wrapped.
	assert_eq!(ask(Some(u32::MAX), Some(-1)), None);
}

#[test]
fn a_terminal_without_a_session_has_no_foreground_group() {
	let pair = device::open(WindowSize::default()).unwrap();
	assert!(device::foreground(&pair.master).is_err());
	let not_a_terminal = File::open("/dev/null").unwrap();
	assert!(device::foreground(&not_a_terminal).is_err());
}

/// Waits up to two seconds for `master`'s foreground group to be other
/// than `shell`.
fn foreground_other_than(master: &impl std::os::fd::AsFd, shell: i32) -> Option<i32> {
	let start = Instant::now();
	while start.elapsed() < Duration::from_secs(2) {
		match device::foreground(master) {
			Ok(group) if group != shell => return Some(group),
			_ => std::thread::sleep(Duration::from_millis(10)),
		}
	}
	None
}

/// An interactive shell (-i), which has job control as at a prompt:
/// each job runs in a group of its own that the shell gives the terminal.
/// `ENV` names the startup file it would read. What it prints is read, as
/// a window does.
fn interactive(pair: &device::Pair, script: &str) -> spawn::Child {
	let shell = Command::new("/bin/sh")
		.env("ENV", "/dev/null")
		.arg("-i")
		.arg("-c")
		.arg(script);
	crate::busy_tests::read_all(&pair.master);
	crate::busy_tests::retry_busy(|| spawn::spawn(&shell, &pair.slave)).unwrap()
}

/// Waits up to five seconds for `master`'s foreground group to be `group`.
fn foreground_becomes(master: &impl std::os::fd::AsFd, group: i32) -> bool {
	let start = Instant::now();
	while start.elapsed() < Duration::from_secs(5) {
		if device::foreground(master).ok() == Some(group) {
			return true;
		}
		std::thread::sleep(Duration::from_millis(10));
	}
	false
}

/// The name of `shell`'s job on `pair` now.
fn running(pair: &device::Pair, shell: &spawn::Child) -> Option<String> {
	let foreground = device::foreground(&pair.master).ok();
	job(Some(shell.id()), foreground, standing, process::name).map(|job| job.name)
}

/// What `running` says once the job has `exec`ed `name`: its group takes
/// the terminal as soon as it forks, still named as the shell, so this
/// waits up to five seconds for the name to change.
fn running_named(pair: &device::Pair, shell: &spawn::Child, name: &str) -> Option<String> {
	let start = Instant::now();
	loop {
		let found = running(pair, shell);
		if found.as_deref() == Some(name) || start.elapsed() > Duration::from_secs(5) {
			return found;
		}
		std::thread::sleep(Duration::from_millis(10));
	}
}

fn end(mut shell: spawn::Child) {
	shell.hang_up().unwrap();
	shell.wait().unwrap();
}

const NAMES: bool = cfg!(any(target_os = "linux", target_os = "macos"));
/// What `sleep` is called where the system names programs, and otherwise.
const SLEEP: &str = if NAMES { "sleep" } else { UNNAMED };

#[test]
fn a_job_the_shell_starts_takes_the_foreground_from_it() {
	let pair = device::open(WindowSize::default()).unwrap();
	let shell = interactive(&pair, "sleep 5; :");
	let pid = shell.id() as i32;
	let group = foreground_other_than(&pair.master, pid).expect("sleep took the terminal");
	assert_ne!(group, pid);
	let name = running_named(&pair, &shell, SLEEP);
	if NAMES {
		assert_eq!(name.as_deref(), Some("sleep"));
	} else {
		assert!(name.is_some());
	}
	end(shell);
}

#[test]
fn a_finished_job_gives_the_terminal_back_to_the_shell() {
	let pair = device::open(WindowSize::default()).unwrap();
	// `read` is built in, so the shell itself waits for input after it.
	let shell = interactive(&pair, "sleep 0.3; read line");
	let pid = shell.id() as i32;
	assert!(
		foreground_other_than(&pair.master, pid).is_some(),
		"sleep ran first"
	);
	assert!(
		foreground_becomes(&pair.master, pid),
		"the shell has it again"
	);
	assert_eq!(running(&pair, &shell), None, "nothing to ask about");
	end(shell);
}

/// Types `keys` into the terminal of `pair`.
fn type_in(pair: &device::Pair, keys: &[u8]) {
	use std::io::Write;
	let master = pair.master.try_clone().unwrap();
	File::from(master).write_all(keys).unwrap();
}

#[test]
fn a_stopped_job_is_not_running_until_it_is_brought_back() {
	let pair = device::open(WindowSize::default()).unwrap();
	// `read` waits in the shell once Ctrl+Z has stopped `sleep`.
	let shell = interactive(&pair, "sleep 5; read line; fg; :");
	let pid = shell.id() as i32;
	let named = running_named(&pair, &shell, SLEEP);
	assert_eq!(named.as_deref(), Some(SLEEP));
	type_in(&pair, b"\x1a");
	assert!(foreground_becomes(&pair.master, pid), "stopped");
	assert_eq!(running(&pair, &shell), None, "the shell waits for input");
	type_in(&pair, b"\n");
	let named = running_named(&pair, &shell, SLEEP);
	assert_eq!(named.as_deref(), Some(SLEEP), "brought back");
	end(shell);
}

#[test]
fn a_background_job_does_not_run_in_the_shells_place() {
	let pair = device::open(WindowSize::default()).unwrap();
	let shell = interactive(&pair, "true | sleep 5 & sleep 0.3; read line");
	let pid = shell.id() as i32;
	assert!(
		foreground_other_than(&pair.master, pid).is_some(),
		"the second sleep ran in front"
	);
	assert!(foreground_becomes(&pair.master, pid));
	assert_eq!(running(&pair, &shell), None);
	end(shell);
}

#[test]
fn a_pipeline_is_named_after_its_first_program() {
	let pair = device::open(WindowSize::default()).unwrap();
	let shell = interactive(&pair, "sleep 5 | cat; :");
	let pid = shell.id() as i32;
	foreground_other_than(&pair.master, pid).expect("the pipeline took the terminal");
	if NAMES {
		assert_eq!(
			running_named(&pair, &shell, SLEEP).as_deref(),
			Some("sleep")
		);
	}
	end(shell);
}

#[test]
fn a_pipeline_whose_first_program_has_ended_is_named_after_the_next() {
	let pair = device::open(WindowSize::default()).unwrap();
	let shell = interactive(&pair, "true | sleep 5; :");
	let pid = shell.id() as i32;
	foreground_other_than(&pair.master, pid).expect("the pipeline took the terminal");
	let name = running_named(&pair, &shell, SLEEP);
	assert_eq!(name.as_deref(), Some(SLEEP));
	end(shell);
}

#[test]
fn our_own_process_has_a_name_and_group_ids_do_not() {
	let ours = process::name(std::process::id() as i32);
	if cfg!(any(target_os = "linux", target_os = "macos")) {
		let ours = ours.expect("our own name");
		assert!(ours.starts_with("arara"), "{ours}");
		assert!(!ours.contains('/') && !ours.ends_with('\n'), "{ours:?}");
	}
	assert_eq!(process::name(0), None);
	assert_eq!(process::name(-1), None);
}

#[test]
fn a_reaped_process_has_no_name() {
	let pair = device::open(WindowSize::default()).unwrap();
	let command = Command::new("/bin/sh").arg("-c").arg("exit 0");
	let mut child = crate::busy_tests::retry_busy(|| spawn::spawn(&command, &pair.slave)).unwrap();
	let pid = child.id() as i32;
	child.wait().unwrap();
	assert_eq!(process::name(pid), None);
}

#[test]
fn names_lose_their_directory_and_the_newline_proc_ends_them_with() {
	for (raw, name) in [
		("vim\n", Some("vim")),
		("/usr/bin/vim", Some("vim")),
		("  htop \n", Some("htop")),
		("python3.12", Some("python3.12")),
		("", None),
		("\n", None),
		("/usr/bin/", None),
	] {
		assert_eq!(process::short_name(raw).as_deref(), name, "{raw:?}");
	}
}

#[test]
fn a_shell_without_job_control_runs_everything_in_its_own_group() {
	// `sh -c` runs `sleep` in its own group, the one the terminal follows;
	// so does `exec`, which makes the shell the program. Neither asks, as a
	// shell would not know to stop it either.
	for script in ["sleep 5; :", "exec sleep 5"] {
		let pair = device::open(WindowSize::default()).unwrap();
		let command = Command::new("/bin/sh").arg("-c").arg(script);
		let mut shell = crate::busy_tests::retry_busy(|| spawn::spawn(&command, &pair.slave)).unwrap();
		std::thread::sleep(std::time::Duration::from_millis(100));
		let foreground = device::foreground(&pair.master).ok();
		assert_eq!(foreground, Some(shell.id() as i32), "{script}");
		assert_eq!(running(&pair, &shell), None, "{script}");
		shell.hang_up().unwrap();
		shell.wait().unwrap();
	}
}
