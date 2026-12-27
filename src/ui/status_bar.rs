//! The status bar's model: where the shell is, or what a program wrote to
//! its status line, on the left; the grid size, the theme and the last
//! command's state on the right. Harpia trades the place and the size.
use crate::{
	render::{
		header::{Rect, Style},
		status_bar::StatusBar,
		window_icons::WindowIcon,
	},
	shell_integration::{Phase, ShellIntegration},
	theme::Theme,
	ui::{bevel::Look, header::TabPalette},
};

pub(crate) struct StatusInput<'a> {
	/// The link under the pointer, shown instead of the place.
	pub link: Option<&'a str>,
	/// The text a program wrote to the DEC status line, shown instead of
	/// the place when it is not empty.
	pub host: Option<&'a str>,
	/// Who or where the shell is, when that is not the local user.
	pub place: Option<&'a str>,
	/// The working directory's last component.
	pub cwd: &'a str,
	/// The program the tab runs, as it was started.
	pub program: &'a str,
	pub shell: &'a ShellIntegration,
	/// Columns and rows.
	pub size: (usize, usize),
	pub look: Look,
	pub theme: &'a str,
	/// Whether typing goes to every pane of the tab.
	pub broadcast: bool,
	/// Whether the line discipline holds output back (`^S`).
	pub paused: bool,
}

/// The most characters of a running command line shown.
const COMMAND_CHARS: usize = 32;

/// Gaps between the right-hand items.
pub(crate) const SEPARATOR: &str = "  ·  ";
/// Between the program and its size in Harpia.
const GAP: &str = "    ";

/// The name the status bar gives the working directory `cwd`: `~` for the
/// home directory (on iOS an app container named by a UUID), `/` for the
/// root, else its last component.
pub(crate) fn cwd_label<'a>(cwd: &'a std::path::Path, home: Option<&std::path::Path>) -> &'a str {
	let home = home.filter(|home| !home.as_os_str().is_empty());
	if home.is_some_and(|home| cwd.components().eq(home.components())) {
		return "~";
	}
	match cwd.file_name() {
		Some(name) => name.to_str().unwrap_or("?"),
		None if cwd.has_root() => "/",
		None => "~",
	}
}

/// The working directory `cwd` in full, the home directory as `~`.
pub(crate) fn place_label(cwd: &std::path::Path, home: Option<&std::path::Path>) -> String {
	let home = home.filter(|home| !home.as_os_str().is_empty());
	let shown = match home.and_then(|home| cwd.strip_prefix(home).ok()) {
		Some(rest) if rest.as_os_str().is_empty() => "~".to_owned(),
		Some(rest) => format!("~{}{}", std::path::MAIN_SEPARATOR, rest.display()),
		None => cwd.display().to_string(),
	};
	printable(&shown)
}

fn printable(text: &str) -> String {
	text.chars().filter(|ch| !ch.is_control()).collect()
}

/// What a program started as `command` is called: its file's name, without
/// the dash of a login shell or the ending Windows gives a program.
pub(crate) fn program_name(command: &str) -> &str {
	let name = command.rsplit(['/', '\\']).next().unwrap_or(command);
	let name = name.trim_start_matches('-');
	name.strip_suffix(".exe").unwrap_or(name)
}

/// The left and right texts. Harpia says what runs and how large it is at
/// the left, and where, with all that is out of the ordinary, at the right.
pub(crate) fn status_text(input: &StatusInput) -> (String, String) {
	let steel = input.look == Look::Harpia;
	let host = input.host.filter(|host| !host.is_empty());
	let (cols, rows) = input.size;
	let size = format!("{cols} × {rows}");
	let place = match input.place {
		Some(place) => format!("{}{SEPARATOR}{}", printable(place), printable(input.cwd)),
		None => printable(input.cwd),
	};
	let left = match (input.link, host) {
		(Some(link), _) => format!("→ {}", printable(link)),
		(None, Some(host)) => printable(host),
		(None, None) if steel => {
			let program = printable(program_name(input.program));
			format!("{program}{GAP}{size}").trim_start().to_owned()
		}
		(None, None) => place.clone(),
	};
	let shell = input.shell;
	let command = match (shell.phase, &shell.command_line, &shell.last_error) {
		(Phase::Output, Some(line), _) => {
			let line = printable(line);
			let short: String = line.chars().take(COMMAND_CHARS).collect();
			let more = if short.len() < line.len() { "…" } else { "" };
			Some(format!("running {short}{more}"))
		}
		(Phase::Output, None, _) => Some("running".to_owned()),
		(_, _, Some(error)) => Some(format!("error {}", printable(error))),
		_ if input.look.quiet() && shell.last_exit_code == Some(0) => None,
		_ => shell.last_exit_code.map(|code| format!("exit {code}")),
	};
	let mut right = if steel { place } else { size };
	if !input.look.quiet() {
		right.push_str(SEPARATOR);
		right.push_str(&printable(input.theme));
	}
	if input.broadcast {
		right = format!("broadcasting to all panes{SEPARATOR}{right}");
	}
	if input.paused {
		right = format!("paused{SEPARATOR}{right}");
	}
	if let Some(command) = command {
		right.push_str(SEPARATOR);
		right.push_str(&command);
	}
	(left, right)
}

/// Where the bar goes in a window `(width, height)` large: `bar` pixels
/// tall, above the window's `border` and the system's `bottom` inset (the
/// home indicator or the keyboard), between its side insets.
pub(crate) fn status_rect(
	(width, height): (usize, usize),
	bar: usize,
	border: usize,
	bottom: usize,
	(left, right): (usize, usize),
) -> Rect {
	let y = height.saturating_sub(bar + border + bottom);
	(left, y, width.saturating_sub(left + right), bar)
}

/// The bar across `rect`, its text at `px`.
pub(crate) fn status_bar(
	input: &StatusInput,
	rect: Rect,
	(scale, px): (usize, f32),
	theme: &Theme,
) -> StatusBar {
	let mut palette = TabPalette::new(theme);
	palette.colors.wear(input.look);
	let (left, right) = status_text(input);
	// A link reads as one, in the accent color.
	let left_color = if input.link.is_some() {
		palette.accent
	} else if input.look.quiet() {
		palette.dim
	} else {
		theme.fg
	};
	StatusBar {
		icon: (input.look == Look::Minimal && input.link.is_none()).then_some(WindowIcon::Folder),
		rect,
		style: Style {
			scale,
			px,
			colors: palette.colors,
		},
		left: (left, left_color),
		right: (right, palette.dim),
	}
}
