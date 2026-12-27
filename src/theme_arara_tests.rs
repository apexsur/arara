//! Tests of Arara's own themes: that their colors read, how the config
//! names them, and that the browns stay as they were.
use super::{COCOA, HARPIA, HARPIA_LIGHT, theme};
use crate::{
	theme::{Theme, ThemeKind},
	ui::contrast::{TEXT, UI, luminance, ratio},
};

const STEEL: [Theme; 2] = [HARPIA, HARPIA_LIGHT];

#[test]
fn every_color_a_program_writes_in_reads_on_both_steels() {
	for theme in STEEL {
		let name = theme.kind.name();
		assert!(ratio(theme.fg, theme.bg) >= 12.0, "{name}: the text");
		// Black, 0, is for grounds; on the light theme it is dark enough.
		for (index, color) in theme.palette.into_iter().enumerate().skip(1) {
			let contrast = ratio(color, theme.bg);
			assert!(contrast >= TEXT, "{name} color {index}: {contrast:.2}");
		}
		for (index, color) in theme.bright.unwrap().into_iter().enumerate() {
			let contrast = ratio(color, theme.bg);
			let least = if index == 0 { UI } else { TEXT };
			assert!(contrast >= least, "{name} bright {index}: {contrast:.2}");
		}
	}
}

#[test]
fn selected_text_reads_and_its_ground_stands_out() {
	for theme in STEEL {
		let (fg, bg) = theme.selection.unwrap();
		assert!(ratio(fg, bg) >= TEXT, "{}", theme.kind.name());
		assert!(ratio(bg, theme.bg) >= 1.8, "{}", theme.kind.name());
	}
}

#[test]
fn brights_are_a_step_from_their_colors_and_never_the_same() {
	for theme in STEEL {
		let pairs = theme.palette.into_iter().zip(theme.bright.unwrap());
		for (index, (plain, bright)) in pairs.enumerate() {
			assert_ne!(plain, bright, "{} {index}", theme.kind.name());
		}
	}
	let dark = HARPIA.palette.into_iter().zip(HARPIA.bright.unwrap());
	for (plain, bright) in dark {
		assert!(luminance(bright) > luminance(plain), "{bright:06x}");
	}
}

#[test]
fn default_text_is_told_from_white_and_black_on_both_steels() {
	// Bold brightens the palette's colors but not the default text, so the
	// two may not share one.
	for theme in STEEL {
		assert!(!theme.palette.contains(&theme.fg), "{}", theme.kind.name());
	}
}

#[test]
fn one_steel_is_dark_and_the_other_light() {
	assert!(luminance(HARPIA.bg) < 0.02 && luminance(HARPIA_LIGHT.bg) > 0.85);
	assert!(luminance(HARPIA.fg) > luminance(HARPIA.bg));
	assert!(luminance(HARPIA_LIGHT.fg) < luminance(HARPIA_LIGHT.bg));
}

#[test]
fn the_steels_are_gray_with_a_little_blue() {
	for color in [
		HARPIA.bg,
		HARPIA.border,
		HARPIA_LIGHT.bg,
		HARPIA_LIGHT.border,
	] {
		let [_, r, g, b] = color.to_be_bytes();
		assert!(r <= g && g <= b && b - r <= 0x18, "{color:06x}");
	}
}

#[test]
fn each_kind_finds_its_own_theme() {
	for (kind, bg) in [
		(ThemeKind::Arara, HARPIA.bg),
		(ThemeKind::AraraLight, HARPIA_LIGHT.bg),
		(ThemeKind::Cocoa, COCOA.bg),
	] {
		assert_eq!(theme(kind).kind, kind);
		assert_eq!((theme(kind).bg, Theme::from_kind(kind).bg), (bg, bg));
	}
}

#[test]
fn cocoa_keeps_the_browns_arara_opened_in_before() {
	assert_eq!((COCOA.fg, COCOA.bg), (0xE8D5B0, 0x24170B));
	assert_eq!(COCOA.border, 0x7A4E1F);
	assert_eq!(COCOA.palette[7], COCOA.fg);
	assert_eq!((COCOA.cursor, COCOA.selection), (None, None));
	assert_eq!(COCOA.bright, None, "xterm's, as before");
}

#[test]
fn the_config_names_each_theme() {
	for (name, kind) in [
		("arara", ThemeKind::Arara),
		("harpia", ThemeKind::Arara),
		("arara-light", ThemeKind::AraraLight),
		("harpia-light", ThemeKind::AraraLight),
		("cocoa", ThemeKind::Cocoa),
	] {
		assert_eq!(ThemeKind::parse(name), Some(kind), "{name}");
		let config = Theme::from_config(&format!("theme = \"{name}\""), None, None);
		assert_eq!(config.kind, kind, "{name} in the config");
	}
}

