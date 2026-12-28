#!/bin/sh
# Installs arara system-wide, so every user, desktop, and sudo session
# finds it: binary, desktop entry, hicolor icons, and the terminfo entry.
#
#   scripts/install.sh               # builds as you, installs to /usr/local
#   scripts/install.sh --uninstall
#   scripts/install.sh --migrate     # removes what the old name left behind
#
# Run it as yourself: it asks for root (sudo or doas) only to copy files.
# PREFIX (default /usr/local) and DESTDIR (staging, for packaging) are
# honored. --no-build skips `cargo build`; ARARA_BIN picks the binary.
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
action=install
build=1
for argument in "$@"; do
	case $argument in
	--uninstall) action=uninstall ;;
	--migrate) action=migrate ;;
	--no-build) build=0 ;;
	-h | --help)
		sed -n '2,11p' "$0" | sed 's/^# \{0,1\}//'
		exit 0
		;;
	*)
		echo "install.sh: unknown option: $argument" >&2
		exit 2
		;;
	esac
done

PREFIX=${PREFIX:-/usr/local}
DESTDIR=${DESTDIR:-}
bindir=$PREFIX/bin
datadir=$PREFIX/share
icons="16x16:16 32x32:32 48x48:48 64x64:64 128x128:128 256x256:256 512x512:512"

# Runs a command as root where ask_root found that it takes that.
as_root=
run() { $as_root "$@"; }
ask_root() {
	for tool in sudo doas; do
		command -v "$tool" >/dev/null 2>&1 && as_root=$tool && break
	done
	[ -n "$as_root" ] || {
		echo "install.sh: $1 is not writable; run as root" >&2
		exit 1
	}
	echo "$2 $1 needs root; asking $as_root."
}

# Lets running desktops notice the change; harmless when the tools, or what
# they read, are missing.
refresh() {
	[ -z "$DESTDIR" ] || return 0
	! command -v update-desktop-database >/dev/null 2>&1 ||
		run update-desktop-database -q "$datadir/applications" 2>/dev/null || :
	! command -v gtk-update-icon-cache >/dev/null 2>&1 ||
		run gtk-update-icon-cache -q -t -f "$datadir/icons/hicolor" 2>/dev/null || :
}

# ncurses reads entries only from its own search path, which may leave out
# $PREFIX/share/terminfo (Fedora searches /usr/share/terminfo and
# /etc/terminfo only). Use that directory when ncurses searches it, else the
# first system directory ncurses does. A prefix chosen on purpose is kept.
terminfo=$datadir/terminfo
if [ "$PREFIX" = /usr/local ] && command -v infocmp >/dev/null 2>&1; then
	searched=$(infocmp -D 2>/dev/null | grep -v "^$HOME/" || true)
	if [ -n "$searched" ] && ! printf '%s\n' "$searched" | grep -qx "$terminfo"; then
		terminfo=$(printf '%s\n' "$searched" | head -n 1)
	fi
fi

# The files a version called $1 with the binary $2 installed to the binary
# and data directories $3 and $4.
files_of() {
	printf '%s\n' "$3/$2" "$4/applications/$1.desktop" "$4/icons/hicolor/scalable/apps/$1.svg"
	for icon in $icons; do printf '%s\n' "$4/icons/hicolor/${icon%%:*}/apps/$1.png"; done
}
# A terminfo entry's files in the directory $1: by first letter, or by its
# code on macOS.
old_entries() { printf '%s\n' "$1/x/xterm-poopterm" "$1/78/xterm-poopterm" "$1/p/poopterm" "$1/70/poopterm"; }
new_entries() { printf '%s\n' "$1/x/xterm-arara" "$1/78/xterm-arara" "$1/a/arara" "$1/61/arara"; }

