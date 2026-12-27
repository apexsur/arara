//! Tests of the phone's key bar as it is recorded: the strip, its keys with
//! their labels in the middle, and Ctrl lit while it holds.
use super::draw_keys;
use crate::{
	fonts::{BUNDLED, Font},
	render::{
		glyphs::FontSet,
		painter::ButtonStyle,
		scene::{Command, Rect, Scene},
	},
	ui::{
		bevel::Look,
		contrast::{TEXT, ratio},
		harpia::{ink, lit},
		key_bar::{BarKey, KEYS, key_rects},
	},
};

const FG: u32 = 0xE4E9EE;
const GROUND: u32 = 0x0A0D11;
const LOOKS: [Look; 4] = [Look::Harpia, Look::Flat, Look::Bevel, Look::Minimal];

fn strip(scale: usize) -> Rect {
	(0, 600 * scale, 390 * scale, 44 * scale)
}

fn drawn(look: Look, scale: usize, held: bool) -> Vec<Command> {
	let mut fonts = FontSet::new(Font::from_bytes(BUNDLED, 0).unwrap(), Vec::new());
	let mut scene = Scene::new(390 * scale, 700 * scale);
	let style = ButtonStyle {
		scale,
		background: GROUND,
		border: 0x2B343D,
		accent: 0x7FB0E0,
		look,
	};
	let label = (14.0 * scale as f32, FG);
	draw_keys(&mut scene, &mut fonts, strip(scale), style, label, held);
	scene.commands
}

/// Each label with the color it is written in.
fn labels(commands: &[Command]) -> Vec<(String, (usize, usize), u32)> {
	let text = |command: &Command| match command {
		Command::Text {
			text, at, color, ..
		} => Some((text.clone(), *at, *color)),
		_ => None,
	};
	commands.iter().filter_map(text).collect()
}

#[test]
fn every_key_is_labeled_inside_its_own_rectangle() {
	for look in LOOKS {
		for scale in [1, 2, 3] {
			let (x, y, w, _) = strip(scale);
			let labels = labels(&drawn(look, scale, false));
			let keys: Vec<_> = key_rects((x, y), w, scale).into_iter().collect();
			assert_eq!(labels.len(), keys.len(), "{look:?} at {scale}x");
			for ((text, at, _), (rect, key)) in labels.iter().zip(keys) {
				let name = KEYS.iter().find(|(k, _)| *k == key).unwrap().1;
				assert_eq!(text, name);
				assert!((rect.0..rect.0 + rect.2).contains(&at.0), "{text}");
				assert!((rect.1..rect.1 + rect.3).contains(&at.1), "{text}");
			}
		}
	}
}

#[test]
fn the_strip_is_filled_before_any_key() {
	for look in LOOKS {
		let commands = drawn(look, 2, false);
		let Command::Rect(rect, color) = commands[0] else {
			panic!("{:?}", commands[0]);
		};
		assert_eq!((rect, color), (strip(2), GROUND), "{look:?}");
	}
}

#[test]
fn only_a_held_ctrl_changes_the_bar() {
	for look in LOOKS {
		let (rest, held) = (drawn(look, 1, false), drawn(look, 1, true));
		assert_ne!(format!("{rest:?}"), format!("{held:?}"), "{look:?}");
		let changed = |commands: &[Command]| -> Vec<_> {
			labels(commands)
				.into_iter()
				.filter(|(_, _, color)| *color != FG)
				.map(|(text, ..)| text)
				.collect()
		};
		assert!(changed(&rest).is_empty(), "{look:?}");
		if look == Look::Harpia {
			let ctrl = KEYS.iter().find(|(k, _)| *k == BarKey::Ctrl).unwrap().1;
			assert_eq!(changed(&held), [ctrl], "cut out of lit steel");
		}
	}
}

#[test]
fn a_held_ctrl_reads_on_its_steel() {
	let steel = lit(GROUND, FG, false);
	for face in [steel.top, steel.bottom] {
		assert!(ratio(ink(GROUND, FG), face) >= TEXT);
	}
}

#[test]
fn harpia_draws_no_buttons_of_the_older_looks() {
	let buttons = |look| {
		let button = |command: &&Command| matches!(command, Command::Button(..));
		drawn(look, 1, true).iter().filter(button).count()
	};
	assert_eq!(buttons(Look::Harpia), 0);
	for look in [Look::Flat, Look::Bevel, Look::Minimal] {
		assert_eq!(buttons(look), KEYS.len(), "{look:?}");
	}
}
