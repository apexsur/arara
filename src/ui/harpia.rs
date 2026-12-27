//! Harpia, Arara's own look: steel under one light from above. What can be
//! pressed is a plate standing off the page, what is on or comes first is
//! lit steel, and what holds something is a groove. Pure colors, worked out
//! from the ground and the text so every theme gets its own steel; drawing
//! is `render::harpia`.
use super::{
	bevel::{Relief, dark, ink_on},
	chrome_colors::percent,
	contrast::{TEXT, UI, luminance, ratio, readable},
};
use crate::render::blend::blend;

const WHITE: u32 = 0xffffff;
const BLACK: u32 = 0x000000;

/// Corner radii, before scaling: plates and rows, chips inside them, and
/// panels and cards.
pub(crate) const PLATE: usize = 8;
pub(crate) const CHIP: usize = 6;
pub(crate) const PANEL: usize = 14;

fn toward(from: u32, to: u32, share: u32) -> u32 {
	blend(from, to, percent(share))
}

/// What Harpia's surfaces are finished in, as `finish` in `config.toml` says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Finish {
	/// Lit from above: plates, grooves and lit steel.
	#[default]
	Steel,
	/// Flat, told apart by thin outlines, with tighter corners.
	Line,
	/// Flat and round, with no outlines at all.
	Soft,
	/// Flat, with outlines nobody can miss.
	Contrast,
}

impl Finish {
	pub(crate) const ALL: [Self; 4] = [Self::Steel, Self::Line, Self::Soft, Self::Contrast];

	/// The finish saved as `name`, ignoring case and spaces.
	pub(crate) fn named(name: &str) -> Option<Self> {
		let name = name.trim();
		(Self::ALL.into_iter()).find(|finish| finish.name().eq_ignore_ascii_case(name))
	}

	/// The name it is saved under.
	pub(crate) const fn name(self) -> &'static str {
		match self {
			Self::Steel => "steel",
			Self::Line => "line",
			Self::Soft => "soft",
			Self::Contrast => "contrast",
		}
	}

	/// `relief` in this finish: all but steel are one flat face.
	pub(crate) fn of(self, relief: Relief) -> Relief {
		let face = blend(relief.top, relief.bottom, 127);
		let edge = match self {
			Self::Steel => return relief,
			Self::Line => outline(face, 1.6),
			Self::Soft => face,
			Self::Contrast => outline(face, UI + 1.5),
		};
		Relief {
			edge,
			light: face,
			shade: face,
			top: face,
			bottom: face,
		}
	}

	/// The corner radius a surface `height` tall gets for steel's `radius`.
	pub(crate) fn radius(self, radius: usize, height: usize) -> usize {
		match self {
			Self::Steel | Self::Contrast => radius,
			Self::Line => radius * 5 / 8,
			Self::Soft => (radius * 7 / 4).min(height / 2),
		}
	}

	/// The two lines a bar on `ground` ends in.
	pub(crate) fn rule(self, ground: u32) -> (u32, u32) {
		match self {
			Self::Steel => engraved(ground),
			Self::Line => (outline(ground, 1.35), ground),
			Self::Soft => (ground, ground),
			Self::Contrast => (outline(ground, UI), ground),
		}
	}
}

/// `face` moved toward black or white, whichever is farther, until the two
/// are `contrast` apart.
fn outline(face: u32, contrast: f64) -> u32 {
	readable(face, ink_on(face), &[face], contrast)
}

/// How far a plate stands out of its ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lift {
	/// A card or panel other things lie on.
	Low,
	/// A button or the open tab.
	Rest,
	/// The same under the pointer, or chosen.
	High,
}

/// A plate standing off `ground`.
pub(crate) fn plate(ground: u32, lift: Lift) -> Relief {
	if dark(ground) {
		// A step from a gray shows sooner than one from black, and leaves
		// the text less of its contrast.
		let gray = luminance(ground) > 0.02;
		let share = match lift {
			Lift::Low => 5,
			Lift::Rest if gray => 8,
			Lift::Rest => 11,
			Lift::High if gray => 12,
			Lift::High => 19,
		};
		over(toward(ground, WHITE, share), ground)
	} else {
		let face = match lift {
			Lift::Low => toward(ground, WHITE, 70),
			Lift::Rest => toward(ground, WHITE, 90),
			Lift::High => toward(ground, BLACK, 6),
		};
		over(face, ground)
	}
}

/// A plate whose face is `face`, such as a tab a program has colored,
/// standing off `ground`.
pub(crate) fn over(face: u32, ground: u32) -> Relief {
	if dark(ground) {
		Relief {
			edge: toward(ground, BLACK, 60),
			light: toward(face, WHITE, 13),
			shade: toward(face, BLACK, 22),
			top: toward(face, WHITE, 4),
			bottom: toward(face, BLACK, 12),
		}
	} else {
		// Paper turns white where it is lit; a darker face only lightens, or
		// no one color would read from its top to its bottom.
		let paper = luminance(face) > 0.6;
		let (light, top) = if paper { (100, 40) } else { (30, 6) };
		Relief {
			edge: toward(ground, BLACK, 17),
			light: toward(face, WHITE, light),
			shade: toward(face, BLACK, 7),
			top: toward(face, WHITE, top),
			bottom: toward(face, BLACK, 2),
		}
	}
}

