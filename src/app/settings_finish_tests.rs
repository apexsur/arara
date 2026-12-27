//! Tests of the Settings pages in each of Harpia's finishes: the same
//! controls in the same places, and everything on them readable.
use super::{
	settings_hit::{SettingsPage, SettingsTarget, settings_target},
	settings_pen_tests::{STYLE, record_in},
	settings_rows_tests::editor,
	settings_view::{
		SHORTCUT_ROWS, compose_layout_settings, compose_main_settings, compose_shortcuts,
	},
};
use crate::{
	gpu::quads_chrome_tests::assert_draws_like_software,
	render::{
		chrome_scene_tests::{fonts, themes},
		painter::{ButtonStyle, Painter},
		scene::{Command, Scene},
	},
	theme::{Theme, ThemeKind},
	ui::{
		bevel::Look,
		contrast::{UI, ratio},
		harpia::Finish,
	},
};

const PAGES: [SettingsPage; 3] = [
	SettingsPage::Main,
	SettingsPage::Layout,
	SettingsPage::Shortcuts,
];
const SIZE: (usize, usize) = (760, 640);

/// `page` in `finish` on `theme`, the finish picked in its own row too.
fn page(page: SettingsPage, finish: Finish, theme: &Theme, width: usize) -> Scene {
	let mut model = editor();
	model.preferences.finish = finish;
	model.preferences.blocks = true;
	let commands = record_in((width, SIZE.1), 1, |pen, p, _| {
		p.finish = finish;
		pen.color = theme.fg;
		let style = ButtonStyle {
			background: theme.bg,
			border: theme.border,
			accent: theme.palette[4],
			look: Look::Harpia,
			..STYLE
		};
		let away = |_: usize, _: usize, _: usize, _: usize| false;
		match page {
			SettingsPage::Main => compose_main_settings(&model, style, p, pen),
			SettingsPage::Layout => compose_layout_settings(&model, style, p, pen),
			_ => {
				let rows = ("Keyboard shortcuts", "Click one.", &SHORTCUT_ROWS[..]);
				compose_shortcuts(&model, rows, style, p, pen, &away);
			}
		}
	});
	let mut scene = Scene::new(width, SIZE.1).finished(finish);
	scene.commands = commands;
	scene
}

/// What `scene` paints over the page's ground, without its text.
fn ground(scene: &Scene, theme: &Theme) -> Vec<u32> {
	let mut bare = Scene::new(scene.width, scene.height);
	let text = |command: &&Command| !matches!(command, Command::Text { .. });
	bare.commands = scene.commands.iter().filter(text).cloned().collect();
	let mut pixels = vec![theme.bg; scene.width * scene.height];
	let mut painter = Painter::new(&mut pixels, scene.width, scene.height);
	bare.replay(&mut painter, &mut fonts());
	pixels.into_iter().map(|pixel| pixel & 0xff_ffff).collect()
}

#[test]
fn everything_written_on_a_page_reads_in_every_finish_and_theme() {
	for theme in themes() {
		let floor = UI.min(ratio(theme.fg, theme.bg) * 0.6);
		for finish in Finish::ALL {
			for which in PAGES {
				let scene = page(which, finish, &theme, SIZE.0);
				let under = ground(&scene, &theme);
				for command in &scene.commands {
					let Command::Text {
						at, text, color, ..
					} = command
					else {
						continue;
					};
					let index = (at.1 + 7) * scene.width + at.0 + 1;
					let contrast = ratio(*color, under[index]);
					let place = format!("{} {finish:?} {which:?}: {text}", theme.kind.name());
					assert!(contrast >= floor, "{place} {contrast:.2}");
				}
			}
		}
	}
}

#[test]
fn a_finish_moves_no_control_and_no_word() {
	let theme = Theme::from_kind(ThemeKind::Arara);
	let words = |scene: &Scene| {
		let word = |command: &Command| match command {
			Command::Text { at, text, .. } => Some((*at, text.clone())),
			_ => None,
		};
		scene.commands.iter().filter_map(word).collect::<Vec<_>>()
	};
	for width in [360, 390, 760] {
		for which in PAGES {
			let steel = page(which, Finish::Steel, &theme, width);
			for finish in Finish::ALL {
				let other = page(which, finish, &theme, width);
				let place = format!("{which:?} {finish:?} {width} wide");
				assert_eq!(other.focus_rects(), steel.focus_rects(), "{place}");
				assert_eq!(words(&other), words(&steel), "{place}");
			}
		}
	}
}

#[test]
fn every_finish_and_the_blocks_switch_can_be_reached_from_the_keyboard() {
	let theme = Theme::from_kind(ThemeKind::Arara);
	for width in [360, 390, 760] {
		let size = (width, SIZE.1);
		let scene = page(SettingsPage::Layout, Finish::Soft, &theme, width);
		let centers = scene.focus_rects().into_iter().map(|(x, y, w, h)| {
			let at = (x + w / 2, y + h / 2);
			settings_target(at, size, 1, SettingsPage::Layout)
		});
		let reached: Vec<_> = centers.flatten().collect();
		assert!(reached.contains(&SettingsTarget::ToggleBlocks), "{width}");
		for finish in Finish::ALL {
			let target = SettingsTarget::SetFinish(finish);
			assert!(reached.contains(&target), "{finish:?} at {width}");
		}
	}
}

#[test]
fn the_finish_can_be_told_by_looking_at_the_page() {
	for kind in [ThemeKind::Arara, ThemeKind::AraraLight] {
		let theme = Theme::from_kind(kind);
		for which in PAGES {
			let drawn = Finish::ALL.map(|finish| ground(&page(which, finish, &theme, 760), &theme));
			for (index, one) in drawn.iter().enumerate() {
				for other in &drawn[index + 1..] {
					assert!(one != other, "{} {which:?}", kind.name());
				}
			}
		}
	}
}

#[test]
fn every_finish_draws_on_the_gpu_as_software_paints_it() {
	for kind in [ThemeKind::Arara, ThemeKind::AraraLight] {
		for finish in Finish::ALL {
			for which in PAGES {
				let scene = page(which, finish, &Theme::from_kind(kind), SIZE.0);
				let place = format!("{} {which:?} {finish:?}", kind.name());
				assert_draws_like_software(&scene, &place);
			}
		}
	}
}
