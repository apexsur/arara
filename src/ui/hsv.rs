//! Colors by hue, saturation and value, as a color picker shows them.

/// A color's hue in turns (0 to 1), saturation and value (0 to 1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Hsv {
	pub hue: f32,
	pub saturation: f32,
	pub value: f32,
}

impl Hsv {
	/// `rgb` (`0xRRGGBB`) in these terms. A gray has no hue and black no
	/// saturation either: those are taken from `before`, so that a picker
	/// passing through them comes out where it went in.
	pub(crate) fn of(rgb: u32, before: Self) -> Self {
		let [r, g, b] = [16, 8, 0].map(|shift| (rgb >> shift & 0xff) as f32 / 255.0);
		let (most, least) = (r.max(g).max(b), r.min(g).min(b));
		let spread = most - least;
		if most == 0.0 {
			return Self {
				value: 0.0,
				..before
			};
		}
		if spread == 0.0 {
			return Self {
				hue: before.hue,
				saturation: 0.0,
				value: most,
			};
		}
		let sixth = if most == r {
			(g - b) / spread
		} else if most == g {
			(b - r) / spread + 2.0
		} else {
			(r - g) / spread + 4.0
		};
		Self {
			hue: (sixth / 6.0).rem_euclid(1.0),
			saturation: spread / most,
			value: most,
		}
	}

	/// The color as `0xRRGGBB`.
	pub(crate) fn rgb(self) -> u32 {
		let channel = |offset: f32| {
			let at = (offset + self.hue * 6.0).rem_euclid(6.0);
			let away = at.min(4.0 - at).clamp(0.0, 1.0);
			let level = self.value * (1.0 - self.saturation * away);
			(level.clamp(0.0, 1.0) * 255.0).round() as u32
		};
		channel(5.0) << 16 | channel(3.0) << 8 | channel(1.0)
	}
}

/// The color six hex digits name, with or without a `#`, as they are typed
/// or pasted.
pub(crate) fn from_hex(text: &str) -> Option<u32> {
	let digits = text.trim().trim_start_matches('#');
	let hex = digits.len() == 6 && digits.bytes().all(|byte| byte.is_ascii_hexdigit());
	hex.then(|| u32::from_str_radix(digits, 16).ok()).flatten()
}

#[cfg(test)]
#[path = "hsv_tests.rs"]
mod tests;
