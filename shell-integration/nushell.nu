# >>> poopterm shell integration >>>
# Source this file from your config.nu to report command lines to Poopterm.
# Nushell marks prompts and commands (OSC 133) and reports the working
# directory (OSC 7) itself, as $env.config.shell_integration sets; its marks
# leave out the command line, which this adds with OSC 633 E.

# Escapes a command line for OSC 633 E: backslashes, `;` and control
# characters become \xAB, so none of them can end the sequence early.
def __poopterm_escape_command []: string -> string {
	let digits = [0 1 2 3 4 5 6 7 8 9 a b c d e f]
	mut text = ($in | str replace --all '\' '\\' | str replace --all ';' '\x3b')
	for code in (0..31 | append 127) {
		let escaped = $"\\x($digits | get ($code // 16))($digits | get ($code mod 16))"
		$text = ($text | str replace --all (char --integer $code) $escaped)
	}
	$text
}

# Remote hosts rarely have our terminfo entry, so a command line that
# runs ssh gets a common TERM until the next prompt. Changing TERM here,
# rather than wrapping ssh, keeps any ssh command of your own working, and
# leaves everything else (SSH_AUTH_SOCK, agent forwarding) as it was. Set
# ARARA_SSH_KEEP_TERM=1 (or POOPTERM_SSH_KEEP_TERM=1) to keep ours.
def --env __arara_before_command [line: string] {
	let ours = $env.TERM? in ['xterm-arara' 'xterm-poopterm']
	let keep = 'ARARA_SSH_KEEP_TERM' in $env or 'POOPTERM_SSH_KEEP_TERM' in $env
	if $ours and not $keep and $line =~ '(^|[\s;|(])\^?ssh(\s|$)' {
		$env.__POOPTERM_RESTORE_TERM = $env.TERM
		$env.TERM = 'xterm-256color'
	}
	print --no-newline $"\e]633;E;($line | __poopterm_escape_command)\e\\"
}

def --env __arara_before_prompt [] {
	if '__POOPTERM_RESTORE_TERM' in $env {
		$env.TERM = $env.__POOPTERM_RESTORE_TERM
		hide-env __POOPTERM_RESTORE_TERM
	}
}

# Adds the hooks once, even when this file is loaded twice. They replace an
# older file's, which know only xterm-poopterm; loaded later, that file finds
# the name it looks for, __poopterm_before, in ours and adds none.
do --env {
	let hooks = $env.config.hooks
	let names = {|hook, name|
		($hook | describe) == 'closure' and (view source $hook | str contains $name)
	}
	if not ($hooks.pre_execution | any {|hook| do $names $hook '__arara_before' }) {
		let commands = ($hooks.pre_execution | where {|hook| not (do $names $hook '__poopterm_before') })
		let prompts = ($hooks.pre_prompt | where {|hook| not (do $names $hook '__poopterm_before') })
		$env.config.hooks.pre_execution = ($commands | append {||
			# In place of __poopterm_before_command.
			__arara_before_command (commandline)
		})
		$env.config.hooks.pre_prompt = ($prompts | append {|| __arara_before_prompt })
	}
}
# <<< poopterm shell integration <<<
