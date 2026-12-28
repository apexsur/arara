//! When to ask the tabs what runs in them. Nothing tells a terminal that a
//! job started or ended, so it looks: at most twice a second, and only
//! while there is a reason to, so that an idle window sleeps.
use std::time::{Duration, Instant};

/// How long one answer is good for.
pub(super) const EVERY: Duration = Duration::from_millis(500);

pub(super) struct JobPoll {
	last: Instant,
	/// The last sign that a job may have started or ended.
	stirred: Option<Instant>,
}

impl JobPoll {
	pub(super) fn new(now: Instant) -> Self {
		Self {
			last: now,
			stirred: Some(now),
		}
	}

	/// A shell printed something: the echo of a command, or its prompt. The
	/// job may take a moment more to have the terminal.
	pub(super) fn stir(&mut self, now: Instant) {
		self.stirred = Some(now);
	}

	/// Whether to ask now.
	pub(super) fn due(&mut self, now: Instant) -> bool {
		if now.saturating_duration_since(self.last) < EVERY {
			return false;
		}
		self.last = now;
		// Asked this long after the last sign, the answer stands.
		self.stirred = self
			.stirred
			.filter(|&stirred| now.saturating_duration_since(stirred) < EVERY);
		true
	}

	/// When to wake up to ask, after a sign.
	pub(super) fn deadline(&self) -> Option<Instant> {
		self.stirred.map(|_| self.last + EVERY)
	}
}

#[cfg(test)]
#[path = "job_poll_tests.rs"]
mod tests;
