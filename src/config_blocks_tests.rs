//! Tests of the settings for command blocks and Harpia's finish.
use super::*;
use crate::ui::harpia::Finish;

#[test]
fn blocks_are_off_until_asked_for() {
	assert!(!Preferences::default().blocks);
	for (text, on) in [
		("", false),
		("blocks = true", true),
		("blocks = false", false),
		("blocks = \"yes\"", false),
		("blocks = true\npadding = 4", true),
	] {
		assert_eq!(Preferences::parse(text).blocks, on, "{text}");
	}
}

#[test]
fn the_finish_is_steel_unless_a_known_one_is_named() {
	for finish in Finish::ALL {
		let text = format!("finish = \"{}\"", finish.name());
		assert_eq!(Preferences::parse(&text).finish, finish);
	}
	for text in ["", "finish = \"chrome\"", "finish = 3"] {
		assert_eq!(Preferences::parse(text).finish, Finish::Steel, "{text}");
	}
}
