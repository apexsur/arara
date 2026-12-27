//! Our Sixel decoder on arbitrary bytes: no panic, bounded output.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
	arara::fuzzing::sixel_stream(data);
});
