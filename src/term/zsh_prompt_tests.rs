//! A real, interactive zsh with the hooks loaded as Arara loads them: it
//! says when its prompt takes a command, whatever the user's files do.
use super::{
	Term,
	pty_harness_tests::{drive, screen},
};
use crate::{
	parser::Parser,
	shell_integration::{
		Phase,
		inject::{Shell, injection_env, install_scripts},
	},
	sys::spawn::Command,
};
use std::path::PathBuf;

/// A home directory of its own, removed at the end.
struct Home(PathBuf);

impl Home {
	fn new(name: &str, zshrc: &str) -> Self {
		let dir = std::env::temp_dir().join(format!("arara-zsh-{}-{name}", std::process::id()));
		std::fs::create_dir_all(&dir).unwrap();
		std::fs::write(dir.join(".zshrc"), format!("PS1='$ '\n{zshrc}\n")).unwrap();
		install_scripts(&dir.join("hooks")).unwrap();
		Self(dir)
	}
}

impl Drop for Home {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.0);
	}
}

/// What the terminal knew at each prompt: the phase, and where input starts.
type Prompts = Vec<(Phase, usize)>;

/// Runs zsh with `zshrc` as the user's file and `lines` typed at its
/// prompts, one each; `None` without zsh.
fn prompts(name: &str, zshrc: &str, lines: &[&str]) -> Option<(Prompts, Term)> {
	let installed = std::process::Command::new("zsh")
		.arg("-fc")
		.arg(":")
		.status();
	if !installed.is_ok_and(|status| status.success()) {
		return None;
	}
	let home = Home::new(name, zshrc);
	let mut command = Command::new("zsh")
		// Without the system's own files: Debian's may stop to ask whether
		// to trust the directories completions come from.
		.arg("-d")
		.env("HOME", &home.0)
		.env("TERM", "xterm-256color")
		.cwd(&home.0);
	for (key, value) in injection_env(Shell::Zsh, &home.0.join("hooks"), |_| None) {
		command = command.env(key, value);
	}
	let (mut parser, mut seen, mut waited) = (Parser::new(), Prompts::new(), 0);
	let mut lines = lines.iter();
	let term = drive(
		&command,
		(60, 24),
		|term, bytes| {
			parser.advance(term, bytes);
			std::mem::take(&mut term.responses)
		},
		|term| {
			let shown = term.grid[term.cy][0].ch == '$' && term.cx == 2;
			if !shown && waited < 30 {
				// Still starting, on a busy machine.
				waited += 1;
				return Some(Vec::new());
			}
			assert!(shown, "no prompt: {:?}", screen(term));
			let row = term.history_base + term.scrollback.len() + term.cy;
			seen.push((term.shell.phase, term.shell.input_start(row)));
			lines.next().map(|line| format!("{line}\r").into_bytes())
		},
	);
	Some((seen, term))
}

/// Every prompt is ready for a command, which starts after `$ `.
const READY: (Phase, usize) = (Phase::Command, 2);

#[test]
fn zsh_says_at_every_prompt_that_it_takes_a_command() {
	let Some((seen, term)) = prompts("plain", "", &["echo one", "false"]) else {
		return;
	};
	assert_eq!(seen, [READY; 3]);
	let commands: Vec<_> = (term.command_blocks().into_iter())
		.filter_map(|block| block.command)
		.collect();
	assert_eq!(commands, ["echo one", "false"]);
}

#[test]
fn a_users_own_line_init_widget_runs_beside_ours() {
	// Oh My Zsh sets one from .zshrc, after our hooks were loaded.
	let zshrc = "zle-line-init() { typeset -g INITS=$(( INITS + 1 )) }\nzle -N zle-line-init";
	let Some((seen, term)) = prompts("widget", zshrc, &["echo ran $INITS"]) else {
		return;
	};
	assert_eq!(seen, [READY; 2]);
	let blocks = term.command_blocks();
	let (start, end) = blocks[0].output.zip(blocks[0].end).unwrap();
	assert_eq!(term.output_text(start, end), "ran 1", "theirs still runs");
}

#[test]
fn a_users_own_prompt_hook_does_not_keep_ours_away() {
	let zshrc = "autoload -Uz add-zsh-hook\nmine() { : }\nadd-zsh-hook precmd mine\nbindkey -v";
	let Some((seen, _)) = prompts("precmd", zshrc, &["true"]) else {
		return;
	};
	assert_eq!(seen, [READY; 2]);
}
