//! Every page of the Settings window, beside its list and under it as on a
//! phone, drawn as the window composes them.
use super::finish;
use super::*;
use crate::{
	app::{
		settings_diagnostics::{compose_diagnostics, page_colors},
		settings_diagnostics_tests::busy,
		settings_font_preview::{inner, render},
		settings_fonts::FontPicker,
		settings_fonts_page::compose_fonts,
		settings_shape::{Shape, compose_top},
		settings_theme::{ThemeMaker, compose_theme},
		settings_view::{PANE_ROWS, SHORTCUT_ROWS, compose_about, compose_shortcuts},
	},
	fonts::features,
	input::shortcuts::ShortcutAction,
	ui::{
		close_prompt::close_prompt,
		diagnostics::{Drawing, Reason},
		diagnostics_page::Section,
		theme_page::places,
	},
};

const PAGES: [(SettingsPage, Section, &str); 11] = [
	(SettingsPage::Main, Section::Log, "appearance"),
	(SettingsPage::Theme, Section::Log, "theme"),
	(SettingsPage::Layout, Section::Log, "layout"),
	(SettingsPage::Fonts, Section::Log, "fonts"),
	(SettingsPage::Shortcuts, Section::Log, "shortcuts"),
	(SettingsPage::Panes, Section::Log, "panes"),
	(SettingsPage::Diagnostics, Section::Graphics, "graphics"),
	(SettingsPage::Diagnostics, Section::Processes, "processes"),
	(SettingsPage::Diagnostics, Section::Fonts, "loaded-fonts"),
	(SettingsPage::Diagnostics, Section::Log, "log"),
	(SettingsPage::About, Section::Log, "about"),
];

/// The page's own drawing in a scene `size` large at `scale`.
fn page(
	(theme, look, scale): (&Theme, Look, usize),
	(shown, section): (SettingsPage, Section),
	size: (usize, usize),
	fonts: &mut FontSet,
) -> Scene {
	let mut p = Scene::new(size.0, size.1).finished(finish());
	let style = ButtonStyle {
		scale,
		background: theme.bg,
		border: theme.border,
		accent: theme.palette[4],
		look,
	};
	let px = 18.0 * scale as f32;
	let ascent = fonts.primary().horizontal_line_metrics(px).unwrap().ascent as i32;
	let mut pen = Pen {
		fonts,
		px,
		ascent,
		color: theme.fg,
		scale,
	};
	let mut editor = editor();
	editor.theme = theme.kind;
	editor.preferences.chrome_style = look;
	editor.recording_shortcut = Some(ShortcutAction::PANES[1]);
	let families = [
		"Cascadia Code",
		"Fira Code",
		"JetBrains Mono",
		"Menlo",
		"SF Mono",
	];
	editor.fonts = FontPicker::new(families.map(str::to_owned).to_vec(), "JetBrains Mono");
	let away = |_: usize, _: usize, _: usize, _: usize| false;
	match shown {
		SettingsPage::Main => compose_main_settings(&editor, style, &mut p, &mut pen),
		SettingsPage::Theme => {
			editor.maker = ThemeMaker::load("", theme);
			editor.maker.select(9);
			editor.maker.refresh(&places(size.0, scale), scale);
			compose_theme(&editor.maker, style, &mut p, &mut pen, &away);
		}
		SettingsPage::Layout => compose_layout_settings(&editor, style, &mut p, &mut pen),
		SettingsPage::Shortcuts | SettingsPage::Clipboard => {
			let hint = "Click a binding, then press the new key chord. Esc cancels.";
			let page = ("Keyboard shortcuts", hint, &SHORTCUT_ROWS[..]);
			compose_shortcuts(&editor, page, style, &mut p, &mut pen, &away);
		}
		SettingsPage::Panes => {
			let hint = "Split a tab into panes and move between them. Click to change.";
			let page = ("Pane shortcuts", hint, &PANE_ROWS[..]);
			compose_shortcuts(&editor, page, style, &mut p, &mut pen, &away);
		}
		SettingsPage::Fonts => {
			let (_, _, w, h) = inner(size.0, scale);
			let sample = 16.0 * scale as f32;
			let mut preview = render("", &features::DEFAULT, *theme, sample, (w, h)).unwrap();
			preview.available = [*b"liga", *b"calt", *b"zero", *b"ss01", *b"ss02", *b"cv01"].to_vec();
			preview.weights = vec![300, 400, 500, 700];
			let shown = (&editor, Some(&preview));
			compose_fonts(shown, (theme, style), &mut p, &mut pen, &away);
		}
		SettingsPage::Diagnostics => {
			let data = busy(Drawing::Software(Reason::Asked), 4);
			let colors = page_colors(theme, style);
			compose_diagnostics(&data, section, "", &colors, style, &mut p, &mut pen, &away);
			return p;
		}
		SettingsPage::About => {
			let colors = (theme.fg, chrome_colors(theme).muted);
			compose_about(&mut pen, &mut p, colors);
			return p;
		}
	}
	let hint = "Change preferences, then click Save.";
	pen.footer(&mut p, style, ("Save", 120), hint, &away);
	p
}

