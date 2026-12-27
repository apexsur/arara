//! Tests of finding a key by its name or by what it types, on whichever
//! layout the machine has.
use super::{LETTERS, Layout, NAMED, code};

#[test]
fn named_keys_have_their_own_numbers() {
	for (name, number) in NAMED {
		assert_eq!(code(name), Some(number), "{name}");
	}
	assert_eq!(code("space"), Some(49));
}

/// Layouts put letters in different places, but every Latin one has them.
#[test]
fn every_letter_and_digit_has_a_key_that_types_it() {
	for wanted in ('a'..='z').chain('0'..='9') {
		let wanted = wanted.to_string();
		let code = code(&wanted).unwrap_or_else(|| panic!("no key types {wanted}"));
		assert!(code < LETTERS, "{wanted} is {code}");
		let layout = Layout::current().expect("a keyboard layout");
		let types = [false, true].map(|shift| layout.types(code, shift));
		assert!(types.contains(&wanted), "{code} types {types:?}");
	}
}

#[test]
fn letters_have_keys_of_their_own() {
	let mut codes: Vec<_> = ('a'..='z').map(|one| code(&one.to_string())).collect();
	codes.sort_unstable();
	codes.dedup();
	assert_eq!(codes.len(), 26);
}

#[test]
fn plus_is_written_out_and_unknown_names_have_no_key() {
	assert_eq!(code("plus"), code("+"));
	for name in ["", "nokey", "漢", "aa"] {
		assert_eq!(code(name), None, "{name:?}");
	}
}
