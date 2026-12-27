//! Our inflate against `miniz_oxide`: identical output for every zlib stream
//! both accept, and no panic on any input.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
	arara::fuzzing::inflate_matches(data);
});
