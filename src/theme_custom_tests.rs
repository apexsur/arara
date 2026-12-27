//! Tests of the user's own theme: taking a theme's colors, keeping them in
//! the config beside everything else, and drawing in them.
use super::{Colors, NAMED, SLOTS};
use crate::{
	config,
	theme::{Theme, ThemeKind},
	ui::contrast::ratio,
};

fn colors(kind: ThemeKind) -> Colors {
	Colors::of(&Theme::from_kind(kind))
}

/// Config `text` after `colors` are saved over it.
fn saved(text: &str, colors: &Colors) -> String {
	config::updated(text, &colors.values().collect::<Vec<_>>())
}

fn read(text: &str) -> Theme {
	Theme::from_config(text, None, None)
}

#[test]
fn every_color_has_a_key_and_a_name_of_its_own() {
	for (index, (key, name)) in SLOTS.iter().enumerate() {
		assert!(key.starts_with("custom_"), "{key}");
		for (other, called) in &SLOTS[index + 1..] {
			assert!(key != other && name != called, "{key} {other}");
		}
	}
	for index in 0..16 {
		assert_eq!(SLOTS[NAMED + index].0, format!("custom_color{index}"));
	}
}

#[test]
fn a_themes_colors_are_taken_in_the_order_of_the_slots() {
	let mut kind = ThemeKind::MacOsDark;
	loop {
		let (theme, own) = (Theme::from_kind(kind), colors(kind));
		assert_eq!(own.0[..2], [theme.bg, theme.fg], "{kind:?}");
		assert_eq!(own.0[2], theme.cursor.unwrap_or(theme.fg));
		assert_eq!(own.0[4], theme.border);
		assert_eq!(own.0[NAMED..NAMED + 8], theme.palette);
		assert_eq!(own.0[NAMED + 8..], theme.bright_colors());
		kind = kind.next();
		if kind == ThemeKind::MacOsDark {
			break;
		}
	}
}

#[test]
fn saved_colors_are_the_custom_themes_and_no_others() {
	let own = colors(ThemeKind::GruvboxDark);
	let text = saved("theme = \"custom\"\n", &own);
	let theme = read(&text);
	assert_eq!(theme.kind, ThemeKind::Custom);
	assert_eq!(Colors::of(&theme), own);
	let nord = config::updated(&text, &[("theme", "\"nord\"".into())]);
	assert_eq!(Colors::of(&read(&nord)), colors(ThemeKind::Nord));
	let again = config::updated(&nord, &[("theme", "\"custom\"".into())]);
	assert_eq!(Colors::of(&read(&again)), own, "kept meanwhile");
}

#[test]
fn a_color_missing_or_mistyped_is_the_custom_themes_own() {
	let text = "theme = \"custom\"\ncustom_color1 = \"#010203\"\ncustom_color2 = \"green\"\n";
	let (theme, plain) = (read(text), read("theme = \"custom\"\n"));
	assert_eq!(theme.palette[1], 0x010203);
	assert_eq!(theme.palette[2], plain.palette[2]);
	assert_eq!((theme.bg, theme.fg), (plain.bg, plain.fg));
}

/// The keys from before the Theme page change any theme, this one too, but
/// a color picked on the page is later and wins.
#[test]
fn colors_picked_go_over_the_general_overrides() {
	let text =
		"theme = \"custom\"\ncolor1 = \"#111111\"\ncolor2 = \"#222222\"\ncustom_color1 = \"#010203\"\n";
	let theme = read(text);
	assert_eq!(theme.palette[1..3], [0x010203, 0x222222]);
}

#[test]
fn a_config_without_any_has_none_saved() {
	let theme = Theme::from_kind(ThemeKind::Arara);
	for text in [
		"",
		"theme = \"custom\"\n",
		"color1 = \"#111111\"\n",
		"custom_color1 = \"red\"\n",
	] {
		assert_eq!(Colors::saved(text, &theme), None, "{text}");
	}
}

/// A bright yellow on white is hard to read, but it is what was picked.
#[test]
fn bright_colors_are_used_as_picked_on_a_light_background() {
	let mut own = colors(ThemeKind::MacOsLight);
	own.0[NAMED + 11] = 0xffff00;
	assert_eq!(own.theme().bright_colors()[3], 0xffff00);
	assert_eq!(Colors::of(&own.theme()), own);
}

#[test]
fn selected_text_takes_the_color_that_reads_better() {
	for (bg, fg, selection, ink) in [
		(0x000000, 0xffffff, 0x101010, 0xffffff),
		(0x000000, 0xffffff, 0xf0f0f0, 0x000000),
		(0xffffff, 0x000000, 0x2060d0, 0xffffff),
	] {
		let mut own = colors(ThemeKind::Arara);
		(own.0[0], own.0[1], own.0[3]) = (bg, fg, selection);
		assert_eq!(own.theme().selection, Some((ink, selection)));
		assert!(ratio(ink, selection) >= 4.5);
	}
}
