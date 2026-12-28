#!/bin/sh
# Runs the tests in ways that catch what a passing test can hide:
#
#   scripts/safety.sh miri     undefined behavior in our unsafe code, by interpreting it
#   scripts/safety.sh threads  data races between threads (ThreadSanitizer)
#   scripts/safety.sh address  memory used after it is freed, or past its end (AddressSanitizer)
#   scripts/safety.sh layouts  code that counts on how Rust lays out a type
#
# .github/workflows/safety.yml runs all four every week. Arguments after the
# name go to the tests, such as a filter.
set -eu
cd "$(dirname "$0")/.."
mode=${1:-}
[ $# -eq 0 ] || shift
linux=x86_64-unknown-linux-gnu
# The sanitizers' symbolizer would wait for debug info of system libraries to
# download, with every thread stopped.
export DEBUGINFOD_URLS=
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-target}/safety-$mode"

case $mode in
miri)
	# As Windows: on Linux, softbuffer's tiny-xlib loads libX11 before main,
	# which Miri cannot. Miri needs no C either: the link override makes
	# cargo skip mimalloc's build.
	windows=x86_64-pc-windows-msvc
	[ $# -gt 0 ] || set -- gpu::vk:: cpu::
	# Miri has no driver to load and gives a function several addresses; the
	# random and exhaustive tests take it too long.
	MIRIFLAGS="-Zmiri-disable-isolation ${MIRIFLAGS:-}" exec cargo miri test --locked --lib \
		--target $windows --config "target.$windows.mimalloc.rustc-link-search=[]" -- "$@" \
		--skip gpu_tests:: --skip loader_tests:: --skip round_trip_tests:: --skip texture_set_tests:: \
		--skip descriptors_tests:: --skip vk::pipeline_tests:: \
		--skip looks_up --skip random --skip every_fallback_is_listed
	;;
threads)
	[ $# -gt 0 ] || set -- app:: cgroup clipboard dbus:: inproc:: notifier:: present:: pty:: sys:: term::
	# A real driver's own threads look like races: it is not built for this.
	exec cargo test --locked --lib -Zbuild-std --target $linux \
		--config "target.$linux.rustflags=['-Zsanitizer=thread']" -- "$@" --skip by_a_real_gpu
	;;
address)
	# Leaks are not looked for: what lives as long as the program is never
	# freed. The allocator tests are about mimalloc, which this replaces.
	ASAN_OPTIONS=detect_leaks=0 exec cargo test --locked --lib --target $linux \
		--config "target.$linux.rustflags=['-Zsanitizer=address']" -- "$@" --skip allocator::
	;;
layouts)
	exec cargo test --locked --target $linux \
		--config "target.$linux.rustflags=['-Zrandomize-layout']" -- "$@"
	;;
*)
	echo "usage: scripts/safety.sh miri|threads|address|layouts [test arguments]" >&2
	exit 2
	;;
esac
