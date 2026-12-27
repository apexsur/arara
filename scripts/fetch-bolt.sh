#!/usr/bin/env bash
# Puts llvm-bolt and merge-fdata, from LLVM's own release, in DIRECTORY/bin:
#
#   scripts/fetch-bolt.sh DIRECTORY
#
# For the amd64 package's container: Ubuntu 22.04 has no BOLT that knows rustc's
# LLVM. The archive is over a gigabyte and is not kept; the four files taken
# from it are, and a second run with the same version does nothing.
#
# The version follows rustc's LLVM (`rustc -vV`): move it, with the
# checksum, when rust-toolchain.toml moves to a new major version.
set -euo pipefail

version=23.1.8
directory=${1:?usage: scripts/fetch-bolt.sh DIRECTORY}
name=LLVM-$version-Linux-X64
sum=d14d3b1a4aa77813d489e79ea27c9dd8f9d560f6be416ece307dffaf8e3a4c0b
if [[ $(uname -m) != x86_64 ]]; then
	echo "fetch-bolt.sh: only for x86-64, not $(uname -m)" >&2
	exit 1
fi

if [[ -f $directory/version && $(<"$directory/version") == "$name" ]]; then
	echo "fetch-bolt.sh: $name is already in $directory"
	exit 0
fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
curl --proto '=https' --tlsv1.2 -fsSL --retry 3 -o "$work/llvm.tar.zst" \
	"https://github.com/llvm/llvm-project/releases/download/llvmorg-$version/$name.tar.zst"
echo "$sum  $work/llvm.tar.zst" | sha256sum -c
mkdir -p "$directory"
# llvm-bolt finds its run-time library beside it, in ../lib. LLVM packs with
# a larger window than zstd accepts unasked.
zstd -dc --long=30 "$work/llvm.tar.zst" | tar -xf - -C "$directory" --strip-components=1 \
	"$name/bin/llvm-bolt" "$name/bin/merge-fdata" "$name/lib/libbolt_rt_instr.a" "$name/lib/libbolt_rt_hugify.a"
"$directory/bin/llvm-bolt" --version
echo "$name" >"$directory/version"