# Removes the files listed on standard input, all at once: each run may ask
# for a password.
remove() {
	set --
	while IFS= read -r file; do set -- "$@" "$file"; done
	[ $# = 0 ] || run rm -f "$@"
}

# What is left from when Arara was called Poopterm, and the user's own places
# for it. macOS has one directory where others have four.
home=${HOME:-/nonexistent}
base() {
	case $1 in
	/*) echo "$1" ;;
	*) if [ "$(uname)" = Darwin ]; then echo "$home/Library/Application Support"; else echo "$home/$2"; fi ;;
	esac
}
config_home=$(base "${XDG_CONFIG_HOME:-}" .config)
data_home=$(base "${XDG_DATA_HOME:-}" .local/share)
state_home=$(base "${XDG_STATE_HOME:-}" .local/state)
cache_home=$(base "${XDG_CACHE_HOME:-}" .cache)
config=${ARARA_CONFIG:-$config_home/arara/config.toml}

# Whether the configuration asks for the old TERM, for hosts that know no
# other (docs/configuration.md).
old_term() { grep -Eqs '^[[:space:]]*term[[:space:]]*=[[:space:]]*"(xterm-)?poopterm"' "$config"; }

left_over() {
	{
		files_of poopterm poopterm "$DESTDIR$bindir" "$DESTDIR$datadir"
		[ -n "$DESTDIR" ] || {
			# The first installer's, and a link the README suggested.
			files_of poopterm poopterm "$home/.local/bin" "$data_home"
			echo "$home/Applications/Poopterm.app"
		}
		old_term || {
			old_entries "$DESTDIR$datadir/terminfo"
			old_entries "$DESTDIR$terminfo"
			[ -n "$DESTDIR" ] || {
				old_entries "$data_home/terminfo"
				old_entries "$home/.terminfo"
				infocmp -D 2>/dev/null | while IFS= read -r directory; do old_entries "$directory"; done
			}
		}
	} | sort -u | while IFS= read -r file; do
		# A directory by such a name is something else, or a real app.
		[ -f "$file" ] || [ -L "$file" ] || continue
		if packaged "$file"; then
			echo "Kept $file: a package's, for its package manager to remove." >&2
		else
			printf '%s\n' "$file"
		fi
	done
}
packaged() {
	pacman -Qqo "$1" >/dev/null 2>&1 || dpkg -S "$1" >/dev/null 2>&1 || rpm -qf "$1" >/dev/null 2>&1
}

# Settles the user's directory "$1/poopterm". Arara renames one itself when
# it starts and there is no new one; else it never looks at the old one.
settle() {
	old=$1/poopterm
	[ -d "$old" ] || return 0
	if [ ! -d "$1/arara" ]; then
		echo "Start Arara once: it renames $old, with everything in it."
	elif [ -L "$old" ]; then
		echo "Kept $old: a link of yours. Arara does not use it."
	elif [ "$2" = cache ] || [ -z "$(find "$old" ! -type d -size +0)" ]; then
		rm -rf "$old"
		echo "Removed $old, which Arara does not use."
	else
		echo "Kept $old: it has files of yours. Arara uses $1/arara; delete the old one if you need nothing from it."
	fi
}

if [ "$action" = migrate ]; then
	stop() {
		echo "install.sh: $1" >&2
		exit 1
	}
	[ -x "$DESTDIR$bindir/ara" ] || command -v ara >/dev/null 2>&1 ||
		stop "Arara is not installed yet; run make install first"
	! pgrep -x poopterm >/dev/null 2>&1 || stop "a Poopterm is still running; close it first"
	case ${TERM:-} in *poopterm) stop "this terminal is still called $TERM; run this in Arara" ;; esac

	files=$(left_over)
	[ -z "$files" ] || {
		echo "Removing what Arara installed as Poopterm:"
		printf '%s\n' "$files" | sed 's/^/  /'
		theirs=$(printf '%s\n' "$files" | while IFS= read -r file; do
			if [ -w "$(dirname "$file")" ]; then rm -f "$file"; else printf '%s\n' "$file"; fi
		done)
		[ -z "$theirs" ] || {
			ask_root "$(dirname "$(printf '%s\n' "$theirs" | head -n 1)")" "Removing from"
			printf '%s\n' "$theirs" | remove
		}
		refresh
	}
	! old_term || echo "Kept the terminfo entry of Poopterm: $config asks for it."
	settled=
	[ -n "$DESTDIR" ] || {
		# One directory may be several of these, as on macOS: a cache is only
		# thrown away where it is nothing else.
		kept=$(printf '%s\n' "$config_home" "$data_home" "$state_home" | sort -u)
		settled=$(
			printf '%s\n' "$kept" | while IFS= read -r directory; do settle "$directory" kept; done
			printf '%s\n' "$kept" | grep -Fxq "$cache_home" || settle "$cache_home" cache
		)
	}
	[ -z "$settled" ] || printf '%s\n' "$settled"
	[ -n "$files$settled" ] || echo "Nothing to remove."
	exit 0
fi

target=$DESTDIR$PREFIX
while [ ! -e "$target" ]; do target=$(dirname "$target"); done
[ -w "$target" ] || ask_root "$DESTDIR$PREFIX" "Installing to"

if [ "$action" = uninstall ]; then
	# Never $bindir/arara, which is another program's (TeX Live's).
	{
		files_of arara ara "$DESTDIR$bindir" "$DESTDIR$datadir"
		files_of poopterm poopterm "$DESTDIR$bindir" "$DESTDIR$datadir"
		new_entries "$DESTDIR$terminfo"
		old_entries "$DESTDIR$terminfo"
	} | remove
	refresh
	echo "Removed arara from $DESTDIR$PREFIX"
	exit 0
fi

binary=${ARARA_BIN:-$root/target/release/ara}
if [ "$build" = 1 ]; then
	command -v cargo >/dev/null 2>&1 || {
		echo "install.sh: cargo not found; run this script as yourself, not with sudo" >&2
		exit 1
	}
	(cd "$root" && sh scripts/build.sh --release --locked)
fi
[ -f "$binary" ] || {
	echo "install.sh: $binary not found; build it with cargo build --release" >&2
	exit 1
}

desktop=$(mktemp)
trap 'rm -f "$desktop"' EXIT
sed -e "s|^Exec=ara|Exec=$bindir/ara|" -e "s|^TryExec=ara|TryExec=$bindir/ara|" \
	"$root/packaging/arara.desktop" >"$desktop"

run install -d "$DESTDIR$bindir" "$DESTDIR$datadir/applications"
run install -m 755 "$binary" "$DESTDIR$bindir/ara"
run install -m 644 "$desktop" "$DESTDIR$datadir/applications/arara.desktop"
for icon in $icons; do
	run install -d "$DESTDIR$datadir/icons/hicolor/${icon%%:*}/apps"
	run install -m 644 "$root/assets/icon.linux/${icon#*:}.png" \
		"$DESTDIR$datadir/icons/hicolor/${icon%%:*}/apps/arara.png"
done
run install -d "$DESTDIR$datadir/icons/hicolor/scalable/apps"
run install -m 644 "$root/assets/arara.svg" "$DESTDIR$datadir/icons/hicolor/scalable/apps/arara.svg"
# Shells get TERM=xterm-arara only with this entry; see src/terminfo.rs.
# The full entry needs ncurses 6.1; macOS's tic (6.0) refuses entries over
# 4096 bytes, and gets the small entry instead.
if command -v tic >/dev/null 2>&1; then
	run install -d "$DESTDIR$terminfo"
	# The old names are for shells and tmux servers from before the rename: a
	# package may meet some, and here they stay where they are or asked for.
	names='s/|xterm-poopterm|poopterm|/|/'
	present=$(old_entries "$DESTDIR$terminfo" | while IFS= read -r file; do [ ! -e "$file" ] || echo "$file"; done)
	if [ -n "$DESTDIR$present" ] || old_term; then names=; fi
	full=$(mktemp)
	small=$(mktemp)
	trap 'rm -f "$desktop" "$full" "$small"' EXIT
	sed "$names" "$root/terminfo/arara.terminfo" >"$small"
	cat "$small" "$root/terminfo/arara-extra.terminfo" >"$full"
	chmod 644 "$full" "$small"
	if ! run tic -x -o "$DESTDIR$terminfo" "$full" 2>/dev/null; then
		echo "Note: this tic cannot compile the full entry; installing the small terminfo entry."
		run tic -x -o "$DESTDIR$terminfo" "$small"
	fi
else
	echo "Note: tic not found; shells will use TERM=xterm-256color."
fi
refresh

echo "Installed arara to $DESTDIR$PREFIX"
if [ -z "$DESTDIR" ] && [ -n "$(left_over 2>/dev/null)" ]; then
	echo "Files from when it was called Poopterm are still installed; make migrate removes them."
fi
