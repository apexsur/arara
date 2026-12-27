//! Tests of the Fonts page as it is recorded: the families on their card,
//! labels in the middle of their buttons, and a page too narrow for the
//! preview showing the list alone.
use super::compose_fonts;
use crate::{
	app::{
		SettingsEditor,
		settings_font_preview::{FontPreview, inner, render},
		settings_fonts::{FontPicker, feature_rect, weight_rect},
		settings_hit::{SettingsPage, settings_target},
		settings_pen_tests::{inside, record_in, texts},
		settings_rows_tests::editor,
		settings_view::{FONT_LIST_RIGHT, FONT_LIST_TOP},
	},
	fonts::features,
	render::{
		painter::ButtonStyle,
		scene::{Command, Rect},
	},
	theme::{Theme, ThemeKind},
	ui::{bevel::Look, harpia::ink},
};

const FAMILIES: [&str; 5] = ["Cascadia Code", "Fira Code", "Iosevka", "Menlo", "SF Mono"];
const TAGS: [&str; 6] = ["calt", "liga", "zero", "ss01", "ss02", "cv01"];
const WEIGHTS: [u16; 4] = [300, 400, 500, 700];
const LOOKS: [Look; 4] = [Look::Harpia, Look::Flat, Look::Bevel, Look::Minimal];

fn theme() -> Theme {
	Theme::from_kind(ThemeKind::Arara)
}

fn model(families: usize) -> SettingsEditor {
	let mut model = editor();
	let names = (0..families).map(|index| FAMILIES[index % 5].to_owned());
	model.fonts = FontPicker::new(names.collect(), "Iosevka");
	model
}

fn preview(width: usize, scale: usize) -> Option<FontPreview> {
	let (_, _, w, h) = inner(width * scale, scale);
	let px = 16.0 * scale as f32;
	let mut preview = render("", &features::DEFAULT, theme(), px, (w, h))?;
	preview.available = TAGS.map(|tag| tag.as_bytes().try_into().unwrap()).to_vec();
	preview.weights = WEIGHTS.to_vec();
	Some(preview)
}

/// The page `width` wide in `look`, the pointer over what `hovered` says.
fn drawn(
	(look, width, scale): (Look, usize, usize),
	families: usize,
	hovered: &dyn Fn(usize, usize, usize, usize) -> bool,
) -> Vec<Command> {
	let (model, preview, theme) = (model(families), preview(width, scale), theme());
	record_in((width, 640), scale, |pen, p, style| {
		let style = ButtonStyle {
			look,
			background: theme.bg,
			..style
		};
		pen.color = theme.fg;
		compose_fonts((&model, preview.as_ref()), (&theme, style), p, pen, hovered);
	})
}

fn away(_: usize, _: usize, _: usize, _: usize) -> bool {
	false
}

fn color_of(commands: &[Command], label: &str) -> u32 {
	let found = commands.iter().find_map(|command| match command {
		Command::Text { text, color, .. } if text == label => Some(*color),
		_ => None,
	});
	found.unwrap_or_else(|| panic!("{label} is not drawn"))
}

/// Where `label` starts, and how wide it is drawn.
fn place(commands: &[Command], label: &str, scale: usize) -> ((usize, usize), usize) {
	let found = commands.iter().find_map(|command| match command {
		Command::Text { text, at, px, .. } if text == label => Some((*at, *px)),
		_ => None,
	});
	let (at, px) = found.unwrap_or_else(|| panic!("{label} is not drawn"));
	let mut width = 0;
	record_in((900, 640), scale, |pen, _, _| {
		width = label.chars().map(|c| pen.fonts.advance(c, px)).sum();
	});
	(at, width)
}

#[test]
fn features_and_weights_are_named_in_their_own_buttons_in_every_look() {
	for look in LOOKS {
		for scale in [1, 2] {
			let commands = drawn((look, 760, scale), 5, &away);
			let labels = texts(&commands);
			let check = |rect: Rect, name: &str| {
				let at = labels.iter().find(|(text, _)| text == name).unwrap().1;
				assert!(inside(at, rect), "{name} in {look:?} at {scale}x");
			};
			for (index, tag) in TAGS.into_iter().enumerate() {
				let shown = labels.iter().any(|(text, _)| text == tag);
				assert!(shown, "{tag} in {look:?}");
				let anywhere = (0..TAGS.len()).any(|slot| {
					let rect = feature_rect(slot, 760 * scale, scale).unwrap();
					labels
						.iter()
						.any(|(text, at)| text == tag && inside(*at, rect))
				});
				assert!(anywhere, "{index} {tag}");
			}
			for (index, weight) in WEIGHTS.into_iter().enumerate() {
				let rect = weight_rect(index, 760 * scale, scale).unwrap();
				check(rect, &weight.to_string());
			}
		}
	}
}

#[test]
fn harpia_centers_each_weight_in_its_button() {
	for scale in [1, 2, 3] {
		let commands = drawn((Look::Harpia, 760, scale), 5, &away);
		for (index, weight) in WEIGHTS.into_iter().enumerate() {
			let rect = weight_rect(index, 760 * scale, scale).unwrap();
			let ((x, _), width) = place(&commands, &weight.to_string(), scale);
			let (left, right) = (x - rect.0, rect.0 + rect.2 - (x + width));
			assert!(left.abs_diff(right) <= 1, "{weight}: {left} | {right}");
		}
	}
}

