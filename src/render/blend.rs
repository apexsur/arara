//! Color blending, vectorized with portable SIMD.
use std::simd::{ToBytes, u16x8, u32x4};

#[inline(always)]
pub(crate) fn blend(bg: u32, fg: u32, a: u32) -> u32 {
	if a == 0 {
		return bg;
	}
	if a == 255 {
		return fg;
	}
	let inverse = 255 - a;
	let red = (((fg >> 16 & 0xff) * a + (bg >> 16 & 0xff) * inverse) / 255) << 16;
	let green = (((fg >> 8 & 0xff) * a + (bg >> 8 & 0xff) * inverse) / 255) << 8;
	let blue = ((fg & 0xff) * a + (bg & 0xff) * inverse) / 255;
	red | green | blue
}

#[inline(always)]
pub(crate) fn blend_coverage_row(pixels: &mut [u32], coverage: &[u8], fg: u32) {
	let (pixel_chunks, pixel_remainder) = pixels.as_chunks_mut::<4>();
	let (coverage_chunks, coverage_remainder) = coverage.as_chunks::<4>();
	for (background, alpha) in pixel_chunks.iter_mut().zip(coverage_chunks) {
		if alpha.iter().all(|&value| value == 0) {
			continue;
		}
		if alpha.iter().all(|&value| value == u8::MAX) {
			*background = [fg; 4];
		} else {
			let background_vector = u32x4::from_array(*background);
			let alpha = u32x4::from_array(alpha.map(u32::from));
			*background = blend_chunk(background_vector, u32x4::splat(fg), alpha).to_array();
		}
	}
	for (pixel, alpha) in pixel_remainder.iter_mut().zip(coverage_remainder) {
		*pixel = blend(*pixel, fg, *alpha as u32);
	}
}

/// Four pixels, two channels to a multiplication: each channel has 16 bits
/// to itself, which `255 * 255` fits.
#[inline(always)]
fn blend_chunk(bg: u32x4, fg: u32x4, alpha: u32x4) -> u32x4 {
	let red_blue = u32x4::splat(0xff_00ff);
	let green = u32x4::splat(0xff);
	let alpha = alpha | alpha << 16;
	let inverse = red_blue - alpha;
	let mix = |bg, fg| {
		let sum = halves(fg) * halves(alpha) + halves(bg) * halves(inverse);
		// Divided by 255, rounding down: exact for every sum up to 65534.
		let divided = (sum + (sum >> 8) + u16x8::splat(1)) >> 8;
		u32x4::from_ne_bytes(divided.to_ne_bytes())
	};
	let eight = u32x4::splat(8);
	mix(bg & red_blue, fg & red_blue) | mix(bg >> eight & green, fg >> eight & green) << eight
}

/// The two 16-bit halves of each lane.
#[inline(always)]
fn halves(pixels: u32x4) -> u16x8 {
	u16x8::from_ne_bytes(pixels.to_ne_bytes())
}

#[cfg(test)]
#[path = "blend_tests.rs"]
mod tests;
