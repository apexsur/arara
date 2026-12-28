//! Tests of registering the summoning chord: what is asked of the system
//! and what the user is told.
use super::{outlives_its_tabs, registered};
use crate::{input::shortcuts::Shortcut, mac_hotkey::Problem};
use std::time::Duration;

#[test]
fn a_chord_is_registered_without_a_word() {
	let chord = Shortcut::parse("alt+space").unwrap();
	let (key, problem) = registered(&chord, |asked| Ok(asked.binding()));
	assert_eq!((key.as_deref(), problem), (Some("alt+space"), None));
}

#[test]
fn no_chord_asks_nothing_of_the_system() {
	let none = registered(&Shortcut::unbound(), |_| -> Result<(), Problem> {
		panic!("nothing to register")
	});
	assert_eq!(none, (None, None));
}

#[test]
fn a_chord_that_cannot_be_taken_is_named_with_the_reason() {
	let chord = Shortcut::parse("super+shift+k").unwrap();
	for problem in [Problem::Taken, Problem::NoKey, Problem::Refused(-50)] {
		let (key, said) = registered(&chord, |_| Err::<(), _>(problem));
		let said = said.unwrap();
		assert_eq!(key, None);
		assert!(said.starts_with("⇧⌘K cannot summon Arara: "), "{said}");
		assert!(said.contains(&problem.to_string()), "{said}");
	}
}

/// Whether closing the last tab `ago` milliseconds after the tab before it
/// was replaced leaves Arara running.
fn after(ago: u64) -> bool {
	outlives_its_tabs(true, Some(Duration::from_millis(ago)))
}

#[test]
fn closing_the_last_tab_leaves_arara_to_be_summoned() {
	assert!(outlives_its_tabs(true, None), "the first time");
	assert!(after(60_000), "and every time after");
}

#[test]
fn without_a_chord_that_works_closing_the_last_tab_quits() {
	// Nothing could bring the hidden window back but the Dock.
	assert!(!outlives_its_tabs(false, None));
	assert!(!outlives_its_tabs(false, Some(Duration::from_secs(60))));
}

#[test]
fn a_shell_that_ends_at_once_is_not_started_forever() {
	for ago in [0, 1, 500, 1999] {
		assert!(!after(ago), "{ago} ms");
	}
	for ago in [2000, 2001, 10_000] {
		assert!(after(ago), "{ago} ms");
	}
}

#[test]
fn a_run_of_failing_shells_ends_after_one_replacement() {
	// Each shell lives 10 ms: the first is replaced, the second is not.
	let (mut replaced, mut shells) = (None, 1);
	while outlives_its_tabs(true, replaced) {
		replaced = Some(Duration::from_millis(10));
		shells += 1;
		assert!(shells < 10, "started forever");
	}
	assert_eq!(shells, 2);
}
