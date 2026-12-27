//! The environment variables a user can set. Each has two names: `ARARA_X`,
//! and `POOPTERM_X` from before the rename. Every read goes through here, by
//! the new name, so that none knows only one of them.
use std::{env, ffi::OsString};

/// What `lookup` gives for the variable `name` (`ARARA_CONFIG`), else for its
/// old name.
pub(crate) fn find<T>(name: &str, lookup: impl Fn(&str) -> Option<T>) -> Option<T> {
	lookup(name).or_else(|| lookup(&name.replacen("ARARA_", "POOPTERM_", 1)))
}

/// `name`'s value in the process's environment, under either name.
pub(crate) fn os(name: &str) -> Option<OsString> {
	find(name, |name| env::var_os(name))
}

/// [`os`]'s value when it is UTF-8.
pub(crate) fn text(name: &str) -> Option<String> {
	os(name)?.into_string().ok()
}
