//! What the Diagnostics page reads of the programs below a shell.
use super::below;

#[test]
fn a_built_in_shell_has_nothing_below_it() {
	assert_eq!(below(1, None), []);
}

#[test]
fn a_shell_that_is_gone_has_nothing_below_it() {
	assert_eq!(below(1, Some(i32::MAX as u32)), []);
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn programs_come_with_their_names_and_nothing_left_behind() {
	use std::time::Duration;
	// This process stands in for the shell. It shares its cgroup with all
	// that runs beside it, which must not be taken for its own.
	let ours = std::process::id();
	let mut child = std::process::Command::new("sleep")
		.arg("30")
		.spawn()
		.unwrap();
	let pid = child.id() as i32;
	let found = (0..500).find_map(|_| {
		std::thread::sleep(Duration::from_millis(10));
		let mut found = below(u64::MAX, Some(ours)).into_iter();
		// Until it has become `sleep` it is called as we are.
		found.find(|(process, name)| process.pid == pid && name.as_deref() == Some("sleep"))
	});
	let left_behind = below(u64::MAX, Some(ours))
		.into_iter()
		.find(|(process, _)| process.detached);
	child.kill().unwrap();
	child.wait().unwrap();
	let (process, _) = found.expect("sleep, by its name");
	assert_eq!(process.depth, 1);
	assert_eq!(left_behind, None);
}