/// The theme was called that before the rename. The name is gone, and steel is what opens without one.
#[test]
fn a_config_with_the_removed_name_opens_in_steel() {
	assert_eq!(ThemeKind::parse("poop"), None);
	let old = Theme::from_config("theme = \"poop\"", None, None);
	assert_eq!((old.kind, old.bg), (ThemeKind::Arara, HARPIA.bg));
}

#[test]
fn a_new_config_opens_in_steel_and_one_with_a_theme_keeps_it() {
	let fresh = Theme::from_config("", None, None);
	assert_eq!((fresh.kind, fresh.bg), (ThemeKind::Arara, HARPIA.bg));
	let nord = Theme::from_config("theme = \"nord\"", None, None);
	assert_eq!(nord.kind, ThemeKind::Nord);
	let tinted = Theme::from_config("background = \"#102030\"", None, None);
	assert_eq!((tinted.kind, tinted.bg), (ThemeKind::Arara, 0x102030));
}

#[test]
fn the_names_saved_read_back_and_the_cycle_visits_each_once() {
	let mut kind = ThemeKind::Arara;
	let mut seen = Vec::new();
	loop {
		assert_eq!(ThemeKind::parse(kind.name()), Some(kind));
		seen.push(kind);
		kind = kind.next();
		if kind == ThemeKind::Arara {
			break;
		}
		assert!(!seen.contains(&kind), "{} comes round twice", kind.name());
	}
	let next = [ThemeKind::Arara, ThemeKind::AraraLight, ThemeKind::Cocoa];
	assert_eq!(seen[..3], next);
}

#[test]
fn araras_themes_are_credited_to_arara() {
	for kind in [ThemeKind::Arara, ThemeKind::AraraLight, ThemeKind::Cocoa] {
		let line = kind.credit().line();
		assert!(line.contains("Arara contributors"), "{line}");
		assert!(line.contains("github.com/apexsur/arara"), "{line}");
	}
}

#[test]
fn harpia_is_made_of_its_four_swatches() {
	let [steel, slate, graphite, night] = [0xBC_D0E4, 0x56_677A, 0x20_262C, 0x0B_0D10];
	assert_eq!((HARPIA.bg, HARPIA.border), (night, graphite));
	assert_eq!((HARPIA.palette[0], HARPIA.palette[4]), (graphite, steel));
	assert_eq!(HARPIA.cursor, Some(steel));
	assert_eq!(HARPIA.selection.map(|(_, ground)| ground), Some(slate));
}

#[test]
fn the_cursor_is_the_themes_own_blue_and_easy_to_find() {
	for theme in STEEL {
		let cursor = theme.cursor.unwrap();
		assert_eq!(cursor, theme.palette[4], "{}", theme.kind.name());
		assert!(ratio(cursor, theme.bg) >= TEXT, "{}", theme.kind.name());
		assert_ne!(cursor, theme.fg, "{}", theme.kind.name());
	}
}

#[test]
fn a_grayed_hue_is_still_the_hue_programs_ask_for() {
	// Red, green and blue channels, by which a color leads.
	let leads = |color: u32| {
		let channels = [color >> 16 & 0xff, color >> 8 & 0xff, color & 0xff];
		let most = channels.into_iter().max().unwrap();
		channels.map(|channel| channel == most)
	};
	for theme in STEEL {
		for palette in [theme.palette, theme.bright.unwrap()] {
			assert_eq!(leads(palette[1]), [true, false, false], "red");
			assert_eq!(leads(palette[2]), [false, true, false], "green");
			assert_eq!(leads(palette[3]), [true, false, false], "yellow");
			assert_eq!(leads(palette[4]), [false, false, true], "blue");
			// Red and yellow part by their green.
			let green = |color: u32| color >> 8 & 0xff;
			assert!(green(palette[3]) > green(palette[1]) + 0x18);
		}
	}
}

#[test]
fn added_and_removed_lines_are_told_apart_at_a_glance() {
	for theme in STEEL {
		let (red, green) = (theme.palette[1], theme.palette[2]);
		let apart = |shift: u32| (red >> shift & 0xff).abs_diff(green >> shift & 0xff);
		let total: u32 = [16, 8, 0].map(apart).into_iter().sum();
		assert!(total >= 0x80, "{}: {total}", theme.kind.name());
	}
}