#[test]
fn what_is_chosen_is_cut_out_of_lit_steel() {
	let theme = theme();
	let commands = drawn((Look::Harpia, 760, 1), 5, &away);
	let on_page = ink(theme.bg, theme.fg);
	assert_eq!(color_of(&commands, "400"), on_page);
	for weight in ["300", "500", "700"] {
		assert_eq!(color_of(&commands, weight), theme.fg);
	}
	assert_ne!(color_of(&commands, "Iosevka"), theme.fg);
	for family in ["Cascadia Code", "Fira Code", "Menlo", "SF Mono"] {
		assert_eq!(color_of(&commands, family), theme.fg, "{family}");
	}
}

#[test]
fn the_weights_caption_ends_above_its_buttons() {
	for look in LOOKS {
		let commands = drawn((look, 760, 1), 5, &away);
		let caption = texts(&commands)
			.into_iter()
			.find(|(text, _)| text == "Weight");
		let (_, (_, y)) = caption.unwrap();
		let top = weight_rect(0, 760, 1).unwrap().1;
		assert!(y + 14 + 3 <= top, "{look:?}: {y} above {top}");
	}
}

#[test]
fn a_page_too_narrow_for_the_preview_shows_only_the_list() {
	for look in LOOKS {
		for (width, scale) in [(320, 2), (390, 3), (430, 1), (492, 1)] {
			let labels = texts(&drawn((look, width, scale), 5, &away));
			let has = |name: &str| labels.iter().any(|(text, _)| text == name);
			for family in FAMILIES {
				assert!(has(family), "{family} {width} wide");
			}
			for gone in ["Preview", "Features", "Weight", "calt", "400"] {
				assert!(!has(gone), "{gone} {width} wide in {look:?}");
			}
		}
	}
}

#[test]
fn a_narrow_page_answers_no_click_where_the_buttons_would_be() {
	for width in [320, 390, 430, 492] {
		for y in (FONT_LIST_TOP..560).step_by(6) {
			for x in (FONT_LIST_RIGHT + 1..width).step_by(6) {
				let target = settings_target((x, y), (width, 640), 1, SettingsPage::Fonts);
				assert_eq!(target, None, "({x}, {y}) {width} wide");
			}
		}
	}
}

#[test]
fn the_preview_shows_as_soon_as_there_is_room() {
	let has = |width| {
		let labels = texts(&drawn((Look::Harpia, width, 1), 5, &away));
		labels.iter().any(|(text, _)| text == "Preview")
	};
	assert!(!has(523) && has(524) && has(900));
}

/// The card behind the families: the first surface as wide as the list.
fn card(commands: &[Command], scale: usize) -> Option<Rect> {
	commands.iter().find_map(|command| match *command {
		Command::RoundRect(rect, ..) if (rect.0, rect.2) == (12 * scale, FONT_LIST_RIGHT * scale) => {
			Some(rect)
		}
		_ => None,
	})
}

#[test]
fn the_families_lie_on_one_card_that_ends_under_the_last() {
	for scale in [1, 2] {
		for families in [0, 1, 5, 40] {
			let commands = drawn((Look::Harpia, 760, scale), families, &away);
			let (_, top, _, height) = card(&commands, scale).expect("a card");
			let rows: Vec<_> = texts(&commands)
				.into_iter()
				.filter(|&(_, (x, y))| x == 40 * scale && y >= FONT_LIST_TOP * scale)
				.collect();
			assert!(!rows.is_empty() && rows.len() <= families + 1);
			for (text, (_, y)) in rows {
				assert!(y > top && y + 16 * scale < top + height, "{text}");
			}
			assert!(top + height <= (640 - 52) * scale, "{families} families");
		}
	}
}

#[test]
fn the_other_looks_draw_no_card() {
	for look in [Look::Flat, Look::Bevel, Look::Minimal] {
		assert_eq!(card(&drawn((look, 760, 1), 5, &away), 1), None, "{look:?}");
	}
}

#[test]
fn the_pointer_shows_on_a_family_and_on_a_feature() {
	let plain = drawn((Look::Harpia, 760, 1), 5, &away);
	let feature = feature_rect(2, 760, 1).unwrap();
	let row = (24, FONT_LIST_TOP, FONT_LIST_RIGHT - 24, 40);
	for rect in [feature, row] {
		let over = |x: usize, y: usize, w: usize, h: usize| (x, y, w, h) == rect;
		let lit = drawn((Look::Harpia, 760, 1), 5, &over);
		assert_ne!(format!("{plain:?}"), format!("{lit:?}"), "{rect:?}");
	}
}

#[test]
fn a_long_list_says_there_is_more_to_scroll_to() {
	let hint = |families| {
		let labels = texts(&drawn((Look::Harpia, 900, 1), families, &away));
		labels.into_iter().any(|(text, _)| text.contains("Scroll"))
	};
	assert!(!hint(3) && hint(60));
}
