//! Tests of colors by hue, saturation and value, and of hex digits.
use super::{Hsv, from_hex};

fn hsv(hue: f32, saturation: f32, value: f32) -> Hsv {
	Hsv {
		hue,
		saturation,
		value,
	}
}

#[test]
fn the_six_corners_of_the_wheel_are_where_they_belong() {
	for (sixth, rgb) in [
		(0, 0xff0000),
		(1, 0xffff00),
		(2, 0x00ff00),
		(3, 0x00ffff),
		(4, 0x0000ff),
		(5, 0xff00ff),
	] {
		let color = hsv(sixth as f32 / 6.0, 1.0, 1.0);
		assert_eq!(color.rgb(), rgb, "{sixth}");
		let back = Hsv::of(rgb, Hsv::default());
		assert!((back.hue - color.hue).abs() < 1e-5, "{sixth}: {back:?}");
	}
}

#[test]
fn grays_are_the_value_alone_whatever_the_hue() {
	for hue in [0.0, 0.3, 0.99] {
		assert_eq!(hsv(hue, 0.0, 1.0).rgb(), 0xffffff);
		assert_eq!(hsv(hue, 0.0, 0.0).rgb(), 0);
		assert_eq!(hsv(hue, 1.0, 0.0).rgb(), 0);
		assert_eq!(hsv(hue, 0.0, 128.0 / 255.0).rgb(), 0x808080);
	}
}

/// Every channel level, in steps that share no factor with 256.
#[test]
fn every_color_survives_the_way_there_and_back() {
	for r in (0..256).step_by(15) {
		for g in (0..256).step_by(17) {
			for b in (0..256).step_by(5) {
				let rgb = (r << 16 | g << 8 | b) as u32;
				let there = Hsv::of(rgb, hsv(0.4, 0.5, 0.6));
				assert_eq!(there.rgb(), rgb, "{rgb:06x} by {there:?}");
			}
		}
	}
}

#[test]
fn a_gray_keeps_the_hue_it_came_from_and_black_the_saturation() {
	let before = hsv(0.6, 0.7, 0.8);
	assert_eq!(Hsv::of(0x808080, before).hue, 0.6);
	assert_eq!(Hsv::of(0x808080, before).saturation, 0.0);
	assert_eq!(Hsv::of(0x000000, before), hsv(0.6, 0.7, 0.0));
	assert!(Hsv::of(0xff0000, before).hue < 1e-6, "a color has its own");
}

#[test]
fn hex_is_read_as_people_write_it() {
	for text in ["#4f8fdc", "4f8fdc", "4F8FDC", " #4f8fdc\n"] {
		assert_eq!(from_hex(text), Some(0x4f8fdc), "{text:?}");
	}
	for text in ["", "#", "#fff", "#4f8fdcff", "4f8fdg", "+4f8fd", "#４f8fd"] {
		assert_eq!(from_hex(text), None, "{text:?}");
	}
}
