//! Tests of registering the summoning chord: what is asked of the system
//! and what the user is told.
use super::registered;
use crate::{input::shortcuts::Shortcut, mac_hotkey::Problem};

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
