//! Tests of blending a row of pixels against [`blend`], one pixel at a time.
use super::*;
use crate::bench::corpus::Rng;

/// What blending a row must give: [`blend`] per pixel. A pixel in a group of
/// four that is neither all covered nor all bare also loses its top byte,
/// which no pixel on screen uses.
fn expected(pixels: &[u32], coverage: &[u8], fg: u32) -> Vec<u32> {
	let mut row: Vec<u32> = (pixels.iter().zip(coverage))
		.map(|(&bg, &alpha)| blend(bg, fg, u32::from(alpha)))
		.collect();
	let groups = row.as_chunks_mut::<4>().0.iter_mut();
	for (group, alpha) in groups.zip(coverage.as_chunks::<4>().0) {
		if *alpha != [0; 4] && *alpha != [255; 4] {
			*group = group.map(|pixel| pixel & 0xff_ffff);
		}
	}
	row
}

fn blended(pixels: &[u32], coverage: &[u8], fg: u32) -> Vec<u32> {
	let mut row = pixels.to_vec();
	blend_coverage_row(&mut row, coverage, fg);
	row
}

#[test]
fn every_level_of_every_channel_blends_like_one_pixel_at_a_time() {
	// Each channel meets every background level at every coverage, next to
	// neighbors that would show a carry from one channel into another.
	for fg in
		[0, 1, 0x7f, 0x80, 0xfe, 0xff].map(|level: u32| level << 16 | (255 - level) << 8 | level)
	{
		let pixels: Vec<u32> = (0..=255)
			.map(|level| level << 16 | level << 8 | (255 - level))
			.collect();
		for alpha in 0..=255 {
			let coverage = [alpha; 256];
			assert_eq!(
				blended(&pixels, &coverage, fg),
				expected(&pixels, &coverage, fg),
				"{fg:#x} at {alpha}"
			);
		}
	}
}

#[test]
fn random_rows_of_every_length_blend_like_one_pixel_at_a_time() {
	let mut rng = Rng::new(0xb1e4d);
	for round in 0..4000 {
		let len = round % 19;
		let fg = rng.next() as u32;
		let pixels: Vec<u32> = (0..len).map(|_| rng.next() as u32).collect();
		// Bare and full coverage often enough to fill whole groups.
		let coverage: Vec<u8> = (0..len)
			.map(|_| match rng.below(3) {
				0 => 0,
				1 => 255,
				_ => rng.next() as u8,
			})
			.collect();
		assert_eq!(
			blended(&pixels, &coverage, fg),
			expected(&pixels, &coverage, fg),
			"{pixels:x?} under {fg:#x} by {coverage:?}"
		);
	}
}

#[test]
fn bare_pixels_stay_and_covered_ones_take_the_color_whole() {
	// Groups of four, then the pixels left over, top bytes included.
	let pixels = [0x1234_5678; 7];
	assert_eq!(blended(&pixels, &[0; 7], 0xffab_cdef), pixels);
	assert_eq!(blended(&pixels, &[255; 7], 0xffab_cdef), [0xffab_cdef; 7]);
}

#[test]
fn a_row_is_blended_only_as_far_as_its_coverage() {
	let mut row = [0; 11];
	blend_coverage_row(&mut row[..5], &[128; 5], 0xff_ffff);
	assert_eq!(row[..5], [0x80_8080; 5]);
	assert_eq!(row[5..], [0; 6]);
	blend_coverage_row(&mut [], &[], 0xff_ffff);
}
