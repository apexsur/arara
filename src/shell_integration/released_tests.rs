//! The hooks beside those of an earlier release. Setup is documented as
//! `--print-shell-integration zsh >> ~/.zshrc`, so the scripts of old
//! releases sit in people's startup files and load beside the ones the app
//! injects, in either order: bash and nushell read the user's file first, zsh
//! and fish the injected one. `shell-integration/released/` holds
//! them as 26.12.5 shipped them.
//! Each test skips when its shell is not installed.
use super::tests::{Scratch, fake_ssh, shell_command};
use std::process::Command;

/// A shell with its script of today and of 26.12.5, and how to start it
/// without startup files.
struct Hooked {
	shell: &'static str,
	args: &'static [&'static str],
	today: &'static str,
	released: &'static str,
	/// Shows one prompt: everything the hooks print around it.
	prompt: &'static str,
}

const BASH: Hooked = Hooked {
	shell: "bash",
	args: &["--norc", "-c"],
	today: "shell-integration/bash.sh",
	released: "shell-integration/released/bash.sh",
	// PS1 unexpanded: macOS's bash 3.2 has no ${PS1@P}.
	prompt: "eval \"$PROMPT_COMMAND\"; printf %s \"$PS1\"",
};
const ZSH: Hooked = Hooked {
	shell: "zsh",
	args: &["-fc"],
	today: "shell-integration/zsh.zsh",
	released: "shell-integration/released/zsh.zsh",
	prompt: "for hook in $precmd_functions; do $hook; done",
};
const FISH: Hooked = Hooked {
	shell: "fish",
	args: &["--no-config", "-c"],
	today: "shell-integration/fish.fish",
	released: "shell-integration/released/fish.fish",
	prompt: "emit fish_prompt; fish_prompt",
};
const NU: Hooked = Hooked {
	shell: "nu",
	args: &["-n", "-c"],
	today: "shell-integration/nushell.nu",
	released: "shell-integration/released/nushell.nu",
	prompt: "for hook in $env.config.hooks.pre_execution { do --env $hook }",
};
const POWERSHELL: Hooked = Hooked {
	shell: "pwsh",
	args: &["-NoProfile", "-Command"],
	today: "shell-integration/powershell.ps1",
	released: "shell-integration/released/powershell.ps1",
	prompt: "Prompt",
};

impl Hooked {
	/// Loads `scripts` in this order, then runs `then`: what it printed, or
	/// `None` without the shell.
	fn load(&self, scripts: &[&str], then: &str, env: &[(&str, &str)]) -> Option<String> {
		Command::new(self.shell).arg("--version").output().ok()?;
		let source = if self.shell == "pwsh" { "." } else { "source" };
		let mut script: String = scripts
			.iter()
			.map(|path| format!("{source} ./{path}; "))
			.collect();
		script.push_str(then);
		// The shell reports the fake ssh busy when another thread forked
		// while it was written; that run says nothing, so run it again.
		let output = crate::busy_tests::retry_busy(|| {
			let output = shell_command(self.shell)
				.args(self.args)
				.arg(&script)
				.env_remove("ARARA_SSH_KEEP_TERM")
				.env_remove("POOPTERM_SSH_KEEP_TERM")
				.envs(env.iter().copied())
				.output()?;
			if crate::busy_tests::busy_in(&output.stderr) {
				return Err(std::io::ErrorKind::ExecutableFileBusy.into());
			}
			Ok(output)
		})
		.unwrap();
		let stderr = String::from_utf8_lossy(&output.stderr);
		assert_eq!(stderr, "", "{} loading {scripts:?}", self.shell);
		Some(String::from_utf8_lossy(&output.stdout).into_owned())
	}

	/// Every order the two scripts can load in, each also alone and twice.
	fn orders(&self) -> [Vec<&'static str>; 6] {
		let (today, released) = (self.today, self.released);
		[
			vec![today],
			vec![today, today],
			vec![released, today],
			vec![today, released],
			vec![released, today, released],
			vec![today, released, today],
		]
	}

