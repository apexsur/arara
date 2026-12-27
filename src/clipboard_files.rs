//! The files on the clipboard on Linux and the BSDs, where file managers
//! offer them as lists of `file://` addresses beside or instead of text.
use crate::{
	shell_integration::command_line::percent_decode,
	term::iterm::{hostname, is_local},
};
use std::{io, path::PathBuf};

/// The types file managers list copied files in: the standard one, which
/// most offer, and GNOME's own, which older ones offered alone.
const TYPES: [&str; 2] = ["text/uri-list", "x-special/gnome-copied-files"];

/// Runs a clipboard helper: its name and arguments to what it printed.
type Run<'a> = &'a dyn Fn(&str, &[&str]) -> io::Result<String>;

/// The files on the clipboard, as the helpers `run` starts tell it; none
/// when it holds anything else or no helper answers. X11's `xsel` cannot
/// ask for a type, so without `xclip` there are none.
pub(crate) fn files(wayland: bool, run: Run) -> Vec<PathBuf> {
	if wayland && let Ok(offered) = run("wl-paste", &["--list-types"]) {
		let list = |kind| run("wl-paste", &["--no-newline", "--type", kind]);
		return listed(&offered, list);
	}
	let xclip = |kind| run("xclip", &["-selection", "clipboard", "-o", "-t", kind]);
	xclip("TARGETS").map_or_else(|_| Vec::new(), |offered| listed(&offered, xclip))
}

/// The files in the first of [`TYPES`] that is `offered`, one a line, and
/// that `fetch` gives.
fn listed(offered: &str, fetch: impl Fn(&'static str) -> io::Result<String>) -> Vec<PathBuf> {
	let has = |kind: &&str| offered.lines().any(|line| line.trim() == *kind);
	let Some(kind) = TYPES.into_iter().find(has) else {
		return Vec::new();
	};
	fetch(kind).map_or_else(|_| Vec::new(), |list| local_files(&list, hostname()))
}

/// The paths a list of addresses names, on the machine named `local`: all
/// of them or, when one is no file here (a web page, a file on a server),
/// none, so half a list is never pasted.
fn local_files(list: &str, local: &str) -> Vec<PathBuf> {
	let lines = list.lines().map(str::trim);
	// GNOME's list starts with what to do with the files; `#` starts a comment.
	let named = lines
		.filter(|line| !line.is_empty() && !line.starts_with('#') && !matches!(*line, "copy" | "cut"));
	let paths: Option<Vec<PathBuf>> = named.map(|line| local_file(line, local)).collect();
	paths.unwrap_or_default()
}

/// The path of `address`, a `file://` one on the machine named `local`.
fn local_file(address: &str, local: &str) -> Option<PathBuf> {
	let rest = address.strip_prefix("file:")?;
	// `file:/path` is as good as `file:///path`.
	let path = match rest.strip_prefix("//") {
		Some(rest) => {
			let (host, path) = rest.split_at(rest.find('/')?);
			is_local(host, local).then_some(path)?
		}
		None => rest,
	};
	let path = PathBuf::from(percent_decode(path)?);
	path.is_absolute().then_some(path)
}

#[cfg(test)]
#[path = "clipboard_files_tests.rs"]
mod tests;
