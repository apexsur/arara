//! When the tabs are asked what runs in them: soon after a sign, not in a
//! rush, and not at all once nothing can have changed.
use super::{EVERY, JobPoll, watched};
use crate::{app::settings_hit::SettingsPage, ui::diagnostics_page::Section};
use std::time::{Duration, Instant};

const MS: Duration = Duration::from_millis(1);

/// Wakes at every deadline from `now` until there is none, at most `most`
/// times; returns when it asked, in milliseconds since `start`.
fn asked(poll: &mut JobPoll, start: Instant, most: usize) -> Vec<u128> {
	let mut times = Vec::new();
	while let Some(wake) = poll.deadline(false) {
		assert!(poll.due(wake), "woken for nothing");
		times.push((wake - start).as_millis());
		if times.len() == most {
			break;
		}
	}
	times
}

/// A poll that has gone quiet, at the time returned.
fn quiet() -> (JobPoll, Instant) {
	let start = Instant::now();
	let mut poll = JobPoll::new(start);
	asked(&mut poll, start, 9);
	let now = start + 10 * EVERY;
	assert!(poll.due(now));
	assert_eq!(poll.deadline(false), None, "an idle window sleeps");
	(poll, now)
}

#[test]
fn a_new_window_asks_once_and_then_sleeps() {
	let start = Instant::now();
	let mut poll = JobPoll::new(start);
	assert_eq!(asked(&mut poll, start, 9), [500]);
}

#[test]
fn a_quiet_program_is_noticed_without_any_more_output() {
	// `sleep 100`: the shell echoes the command, and then nothing happens.
	// Asked at the echo, the shell may still have the terminal.
	let (mut poll, now) = quiet();
	let echo = now + 100 * MS;
	poll.stir(echo);
	assert!(!poll.due(echo), "asked 100 ms ago");
	// Once 400 ms after the echo, and once more a full interval after it.
	assert_eq!(asked(&mut poll, now, 9), [500, 1000]);
}

#[test]
fn an_echo_after_a_long_rest_is_asked_about_at_once_and_again() {
	let (mut poll, now) = quiet();
	let echo = now + 60 * EVERY;
	poll.stir(echo);
	assert!(poll.due(echo));
	assert_eq!(asked(&mut poll, echo, 9), [500]);
}

#[test]
fn a_flood_is_asked_about_twice_a_second_and_no_more() {
	let (mut poll, start) = quiet();
	let mut times = Vec::new();
	for ms in 0..3000 {
		let now = start + ms * MS;
		poll.stir(now);
		if poll.due(now) {
			times.push(ms);
		}
	}
	assert_eq!(times, [500, 1000, 1500, 2000, 2500]);
	// The last word is had after the flood's end.
	assert_eq!(asked(&mut poll, start, 9), [3000, 3500]);
}

#[test]
fn a_clock_read_out_of_order_does_not_panic() {
	let (mut poll, now) = quiet();
	assert!(!poll.due(now - EVERY));
	poll.stir(now + EVERY);
	assert!(poll.due(now + EVERY));
	assert!(!poll.due(now));
}

#[test]
fn an_answer_is_never_older_than_the_last_output_nor_asked_for_in_a_rush() {
	// An event loop woken by output at random times and by the deadline.
	for seed in 0..200u64 {
		let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
		let mut random = |below: u64| {
			state ^= state << 13;
			state ^= state >> 7;
			state ^= state << 17;
			state % below
		};
		let (mut poll, start) = quiet();
		let (mut now, mut asks) = (start, vec![start]);
		let mut output = start;
		for _ in 0..30 {
			// Long rests, bursts, and everything between.
			let longest = [5, 200, 700, 4000][random(4) as usize];
			output = now + random(longest) as u32 * MS;
			while let Some(wake) = poll.deadline(false).filter(|&wake| wake < output) {
				assert!(poll.due(wake), "seed {seed}: woken for nothing");
				asks.push(wake);
			}
			now = output;
			poll.stir(now);
			if poll.due(now) {
				asks.push(now);
			}
		}
		while let Some(wake) = poll.deadline(false) {
			assert!(poll.due(wake));
			asks.push(wake);
		}
		let last = *asks.last().unwrap();
		assert!(last >= output + EVERY, "seed {seed}: a job may start late");
		assert!(last <= output + 2 * EVERY, "seed {seed}: and is seen soon");
		let hurried = asks.windows(2).find(|pair| pair[1] - pair[0] < EVERY);
		assert_eq!(hurried, None, "seed {seed}");
	}
}

#[test]
fn a_page_showing_the_answers_keeps_asking() {
	let (mut poll, now) = quiet();
	for asks in 1..5 {
		let wake = poll.deadline(true).expect("watched");
		assert_eq!(wake, now + asks * EVERY);
		assert!(poll.due(wake));
	}
	assert_eq!(poll.deadline(false), None, "the page was closed");
}

#[test]
fn only_the_open_processes_section_is_watched() {
	use SettingsPage::{Diagnostics, Main};
	assert!(watched(true, Diagnostics, Section::Processes));
	assert!(!watched(false, Diagnostics, Section::Processes), "closed");
	// The section stays chosen while another page shows.
	assert!(!watched(true, Main, Section::Processes));
	for section in [Section::Graphics, Section::Fonts, Section::Log] {
		assert!(!watched(true, Diagnostics, section), "{section:?}");
	}
}