	/// Asserts that one prompt prints each of `marks` once, in every order.
	fn prints_once(&self, marks: &[&str]) {
		for order in self.orders() {
			let Some(output) = self.load(&order, self.prompt, &[]) else {
				return;
			};
			for mark in marks {
				assert_eq!(
					output.matches(mark).count(),
					1,
					"{} loading {order:?}: {mark:?} in {output:?}",
					self.shell
				);
			}
		}
	}
}

#[test]
fn bash_marks_a_prompt_once_beside_an_older_script() {
	BASH.prints_once(&["\x1b]133;D;", "\x1b]133;A;", "\x1b]7;", "\\e]133;B"]);
}

#[test]
fn zsh_marks_a_prompt_once_beside_an_older_script() {
	ZSH.prints_once(&["\x1b]133;D;", "\x1b]133;A;", "\x1b]7;"]);
}

#[test]
fn fish_marks_a_prompt_once_beside_an_older_script() {
	if super::fish_tests::fish_marks_prompts() == Some(true) {
		FISH.prints_once(&["\x1b]7;"]);
	} else {
		FISH.prints_once(&["\x1b]133;D;", "\x1b]133;A;", "\x1b]7;", "\x1b]133;B"]);
	}
}

#[test]
fn nushell_reports_a_command_once_beside_an_older_script() {
	NU.prints_once(&["\x1b]633;E;"]);
}

#[test]
fn powershell_marks_a_prompt_once_beside_an_older_script() {
	POWERSHELL.prints_once(&["\x1b]133;D;", "\x1b]133;A", "\x1b]7;", "\x1b]133;B"]);
}

/// A guard set by a script of either name, from any release, is enough: the
/// hooks must not load.
#[test]
fn either_guard_keeps_the_hooks_from_loading() {
	for guard in [
		"__ARARA_INTEGRATION_LOADED",
		"__POOPTERM_INTEGRATION_LOADED",
	] {
		for (hooked, set) in [
			(&BASH, format!("{guard}=1")),
			(&ZSH, format!("{guard}=1")),
			(&FISH, format!("set -g {guard} 1")),
			(&POWERSHELL, format!("$env:{guard} = '1'")),
		] {
			let (source, tail) = match hooked.shell {
				"pwsh" => (".", "Prompt"),
				"bash" => ("source", "eval \"$PROMPT_COMMAND\""),
				_ => ("source", hooked.prompt),
			};
			let then = format!("{set}; {source} ./{}; {tail}", hooked.today);
			let Some(output) = hooked.load(&[], &then, &[]) else {
				continue;
			};
			assert!(
				!output.contains("\x1b]133;D") && !output.contains("\x1b]7;"),
				"{} with {guard}: {output:?}",
				hooked.shell
			);
		}
	}
}

#[test]
fn the_hooks_set_both_guards() {
	for (hooked, show) in [
		(
			&BASH,
			"echo \"$__ARARA_INTEGRATION_LOADED $__POOPTERM_INTEGRATION_LOADED\"",
		),
		(
			&ZSH,
			"echo \"$__ARARA_INTEGRATION_LOADED $__POOPTERM_INTEGRATION_LOADED\"",
		),
		(
			&FISH,
			"echo \"$__ARARA_INTEGRATION_LOADED $__POOPTERM_INTEGRATION_LOADED\"",
		),
		(
			&POWERSHELL,
			"\"$env:__ARARA_INTEGRATION_LOADED $env:__POOPTERM_INTEGRATION_LOADED\"",
		),
	] {
		if let Some(output) = hooked.load(&[hooked.today], show, &[]) {
			assert_eq!(output.trim_end(), "1 1", "{}", hooked.shell);
		}
	}
}

/// The TERM the fake `ssh` in `path` starts with after loading `scripts`.
fn ssh_term(
	hooked: &Hooked,
	path: &std::ffi::OsStr,
	scripts: &[&str],
	env: &[(&str, &str)],
) -> Option<String> {
	let mut vars = vec![("PATH", path.to_str().unwrap())];
	vars.extend_from_slice(env);
	let output = hooked.load(scripts, "ssh host", &vars)?;
	Some(output.trim_end().to_owned())
}

