//! Tests of the Theme page: picking, typing and starting over, what Save
//! writes, and that the page shows it.
use super::{ThemeMaker, compose_theme};
use crate::{
	app::{
		SettingsEditor,
		settings_hit::{SettingsPage, SettingsTarget, settings_target},
		settings_pen_tests::{record_in, texts},
		settings_rows_tests::editor,
	},
	input::keys::Modifiers,
	render::scene::Command,
	theme::{Theme, ThemeKind},
	theme_custom::{Colors, SLOTS},
	ui::theme_page::{Part, places},
};
use winit::keyboard::{Key, NamedKey};

const PAGE: usize = 760;

fn maker() -> ThemeMaker {
	ThemeMaker::load("", &Theme::from_kind(ThemeKind::Nord))
}

/// Presses the middle of `part`'s place.
fn press(maker: &mut ThemeMaker, part: Part) -> bool {
	let at = places(PAGE, 1);
	let (x, y, w, h) = match part {
		Part::Shade => at.shade,
		Part::Hue => at.hue,
		_ => at.hex,
	};
	let point = ((x + w / 2) as f64, (y + h / 2) as f64);
	maker.press(part, point, &at)
}

fn key(editor: &mut SettingsEditor, text: &str) -> bool {
	editor.color_key(&Key::Character(text.into()), Modifiers::default())
}

#[test]
fn the_page_opens_on_the_theme_in_use_and_changes_nothing() {
	let maker = maker();
	let nord = Colors::of(&Theme::from_kind(ThemeKind::Nord));
	assert_eq!((maker.colors, maker.own, maker.slot), (nord, false, 0));
	assert_eq!(maker.base, ThemeKind::Nord);
	assert_eq!(maker.shade.rgb(), nord.0[0]);
}

#[test]
fn it_opens_on_the_users_own_colors_whatever_theme_is_in_use() {
	let text = "theme = \"nord\"\ncustom_background = \"#102030\"\n";
	let maker = ThemeMaker::load(text, &super::chosen(text));
	assert!(maker.own);
	assert_eq!(maker.colors.0[0], 0x102030);
	let custom = ThemeMaker::load("", &Theme::from_kind(ThemeKind::Custom));
	assert_eq!(custom.base, ThemeKind::Arara, "not started from itself");
}

#[test]
fn pressing_the_square_and_the_strip_changes_the_chosen_color_alone() {
	for part in [Part::Shade, Part::Hue] {
		let mut maker = maker();
		maker.select(7);
		let before = maker.colors;
		assert!(press(&mut maker, part), "{part:?}");
		assert!(maker.own);
		for slot in 0..SLOTS.len() {
			let same = maker.colors.0[slot] == before.0[slot];
			assert_eq!(same, slot != 7, "{part:?} slot {slot}");
		}
	}
}

#[test]
fn a_drag_follows_only_what_was_pressed_until_it_is_let_go() {
	let (mut maker, at) = (maker(), places(PAGE, 1));
	assert!(!maker.drag((50.0, 150.0), &at), "nothing is held");
	press(&mut maker, Part::Shade);
	// Down onto the strip: still the square's, now black.
	let strip = (at.hue.0 as f64, at.hue.1 as f64 + 5.0);
	let hue = maker.shade.hue;
	assert!(maker.drag(strip, &at));
	assert_eq!((maker.colors.0[0], maker.shade.hue), (0, hue));
	// And up to the top right: the hue is still there.
	let corner = ((at.shade.0 + at.shade.2) as f64, 0.0);
	assert!(maker.drag(corner, &at));
	assert_eq!((maker.shade.saturation, maker.shade.value), (1.0, 1.0));
	assert_eq!(maker.shade.hue, hue);
	maker.held = None;
	assert!(!maker.drag(strip, &at));
}

#[test]
fn six_hex_digits_make_the_color_and_fewer_wait() {
	let mut editor = editor();
	for digit in ["#", "4", "F", "8", "f", "d"] {
		assert!(key(&mut editor, digit));
	}
	assert!(!editor.maker.own, "not a color yet");
	assert_eq!(editor.maker.typed, "4F8fd");
	assert!(key(&mut editor, "c"));
	assert_eq!(editor.maker.colors.0[0], 0x4f8fdc);
	assert_eq!(editor.theme, ThemeKind::Custom);
	assert!(editor.status.contains("Save"), "{}", editor.status);
	assert!(editor.maker.typed.is_empty(), "ready for the next");
}

#[test]
fn keys_take_back_digits_drop_them_and_move_between_colors() {
	let mut editor = editor();
	let named =
		|editor: &mut SettingsEditor, key| editor.color_key(&Key::Named(key), Modifiers::default());
	key(&mut editor, "1");
	key(&mut editor, "2");
	assert!(named(&mut editor, NamedKey::Backspace));
	assert_eq!(editor.maker.typed, "1");
	assert!(named(&mut editor, NamedKey::Escape));
	assert!(editor.maker.typed.is_empty());
	assert!(!named(&mut editor, NamedKey::Escape), "now it leaves");
	assert!(named(&mut editor, NamedKey::ArrowLeft));
	assert_eq!(editor.maker.slot, SLOTS.len() - 1, "round the end");
	assert!(named(&mut editor, NamedKey::ArrowRight));
	assert_eq!(editor.maker.slot, 0);
	assert_eq!(editor.theme, ThemeKind::MacOsDark, "only looked at");
}

