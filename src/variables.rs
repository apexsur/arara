//! The environment variables a user can set. Each has two names: `ARARA_X`,
//! and `POOPTERM_X` from before the rename. Every read goes through here, by
//! the new name, so that none knows only one of them. An old name still
//! works, with one warning.
use std::{
	collections::BTreeSet,
	env,
	ffi::OsString,
	sync::{Mutex, PoisonError},
};

use crate::warnings::warning;

/// The old names already warned about.
static WARNED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// What `lookup` gives for the variable `name` (`ARARA_CONFIG`), else for its
/// old name.
pub(crate) fn find<T>(name: &str, lookup: impl Fn(&str) -> Option<T>) -> Option<T> {
	lookup(name).or_else(|| {
		let old = name.replacen("ARARA_", "POOPTERM_", 1);
		let value = lookup(&old)?;
		let mut warned = WARNED.lock().unwrap_or_else(PoisonError::into_inner);
		if warned.insert(old.clone()) {
			warning!("{old} is now {name}; the old name still works");
		}
		Some(value)
	})
}

/// `name`'s value in the process's environment, under either name.
pub(crate) fn os(name: &str) -> Option<OsString> {
	find(name, |name| env::var_os(name))
}

/// [`os`]'s value when it is UTF-8.
pub(crate) fn text(name: &str) -> Option<String> {
	os(name)?.into_string().ok()
}
