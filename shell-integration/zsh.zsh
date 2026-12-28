# >>> arara shell integration >>>
# Source this file from ~/.zshrc to enable OSC 133 and OSC 7 integration.

# Remote hosts rarely have our terminfo entry; connect with a common TERM
# instead. Set ARARA_SSH_KEEP_TERM=1 (or POOPTERM_SSH_KEEP_TERM=1) to keep
# ours. This comes before the guard: an older script, loaded first, knows
# only xterm-poopterm.
if [[ $TERM == (xterm-arara|xterm-poopterm) && -z ${ARARA_SSH_KEEP_TERM-}${POOPTERM_SSH_KEEP_TERM-} ]] &&
	(( ! $+functions[ssh] )); then
	ssh() { TERM=xterm-256color command ssh "$@"; }
fi

# Loaded once, under either name: a second script would mark prompts twice.
# Older ones set no variable, and look for _poopterm_precmd.
if [[ -n ${__ARARA_INTEGRATION_LOADED-}${__POOPTERM_INTEGRATION_LOADED-} ]] ||
	(( $+functions[_poopterm_precmd] )); then
	return
fi
typeset -g __ARARA_INTEGRATION_LOADED=1 __POOPTERM_INTEGRATION_LOADED=1
_poopterm_precmd() { :; }

autoload -Uz add-zsh-hook add-zle-hook-widget

# Percent-encodes every byte of $1 outside the URI-unreserved set into
# REPLY, so control characters cannot end an OSC sequence early. Bytes are
# read as numbers, not through the locale: musl's C locale maps 0x80-0xFF
# to U+DF80-U+DFFF, so printf "'c" turned é into %DFC3%DFA9 there.
_arara_url_encode() {
	setopt local_options no_multibyte
	local LC_ALL=C char hex
	REPLY=
	for char in ${(s::)1}; do
		case $char in
			([a-zA-Z0-9/._~-]) REPLY+=$char ;;
			(*) printf -v hex '%%%02X' $(( #char & 255 )); REPLY+=$hex ;;
		esac
	done
}

_arara_precmd() {
	# `status` is read-only and `path` is tied to $PATH in zsh; use other names.
	local exit_code=$? REPLY
	# Not when this file is read: that may be before the line editor is
	# there, which refuses the hook, and before ~/.zshrc sets a widget of its
	# own (Oh My Zsh does), which would replace ours instead of joining it.
	if (( ! ${+__ARARA_LINE_INIT} )); then
		typeset -g __ARARA_LINE_INIT=1
		zmodload zsh/zle 2>/dev/null &&
			add-zle-hook-widget zle-line-init _arara_line_init
	fi
	print -rn -- $'\e]133;D;'"$exit_code"$'\a'
	# Clicks in the input line may move the cursor with arrow keys.
	print -rn -- $'\e]133;A;cl=line\a'
	_arara_url_encode "$PWD"
	# Naming the host keeps ssh sessions' directories apart from local ones.
	print -rn -- $'\e]7;file://'"$HOST$REPLY"$'\a'
}

_arara_preexec() {
	local REPLY
	_arara_url_encode "$1"
	print -rn -- $'\e]133;C;cmdline_url='"$REPLY"$'\a'
}

_arara_line_init() {
	print -rn -- $'\e]133;B\a'
}

# Continuation prompts are prompts too; zle-line-init ends them with B.
PS2=$'%{\e]133;A;k=s\a%}'"$PS2"
add-zsh-hook precmd _arara_precmd
add-zsh-hook preexec _arara_preexec
# <<< arara shell integration <<<