#[test]
fn keys_that_are_no_part_of_a_color_are_left_to_the_window() {
	let mut editor = editor();
	for text in ["s", "g", " ", "é"] {
		assert!(!key(&mut editor, text), "{text}");
	}
	let held = Modifiers {
		super_key: true,
		..Modifiers::default()
	};
	assert!(!editor.color_key(&Key::Character("a".into()), held));
	assert!(!editor.color_key(&Key::Named(NamedKey::Enter), held));
	assert!(editor.maker.typed.is_empty());
}

#[test]
fn a_whole_color_replaces_what_was_typed() {
	let mut maker = maker();
	assert!(!maker.write("12"));
	assert!(maker.write("#abcdef"));
	assert_eq!(maker.colors.0[0], 0xabcdef);
	assert!(!maker.write("123"));
	maker.select(1);
	assert!(maker.typed.is_empty(), "digits stay with their color");
}

#[test]
fn starting_over_steps_through_the_built_in_themes_and_takes_one_when_told() {
	let mut maker = maker();
	let before = maker.colors;
	let mut seen = vec![maker.base];
	loop {
		assert!(!press(&mut maker, Part::Base(1)), "only its name changes");
		assert_ne!(maker.base, ThemeKind::Custom);
		if maker.base == ThemeKind::Nord {
			break;
		}
		seen.push(maker.base);
	}
	assert_eq!(seen.len(), 36, "every theme but Custom");
	press(&mut maker, Part::Base(-1));
	assert_eq!(maker.base, ThemeKind::MacOsLight);
	assert_eq!(maker.colors, before);
	maker.select(3);
	assert!(press(&mut maker, Part::Start));
	let light = Colors::of(&Theme::from_kind(ThemeKind::MacOsLight));
	assert_eq!((maker.colors, maker.slot), (light, 3));
	assert_eq!(maker.shade.rgb(), light.0[3]);
}

#[test]
fn save_writes_the_colors_once_they_are_the_users() {
	let written = |editor: &SettingsEditor| crate::config::updated("", &editor.saved_values());
	let mut editor = editor();
	assert!(!written(&editor).contains("custom_"));
	editor.maker.select(6);
	assert!(editor.maker.write("#a1b2c3"));
	editor.recolored();
	let text = written(&editor);
	assert!(text.contains("theme = \"custom\""), "{text}");
	assert_eq!(super::chosen(&text).palette[1], 0xa1b2c3);
	assert_eq!(
		ThemeMaker::load(&text, &super::chosen(&text)).colors,
		editor.maker.colors
	);
	// Another theme picked after: the colors stay in the file.
	editor.theme = ThemeKind::Nord;
	assert!(written(&editor).contains("custom_color1 = \"#a1b2c3\""));
}

#[test]
fn a_click_on_the_page_reaches_its_parts_and_save() {
	let at = |point| settings_target(point, (PAGE, 640), 1, SettingsPage::Theme);
	let places = places(PAGE, 1);
	let (x, y, ..) = places.slots[4];
	assert_eq!(at((x, y)), Some(SettingsTarget::Color(Part::Slot(4))));
	let (x, y, ..) = places.shade;
	assert_eq!(at((x, y)), Some(SettingsTarget::Color(Part::Shade)));
	assert_eq!(at((PAGE - 100, 600)), Some(SettingsTarget::Save));
	assert_eq!(at((2, 2)), None);
}

/// The page drawn `width` wide at `scale`.
fn drawn(maker: &mut ThemeMaker, width: usize, scale: usize) -> Vec<Command> {
	maker.refresh(&places(width * scale, scale), scale);
	record_in((width, 640), scale, |pen, p, style| {
		compose_theme(maker, style, p, pen, &|_, _, _, _| false)
	})
}

#[test]
fn the_page_names_the_color_and_shows_every_one() {
	for (width, scale) in [(375, 3), (680, 1), (760, 2)] {
		let mut maker = maker();
		maker.select(10);
		let commands = drawn(&mut maker, width, scale);
		let color = maker.colors.0[10];
		let texts = texts(&commands);
		let shows = |wanted: &str| texts.iter().any(|(text, _)| text == wanted);
		assert!(shows("Magenta") && shows("Start from Nord"), "{texts:?}");
		let digits = format!("#{color:06x}");
		let mono = |command: &Command| match command {
			Command::Text { text, .. } => text.contains(&digits),
			_ => false,
		};
		assert!(commands.iter().any(mono), "{digits}");
		let at = places(width * scale, scale);
		for (slot, &rect) in at.slots.iter().enumerate() {
			let filled = commands.iter().any(|command| {
				matches!(command, Command::RoundRect(there, _, fill)
					if *there == rect && *fill == maker.colors.0[slot])
			});
			assert!(filled, "slot {slot} on {width}");
		}
	}
}

#[test]
fn the_pickers_pictures_are_made_again_only_for_another_hue_or_place() {
	let picture = |commands: &[Command]| {
		let mut found = commands.iter().filter_map(|command| match command {
			Command::Image { bitmap, .. } => Some(bitmap.clone()),
			_ => None,
		});
		(found.next().unwrap(), found.next().unwrap())
	};
	let mut maker = maker();
	let first = picture(&drawn(&mut maker, 760, 1));
	let same = picture(&drawn(&mut maker, 760, 1));
	assert!(std::sync::Arc::ptr_eq(&first.0, &same.0));
	press(&mut maker, Part::Hue);
	let other = picture(&drawn(&mut maker, 760, 1));
	assert_ne!(first.0, other.0, "another hue");
	assert_eq!(first.1, other.1, "the strip is the same");
	let (w, h) = (first.0.width, first.0.height);
	assert_eq!((w, h), (places(760, 1).shade.2, places(760, 1).shade.3));
	assert_eq!(first.0.pixels[w - 1 - 12] >> 24, 255);
}