/// A groove cut into `ground`: its near rim shades it and its far rim
/// catches the light.
pub(crate) fn groove(ground: u32) -> Relief {
	if dark(ground) {
		let face = toward(ground, BLACK, 38);
		Relief {
			edge: toward(ground, BLACK, 62),
			light: toward(face, BLACK, 45),
			shade: toward(ground, WHITE, 9),
			top: toward(face, BLACK, 26),
			bottom: face,
		}
	} else {
		let face = toward(ground, BLACK, 8);
		Relief {
			edge: toward(ground, BLACK, 18),
			light: toward(face, BLACK, 9),
			shade: WHITE,
			top: toward(face, BLACK, 4),
			bottom: face,
		}
	}
}

/// Lit steel over `ground`, in the shade of its text `fg`: bright on a dark
/// theme, graphite on a light one, and more so under the pointer.
pub(crate) fn lit(ground: u32, fg: u32, hovered: bool) -> Relief {
	let more = if hovered { 12 } else { 0 };
	if dark(ground) {
		Relief {
			edge: toward(ground, BLACK, 60),
			light: WHITE,
			shade: toward(fg, ground, 38),
			top: toward(fg, WHITE, 55 + more),
			bottom: toward(fg, ground, 22 - more),
		}
	} else {
		Relief {
			edge: toward(fg, BLACK, 45),
			light: toward(fg, WHITE, 40),
			shade: toward(fg, BLACK, 45),
			top: toward(fg, WHITE, 20 - more),
			bottom: fg,
		}
	}
}

/// The color text on [`lit`] steel is written in: the ground itself where
/// that reads, so it looks cut out of the steel.
pub(crate) fn ink(ground: u32, fg: u32) -> u32 {
	let steel = lit(ground, fg, false);
	let faces = [steel.top, steel.bottom];
	if faces.iter().all(|&face| ratio(ground, face) >= TEXT) {
		return ground;
	}
	readable(ground, ink_on(steel.bottom), &faces, TEXT)
}

/// `fg` on `face`, moved toward black or white where a raised face of a
/// gray theme would leave it hard to read.
pub(crate) fn text(face: Relief, fg: u32) -> u32 {
	let faces = [face.top, face.bottom];
	let least = |color| ratio(color, faces[0]).min(ratio(color, faces[1]));
	let end = if least(BLACK) > least(WHITE) {
		BLACK
	} else {
		WHITE
	};
	readable(fg, end, &faces, TEXT)
}

/// `color`, moved toward `fg` until it reads in a groove in `ground`.
pub(crate) fn quiet(ground: u32, color: u32, fg: u32) -> u32 {
	let well = groove(ground);
	readable(color, fg, &[well.top, well.bottom], TEXT)
}

/// A switch on `ground`: its track, lit when `on` and a groove when off,
/// and the knob in it, outlined wherever its face alone would not stand
/// out 3:1.
pub(crate) fn switch(ground: u32, fg: u32, on: bool) -> (Relief, Relief) {
	let track = if on {
		lit(ground, fg, false)
	} else {
		groove(ground)
	};
	let face = match (dark(ground), on) {
		(true, true) => toward(ground, WHITE, 11),
		(true, false) => toward(ground, WHITE, 58),
		(false, _) => WHITE,
	};
	let mut knob = over(face, ground);
	let under = [track.top, track.bottom];
	let seen = |shade: &u32| ratio(knob.top, *shade).min(ratio(knob.bottom, *shade));
	if !under.iter().all(|shade| seen(shade) >= UI) {
		knob.edge = readable(knob.edge, BLACK, &under, UI);
	}
	(track, knob)
}

/// Layer `layer` of the shadow a popover casts on `ground`, from the
/// outermost, 0: soft on a light theme, near black on a dark one.
pub(crate) fn shadow(ground: u32, layer: usize) -> u32 {
	let shares = if dark(ground) {
		[30, 45, 60]
	} else {
		[4, 8, 13]
	};
	toward(ground, BLACK, shares[layer.min(2)])
}

/// The color of the window's top edge, from which the light falls over the
/// header until only `ground` is left: the theme's `steel` on dark ones,
/// white on light ones.
pub(crate) fn sky(ground: u32, steel: u32) -> u32 {
	if dark(ground) {
		toward(ground, steel, 8)
	} else {
		toward(ground, WHITE, 60)
	}
}

/// The two lines of an engraved rule across `ground`: the cut, then the
/// light on its far rim.
pub(crate) fn engraved(ground: u32) -> (u32, u32) {
	if dark(ground) {
		(toward(ground, BLACK, 55), toward(ground, WHITE, 8))
	} else {
		(toward(ground, BLACK, 13), WHITE)
	}
}

#[cfg(test)]
#[path = "harpia_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "harpia_recipe_tests.rs"]
mod recipe_tests;
