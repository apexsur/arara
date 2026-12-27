//! Arara's own themes: Harpia, the dark steel the terminal opens in, its
//! light counterpart, and Cocoa, the browns it opened in before.
use crate::theme::{Theme, ThemeKind};

/// Harpia's own four: what is lit, what is picked, plates and the ground.
const STEEL: u32 = 0xBCD0E4;
const SLATE: u32 = 0x56677A;
const GRAPHITE: u32 = 0x20262C;
const NIGHT: u32 = 0x0B0D10;

/// Pale text on night, with steel where other themes are blue. The other
/// hues are grayed toward it: an error still shows red, but nothing shouts.
pub(crate) const HARPIA: Theme = Theme {
	kind: ThemeKind::Arara,
	fg: 0xEBEFF3,
	bg: NIGHT,
	border: GRAPHITE,
	palette: [
		GRAPHITE, 0xD98A85, 0x9DBFB0, 0xD2B06C, STEEL, 0xB5ABD1, 0x9CC3CE, 0xC3CBD3,
	],
	bright: Some([
		0x8492A0, 0xE9A6A1, 0xBAD5C9, 0xE6CB8E, 0xD6E4F2, 0xCEC6E5, 0xBBDBE3, 0xF8FAFC,
	]),
	cursor: Some(STEEL),
	selection: Some((0xF8FAFC, SLATE)),
};

/// The same steel in daylight.
const HARPIA_LIGHT: Theme = Theme {
	kind: ThemeKind::AraraLight,
	fg: 0x1B2229,
	bg: 0xF3F5F7,
	border: 0xCBD2D9,
	palette: [
		0x232B33, 0xA63D37, 0x34705A, 0x7F5F12, 0x3F5D7C, 0x7A4BA8, 0x0F717C, 0x5C6771,
	],
	bright: Some([
		0x55616C, 0xB6463F, 0x3A7A63, 0x876617, 0x4A6B8E, 0x8756B8, 0x177A86, 0x1B2229,
	]),
	cursor: Some(0x3F5D7C),
	selection: Some((0xFFFFFF, SLATE)),
};

/// Cream on dark chocolate, with a caramel rim.
const COCOA: Theme = Theme {
	kind: ThemeKind::Cocoa,
	fg: 0xE8D5B0,
	bg: 0x24170B,
	border: 0x7A4E1F,
	palette: [
		0x1E1409, 0xD9534F, 0x8BC34A, 0xE0B040, 0x5C9BD6, 0xB06AC8, 0x4FB6B0, 0xE8D5B0,
	],
	bright: None,
	cursor: None,
	selection: None,
};

/// Arara's own theme `kind`; Harpia for any other.
pub(crate) const fn theme(kind: ThemeKind) -> Theme {
	match kind {
		ThemeKind::AraraLight => HARPIA_LIGHT,
		ThemeKind::Cocoa => COCOA,
		_ => HARPIA,
	}
}

#[cfg(test)]
#[path = "theme_arara_tests.rs"]
mod tests;
