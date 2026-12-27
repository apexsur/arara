//! The Settings window's sidebar: one item per page, and the click
//! mapping that sends everything right of it to the page.
use super::{
	settings_hit::{SettingsPage, SettingsTarget, settings_target},
	settings_pen::Pen,
};
use crate::{
	render::{
		bevel::{glossy, relief},
		blend::blend,
		harpia::{self, Facing},
		header::edge_of,
		scene::{Rect, Scene},
		window_icons::WindowIcon,
	},
	ui::{
		bevel::{Look, dark, gloss_base, ink_on, raised},
		chrome_colors::ChromeColors,
		harpia::{Lift, PLATE, plate},
		metrics::Corner,
	},
};

/// The sidebar's width, in logical pixels.
pub(super) const NAV_WIDTH: usize = 188;
/// The pages in reading order, with their names.
pub(super) const ITEMS: [(SettingsPage, &str); 9] = [
	(SettingsPage::Main, "Appearance"),
	(SettingsPage::Theme, "Theme"),
	(SettingsPage::Layout, "Layout"),
	(SettingsPage::Fonts, "Fonts"),
	(SettingsPage::Shortcuts, "Shortcuts"),
	(SettingsPage::Panes, "Panes"),
	(SettingsPage::Clipboard, "Clipboard"),
	(SettingsPage::Diagnostics, "Diagnostics"),
	(SettingsPage::About, "About"),
];
/// The sign Harpia draws before `page`'s name.
pub(super) const fn sign(page: SettingsPage) -> WindowIcon {
	match page {
		SettingsPage::Main => WindowIcon::Appearance,
		SettingsPage::Theme => WindowIcon::Drop,
		SettingsPage::Layout => WindowIcon::Layout,
		SettingsPage::Fonts => WindowIcon::Fonts,
		SettingsPage::Shortcuts => WindowIcon::Keys,
		SettingsPage::Panes => WindowIcon::Panes,
		SettingsPage::Clipboard => WindowIcon::Clipboard,
		SettingsPage::Diagnostics => WindowIcon::Pulse,
		SettingsPage::About => WindowIcon::About,
	}
}

/// The room above the first item, an item's height and the distance from
/// one item's top to the next's, in logical pixels.
pub(super) const TOP: usize = if TITLE_BAR { 52 } else { 24 };
/// Whether the page and the sidebar reach up under a title bar that shows
/// nothing but the window's buttons, over the sidebar's top.
pub(super) const TITLE_BAR: bool = cfg!(target_os = "macos");

/// Whether a press at physical `y` that hit no control drags the window:
/// one level with the title bar, above the sidebar's first item.
pub(super) fn drags(target: Option<SettingsTarget>, y: usize, scale: usize) -> bool {
	TITLE_BAR && target.is_none() && y < TOP * scale
}
const ITEM_HEIGHT: usize = 32;
const STRIDE: usize = 36;
/// The room between an item and the sidebar's edges.
const SIDE: usize = 8;

/// Item `index`'s rectangle in physical pixels.
pub(super) fn item_rect(index: usize, scale: usize) -> Rect {
	let width = NAV_WIDTH - 2 * SIDE;
	(
		SIDE * scale,
		(TOP + index * STRIDE) * scale,
		width * scale,
		ITEM_HEIGHT * scale,
	)
}

/// The page whose item holds physical `(x, y)`.
pub(super) fn nav_target((x, y): (usize, usize), scale: usize) -> Option<SettingsPage> {
	let held = |index| {
		let (left, top, w, h) = item_rect(index, scale);
		(left..left + w).contains(&x) && (top..top + h).contains(&y)
	};
	let index = (0..ITEMS.len()).find(|&index| held(index))?;
	Some(ITEMS[index].0)
}

/// Maps a click at physical `(x, y)` in a window `(width, height)` large:
/// the sidebar opens pages, and the rest is the page, which sees the click
/// as if it stood alone at the window's left edge.
pub(super) fn window_target(
	(x, y): (usize, usize),
	(width, height): (usize, usize),
	scale: usize,
	page: SettingsPage,
) -> Option<SettingsTarget> {
	let nav = NAV_WIDTH * scale;
	if x < nav {
		return nav_target((x, y), scale).map(SettingsTarget::Open);
	}
	settings_target(
		(x - nav, y),
		(width.saturating_sub(nav), height),
		scale,
		page,
	)
}

/// Draws the sidebar: its panel and edge line, then an item for each page,
/// the open `page` filled, the one under `cursor` lit, and the others quiet.
pub(super) fn compose_nav(
	pen: &mut Pen,
	p: &mut Scene,
	(page, cursor): (SettingsPage, (f64, f64)),
	(colors, fg): (&ChromeColors, u32),
) {
	let (s, height) = (pen.scale, p.height);
	let nav = NAV_WIDTH * s;
	let (quiet, steel) = (colors.look.quiet(), colors.look == Look::Harpia);
	let inset = if quiet { 0 } else { 2 * s };
	let inner = height.saturating_sub(2 * inset);
	if steel {
		harpia::bar(p, (0, 0, nav, height), colors.chrome, s, Facing::Right);
	} else {
		p.rect(inset, inset, nav - inset, inner, colors.chrome);
		p.rect(nav - s, inset, s, inner, colors.hairline);
	}
	let radius = Corner::Control.radius(s);
	for (index, &(item, label)) in ITEMS.iter().enumerate() {
		let (x, y, w, h) = item_rect(index, s);
		let under = cursor.0 >= x as f64
			&& cursor.0 < (x + w) as f64
			&& cursor.1 >= y as f64
			&& cursor.1 < (y + h) as f64;
		p.focusable((x, y, w, h));
		let open = item == page;
		let bevel = colors.look == Look::Bevel;
		let selection = gloss_base(colors.chrome, colors.accent);
		match (open, under, bevel) {
			(true, _, true) => glossy(p, (x, y, w, h), radius, (selection, edge_of(selection)), s),
			(true, _, false) if steel => {
				let face = plate(colors.chrome, Lift::Rest);
				harpia::surface(p, (x, y, w, h), PLATE * s, face, s);
			}
			(true, _, false) if quiet => {
				p.round_rect(x, y, w, h, radius, blend(colors.chrome, colors.accent, 48))
			}
			(true, _, false) => p.round_rect(x, y, w, h, radius, blend(colors.chrome, fg, 36)),
			(false, true, true) => {
				let face = raised(colors.hover, dark(colors.chrome));
				relief(p, (x, y, w, h), radius, face, s);
			}
			(false, true, false) => p.round_rect(x, y, w, h, radius, colors.hover),
			(false, false, _) => {}
		}
		let color = match (open, bevel) {
			(true, true) => ink_on(selection),
			(true, false) => fg,
			(false, _) => colors.muted,
		};
		if quiet {
			let px = pen.px * 0.78;
			let (top, ascent) = crate::render::optical::label_top(pen.fonts, px, (y, h));
			let mut left = x + 12 * s;
			if steel {
				p.icon((left, y + (h - 12 * s) / 2), sign(item), s, color);
				left += 22 * s;
			}
			p.text(pen.fonts, left, top, label, px, ascent, color);
		} else {
			pen.tinted(p, x + 12 * s, y / s + 8, label, 0.82, color);
		}
	}
}
