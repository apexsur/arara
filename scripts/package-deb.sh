#!/usr/bin/env bash
# Build an installable Debian package from the release binary, and the empty
# `poopterm` package that brings it to those who installed it by that name.
set -euo pipefail
cd "$(dirname "$0")/.."

binary=${1:-target/release/ara}
if [[ ! -x "$binary" ]]; then
	echo "package-deb.sh: executable not found: $binary" >&2
	exit 1
fi
binary=$(realpath "$binary")
command -v dpkg-deb >/dev/null
command -v dpkg-shlibdeps >/dev/null
command -v tic >/dev/null

version=$("$binary" --version | sed -n 's/^arara //p')
if [[ -z "$version" ]]; then
	echo 'package-deb.sh: could not read version from the release binary' >&2
	exit 1
fi
debian_version="${version}-1"
# The first release named Arara (scripts/release.py notes it); any `poopterm`
# from before it owns files this package has. Until there is one, this is it.
first=$(sed -n 's/^first-version = "\(.*\)"$/\1/p' Cargo.toml)
first=${first:-$version}
architecture=$(dpkg --print-architecture)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
root="$work/root"

DESTDIR="$root" PREFIX=/usr ARARA_BIN="$binary" scripts/install.sh --no-build
mkdir -p "$root/DEBIAN" "$work/debian" dist
rm -f dist/arara_*.deb dist/poopterm_*.deb

cat >"$work/debian/control" <<EOF
Source: arara
Section: x11
Priority: optional
Maintainer: apexsur <apexsur@users.noreply.github.com>
Homepage: https://github.com/apexsur/arara

Package: arara
Architecture: $architecture
Depends: \${shlibs:Depends}
Description: fast software-rendered terminal emulator
 Arara is a tabbed terminal emulator with a software-rendered interface,
 configurable themes, image protocol support, and shell integration.
EOF

depends=$(cd "$work" && dpkg-shlibdeps -O -e "$root/usr/bin/ara" | sed -n 's/^shlibs:Depends=//p')
if [[ -z "$depends" ]]; then
	echo 'package-deb.sh: could not determine shared-library dependencies' >&2
	exit 1
fi

# python3-ara (ARA Records Ansible) has a /usr/bin/ara as well.
cat >"$root/DEBIAN/control" <<EOF
Package: arara
Version: $debian_version
Section: x11
Priority: optional
Architecture: $architecture
Depends: $depends
Breaks: poopterm (<< $first)
Replaces: poopterm (<< $first)
Conflicts: python3-ara
Maintainer: apexsur <apexsur@users.noreply.github.com>
Homepage: https://github.com/apexsur/arara
Description: fast software-rendered terminal emulator
 Arara is a tabbed terminal emulator with a software-rendered interface,
 configurable themes, image protocol support, and shell integration.
EOF

install -Dm644 LICENSE "$root/usr/share/doc/arara/copyright"
install -Dm644 THIRD_PARTY_NOTICES "$root/usr/share/doc/arara/THIRD_PARTY_NOTICES"
dpkg-deb --root-owner-group --build "$root" "dist/arara_${debian_version}_${architecture}.deb"

old="$work/poopterm"
mkdir -p "$old/DEBIAN"
cat >"$old/DEBIAN/control" <<EOF
Package: poopterm
Version: $debian_version
Section: oldlibs
Priority: optional
Architecture: all
Depends: arara
Maintainer: apexsur <apexsur@users.noreply.github.com>
Homepage: https://github.com/apexsur/arara
Description: transitional package for arara
 Poopterm is now called Arara. This package is empty and can be removed.
EOF
install -Dm644 LICENSE "$old/usr/share/doc/poopterm/copyright"
dpkg-deb --root-owner-group --build "$old" "dist/poopterm_${debian_version}_all.deb"