/// A script from before the rename knows one TERM, and loaded first it keeps
/// the rest of ours from loading; `ssh` must still not send ours to a host
/// that has no entry for it.
#[test]
fn ssh_gets_a_common_term_under_either_name_beside_an_older_script() {
	let scratch = Scratch::new("released-ssh-common");
	let path = fake_ssh(&scratch.0);
	for hooked in [&BASH, &ZSH, &FISH] {
		for term in ["xterm-arara", "xterm-poopterm"] {
			for order in hooked.orders() {
				if let Some(output) = ssh_term(hooked, &path, &order, &[("TERM", term)]) {
					assert_eq!(
						output, "ssh-term=xterm-256color",
						"{} with {term} loading {order:?}",
						hooked.shell
					);
				}
			}
		}
	}
}

#[test]
fn ssh_keeps_the_term_when_either_variable_asks_or_it_is_not_ours() {
	let scratch = Scratch::new("released-ssh-kept");
	let path = fake_ssh(&scratch.0);
	for hooked in [&BASH, &ZSH, &FISH] {
		let scripts = [hooked.today];
		for keep in ["ARARA_SSH_KEEP_TERM", "POOPTERM_SSH_KEEP_TERM"] {
			for term in ["xterm-arara", "xterm-poopterm"] {
				if let Some(output) = ssh_term(hooked, &path, &scripts, &[("TERM", term), (keep, "1")]) {
					let kept = format!("ssh-term={term}");
					assert_eq!(output, kept, "{} with {keep}", hooked.shell);
				}
			}
		}
		// Names that only resemble ours, and other terminals'.
		for term in ["xterm-araras", "xterm-256color", "tmux-256color"] {
			if let Some(output) = ssh_term(hooked, &path, &scripts, &[("TERM", term)]) {
				assert_eq!(output, format!("ssh-term={term}"), "{}", hooked.shell);
			}
		}
	}
}

/// TERM while nushell runs `ssh host`, then after the next prompt, with every
/// hook the scripts added run as nushell runs them.
fn nu_terms(scripts: &[&str], env: &[(&str, &str)]) -> Option<String> {
	let then = "commandline edit --replace 'ssh host'; let hooks = $env.config.hooks; \
		for hook in $hooks.pre_execution { do --env $hook }; let during = $env.TERM; \
		for hook in $hooks.pre_prompt { do --env $hook }; \
		print -n $'|($during) ($env.TERM)'";
	let output = NU.load(scripts, then, env)?;
	Some(output.rsplit_once('|')?.1.to_owned())
}

#[test]
fn nushell_lends_ssh_a_common_term_under_either_name_beside_an_older_script() {
	for term in ["xterm-arara", "xterm-poopterm"] {
		for order in NU.orders() {
			if let Some(terms) = nu_terms(&order, &[("TERM", term)]) {
				assert_eq!(terms, format!("xterm-256color {term}"), "loading {order:?}");
			}
		}
		for keep in ["ARARA_SSH_KEEP_TERM", "POOPTERM_SSH_KEEP_TERM"] {
			if let Some(terms) = nu_terms(&[NU.today], &[("TERM", term), (keep, "1")]) {
				assert_eq!(terms, format!("{term} {term}"), "with {keep}");
			}
		}
	}
	if let Some(terms) = nu_terms(&[NU.today], &[("TERM", "tmux-256color")]) {
		assert_eq!(terms, "tmux-256color tmux-256color");
	}
}

/// Replacing an older script's hooks must not take the user's with them.
#[test]
fn nushell_keeps_the_users_hooks_when_it_replaces_an_older_scripts() {
	let user = "$env.config.hooks.pre_execution = [{|| print -n user}]; \
		$env.config.hooks.pre_prompt = [{|| print -n prompt}]; ";
	for order in NU.orders() {
		let sources: String = order
			.iter()
			.map(|path| format!("source ./{path}; "))
			.collect();
		let then = format!(
			"{user}{sources}let hooks = $env.config.hooks; \
			 print -n ($hooks.pre_execution | length) ($hooks.pre_prompt | length); \
			 do ($hooks.pre_execution | first); do ($hooks.pre_prompt | first)"
		);
		if let Some(output) = NU.load(&[], &then, &[]) {
			assert_eq!(output, "22userprompt", "loading {order:?}");
		}
	}
}