/// The whole window `size` large in logical pixels, its list where `shape`
/// puts it.
fn window(
	(theme, look, scale): (&Theme, Look, usize),
	(shown, section): (SettingsPage, Section),
	(shape, size): (Shape, (usize, usize)),
) -> Scene {
	let (width, height) = (size.0 * scale, size.1 * scale);
	let mut fonts = fonts();
	let mut p = Scene::new(width, height).finished(finish());
	p.fill(theme.bg);
	let (x, y, w, h) = shape.page((width, height), scale);
	let tall = shape.extent(h, scale);
	let page = page(
		(theme, look, scale),
		(shown, section),
		(w, tall),
		&mut fonts,
	);
	let colors = ChromeColors {
		look,
		..chrome_colors(theme)
	};
	let style = ButtonStyle {
		scale,
		background: theme.bg,
		border: theme.border,
		accent: theme.palette[4],
		look,
	};
	let px = 18.0 * scale as f32;
	let ascent = fonts.primary().horizontal_line_metrics(px).unwrap().ascent as i32;
	let mut pen = Pen {
		fonts: &mut fonts,
		px,
		ascent,
		color: theme.fg,
		scale,
	};
	let at = (shown, (30.0 * scale as f64, 110.0 * scale as f64));
	if shape == Shape::Side {
		compose_nav(&mut pen, &mut p, at, (&colors, theme.fg));
	} else {
		compose_top(&mut pen, &mut p, shape, at, (&colors, theme.fg, style));
	}
	p.commands.extend(page.band(0, h).moved((x, y)).commands);
	p
}

/// A question asked over the terminal before a tab closes.
fn question(theme: &Theme, look: Look) -> Scene {
	let (width, height) = (WINDOW.0 * SCALE, 220 * SCALE);
	let mut p = Scene::new(width, height).finished(finish());
	let fonts = &mut fonts();
	p.fill(theme.bg);
	terminal(&mut p, fonts, theme, (10 * SCALE, 10 * SCALE));
	let place = Place {
		window: (width, height),
		top: 0,
		scale: SCALE,
	};
	let px = look.toolbar_px(SCALE) * 0.86;
	let mut prompt = close_prompt(place, "cargo is still running", px, theme);
	prompt.style.colors.wear(look);
	draw_popover(&mut p, fonts, &prompt);
	p
}

#[test]
#[ignore = "writes screenshots; run by hand with ARARA_MOCKUP_DIR"]
fn chrome_mockup_pages() {
	let dir = std::path::PathBuf::from(std::env::var("ARARA_MOCKUP_DIR").unwrap());
	std::fs::create_dir_all(&dir).unwrap();
	let look =
		std::env::var("ARARA_MOCKUP_LOOK").map_or(Look::Harpia, |name| Look::named(&name).unwrap());
	let phone = Shape::Top {
		inset: (0, 0),
		sides: (0, 0),
	};
	for (name, kind) in [("dark", ThemeKind::Arara), ("light", ThemeKind::AraraLight)] {
		let theme = Theme::from_kind(kind);
		save(
			&question(&theme, look),
			&dir.join(format!("{name}-question.png")),
		);
		for (page, section, label) in PAGES {
			let side = (Shape::Side, (760 + NAV_WIDTH, 640));
			let scene = window((&theme, look, 2), (page, section), side);
			save(&scene, &dir.join(format!("{name}-page-{label}.png")));
			let scene = window((&theme, look, 2), (page, section), (phone, (390, 780)));
			save(&scene, &dir.join(format!("{name}-phone-{label}.png")));
		}
	}
}
