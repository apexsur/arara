<p align="center">
  <img src="assets/icon.png" alt="Arara app icon" width="128">
</p>

<h1 align="center">Arara</h1>

<p align="center">
  A fast, hardware-accelerated terminal emulator written in Rust, with its
  own Vulkan renderer, escape-sequence parser, font engine and image decoders.
</p>

<p align="center">
  <a href="https://github.com/apexsur/arara/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/apexsur/arara/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <a href="https://github.com/apexsur/arara/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/apexsur/arara"></a>
  <a href="LICENSE"><img alt="License: AGPL-3.0-or-later" src="https://img.shields.io/badge/license-AGPL--3.0--or--later-blue"></a>
  <a href="https://fluxer.gg/WEYbeUX0"><img alt="Chat on Fluxer" src="https://img.shields.io/badge/chat-on%20Fluxer-blue"></a>
</p>

![Arara showing a cargo build, a benchmark table, styled text and a truecolor gradient in the Arara theme](assets/screenshot.png)

Arara handles real-world output at 67–280 MB/s end to end (126 MB/s
overall, images included) on a low-power laptop CPU, within 10% of what
the kernel's PTY itself delivers on 13 of 17 workloads; see
[performance](docs/performance.md). It runs on Linux, macOS and FreeBSD,
on [Linux phones](#linux-phones-and-tablets), and on
[iPhone and iPad](#iphone-and-ipad) as a sideloaded app.
Arara is an opinionated xterm: it implements xterm's control sequences
except a short list it leaves out on purpose (Tektronix and ReGIS
graphics, printing, and controls that would let programs reach the window
system or your files), and the modern protocols on top; see
[protocols and compatibility](docs/protocols.md).

A native Windows backend runs shells in a ConPTY and draws the window with
the software renderer (Vulkan only when `renderer = "gpu"` is set), with the
POSIX path unchanged. See [Windows](docs/windows.md). Windows users can also
run the Linux build inside WSL2, with WSLg to show its window.

## Features

| | |
|---|---|
| **Rendering** | On Linux and FreeBSD, whole frames are drawn on the GPU through our own Vulkan bindings: text, chrome, images and wallpaper. Our software renderer is the fallback and an opt-in (`renderer = "software"`). On macOS, our own Metal renderer draws the same frames, with software as the fallback and an opt-in (`renderer = "software"`). |
| **Speed** | A background PTY reader with backpressure, a SIMD tokenizer, an O(columns) row grid with 16-byte cells, redraws paced to the display, and synchronized updates that cost one screen copy. |
| **Text** | 16, 256 and truecolor (semicolon and colon forms), bold, italic, styled and colored underlines, DEC line drawing, wide characters, combining marks, and color emoji with ZWJ sequences, flags and skin tones. |
| **Fonts** | Any installed family or font file, with the bundled DejaVu Sans Mono for Powerline, Nerd Font symbols and a system fallback for missing glyphs. |
| **Images** | Sixel and the kitty graphics protocol, including animation and Unicode placeholders, within explicit memory limits. |
| **Window style** | [Harpia](docs/screenshots/harpia/), steel lit from above, or [Minimal](docs/screenshots/minimal/) under Settings → Layout. |
| **Tabs** | Independent shells with activity and bell indicators, renaming, a command palette, and restore of up to 12 tabs and their directories. |
| **Shell integration** | OSC 133 and OSC 7, loaded automatically for zsh, fish and bash: prompt jumps, copy the last command's output, and a notice when a long command finishes. |
| **Input** | The kitty keyboard protocol, SGR mouse reporting, bracketed paste, drag and rectangle selection, double-click word and triple-click row selection, and the system clipboard. |
| **Links** | Modifier-click opens HTTP(S), OSC 8 and `file://` links; executables and launchers are copied, never opened. |
| **Search** | Scrollback search with highlighted matches and next/previous navigation. |
| **Look** | 36 built-in themes, [a page to make your own](docs/screenshots/theme-page/), PNG/JPEG/WebP wallpapers, padding, compact or vertical tabs, and window opacity: the whole window on macOS, the background and wallpaper behind opaque text on Linux and the BSDs, with optional blur of what shows through. |
| **Isolation** | On Linux, each tab's shell runs in its own cgroup with a memory cap, so a runaway program cannot starve the terminal or the other tabs. |

## Install

<details>
<summary><b>macOS</b> (Homebrew)</summary>

```sh
brew tap apexsur/arara https://github.com/apexsur/arara.git
brew install apexsur/arara/arara
```

That builds the `ara` command. Then put the app into `~/Applications`, and
drag it from there to the Dock if you like:

```sh
ara --install-app
```

`brew upgrade` is all it takes to update: the app takes the new version over
the next time you open it, in the same place, so it stays in the Dock.

Put Homebrew's `shellenv` in `~/.zprofile` so shells launched from the app
find your tools; see [macOS app bundle](docs/configuration.md#macos-app-bundle).

</details>

<details>
<summary><b>Debian and Ubuntu</b> (APT)</summary>

Packages for Debian 12 or newer, on x86-64 and on 64-bit and 32-bit ARM, are
in the [apexsur package feed](https://apexsur.github.io/packages/). Its page
has the commands to add it. Then:

```sh
sudo apt install arara
```

The package includes the desktop launcher, icons and terminfo entry.

If you had it under its old name, see
[upgrading from before the rename](docs/configuration.md#upgrading-the-debian-package).

Without the feed, take the `.deb` for your processor from the
[releases page](https://github.com/apexsur/arara/releases):

```sh
sudo apt install ./arara_*-1_arm64.deb
```

The `armhf` one is for 32-bit ARM: ARMv7 with VFPv3, NEON not needed.

</details>

<details>
<summary><b>Fedora</b> (RPM)</summary>

Each [release](https://github.com/apexsur/arara/releases)
carries an RPM package for 64-bit Fedora and related distributions, with the
same profile-guided build, launcher, icons and terminfo entry. To get updates
too, add the [apexsur package feed](https://apexsur.github.io/packages/), whose
page has the commands. Then:

```sh
sudo dnf install arara
```

</details>

<details>
<summary><b>Arch Linux</b> (PKGBUILD)</summary>

The PKGBUILD builds the latest release from source with the nightly
toolchain the release pins, which it installs inside the build directory:

```sh
curl -LO https://raw.githubusercontent.com/apexsur/arara/main/packaging/arch/PKGBUILD
makepkg -si
```

</details>

<details>
<summary><b>NixOS and Nix</b> (flake)</summary>

The flake builds for x86-64 and arm64 Linux with the nightly toolchain the
repository pins, and ships what the releases ship: fat LTO, profile-guided
optimization trained on the benchmark corpus, and BOLT. That means three
builds and two training runs, so expect it to take a while; the plain LTO
build is `.#arara-plain`.

```sh
nix run github:apexsur/arara
nix profile install github:apexsur/arara
```

On NixOS, add the flake as an input and the package to the system, so the
terminfo entry lands in `/etc/terminfo`, where root, `sudo` and Arara
itself find it:

```nix
# flake.nix
inputs.arara.url = "github:apexsur/arara";

# configuration.nix
environment.systemPackages = [ inputs.arara.packages.${pkgs.system}.default ];
```

`overlays.default` adds `pkgs.arara` instead. Installed only in a user
profile, Arara does not see its terminfo entry and gives shells
`TERM=xterm-256color`. `nix develop` opens a shell with the toolchain,
clippy, rust-analyzer and the tools the checks run.

</details>

<details>
<summary><b>Linux and FreeBSD</b> from source, system-wide</summary>

```sh
rustup component add llvm-tools   # once
make install
make uninstall
```

If you had it as Poopterm, `make migrate` removes what that left behind.

`make install` makes the best build your system can have and says which
before it starts:

| System | Build |
|---|---|
| Linux on x86-64 | LTO and PGO, laid out by BOLT if `llvm-bolt` is installed |
| Linux on arm64, FreeBSD, macOS | LTO and PGO |

Run it as yourself, without `sudo`: it builds as you, then asks for root
(sudo or doas) only to copy the binary to `/usr/local/bin`, the desktop
entry and icons to `/usr/local/share`, and the terminfo entry to
`/usr/local/share/terminfo`, so every user, desktop and `sudo` finds them.
`PREFIX` and `DESTDIR` are honored. The binary is built for your CPU alone;
`TUNE=portable` makes one that runs on others too, as releases and packages
(`DESTDIR`) do. It needs Python 3.10 and takes minutes; `scripts/install.sh` installs
a plain release build sooner and needs neither.

</details>

Release packages carry a signed build provenance attestation, which proves
that the release workflow built them from the tagged commit:

```sh
gh attestation verify arara_<version>-1_amd64.deb --repo apexsur/arara
```

## Linux phones and tablets

On postmarketOS, Mobian, Droidian and other mobile Linux systems (Phosh,
Plasma Mobile, Sxmo, on Wayland), the same build that runs on a desktop
switches to a phone UI when the screen is phone-sized or touched without a
mouse: tap the terminal to raise the on-screen keyboard (squeekboard or
Maliit), and use the key bar above it for Esc, Ctrl, Tab and the arrows.
A finger dragging scrolls, and a tap clicks. `touch_ui = "on"` or `"off"`
in the [config file](docs/configuration.md#config-file) forces it either way.
On Debian-based systems (Mobian, Droidian) install the arm64 or armhf `.deb` from the
[releases page](https://github.com/apexsur/arara/releases);
elsewhere, build it from source on the device or cross-compile for `aarch64`.

## iPhone and iPad

iOS lets an app run no other program, so on an iPhone or iPad Arara
brings its own: a built-in shell, `ararash`, runs about 140 command-line
programs compiled into the app as libraries, one at a time, with pipes,
redirects and `^C`. The same terminal draws them, with Metal.

| | |
|---|---|
| **Included** | Apple's open-source commands (`ls`, `grep`, `sed`, `awk`, `find`, `tar`, `less`, `diff`...), plus `vim`, `nano`, `git`, `curl`, `ssh`, `jq`, `sqlite3`, `lua`, `make`, `tcc` (a C compiler that runs programs in memory), `xz`, `zstd`, `zip`, `file`, `nnn`, `tree` and `fastfetch` |
| **More programs** | `pkg list`, then `pkg install NAME`. They come from this repository (`cmatrix`, `cpufetch`, `figlet`, `ncdu`...) and need JIT on a device: open Arara from [StikDebug](https://github.com/StikDebug/StikDebug), then run `jit enable` |
| **ssh in** | `sshd start` serves the device on port 2222 while Arara is open: `ssh -p 2222 mobile@<address it prints>` |
| **Files** | Home is the app's Documents folder, shown in the Files app |
| **iPad** | Several windows, Stage Manager, and a hardware keyboard |

There is no App Store build. Each [release](https://github.com/apexsur/arara/releases/latest) from 26.12.1 on
carries an unsigned `Arara-<version>.ipa`: download it on the iPhone or
iPad, or on a computer, and install it with
[AltStore](https://altstore.io) or [SideStore](https://sidestore.io), which
sign it with your own Apple ID (Sideloadly works too). With a free Apple ID
the signature lasts seven days, and AltStore or SideStore refresh it. To
check where a download came from:

```sh
gh attestation verify Arara-<version>.ipa --repo apexsur/arara
```

To build the IPA yourself on a Mac with Xcode:

```sh
ios/bundle-ipa.sh        # target/ios/Arara.ipa
```

It downloads the ported programs' sources into `target/ios-ports/` first,
from the pinned archives in `ios/ports/sources`, each checked by SHA-256;
[ios/packages/README.md](ios/packages/README.md) describes how to port
more. `ios/bundle-sim.sh` builds for the simulator. The design, and what
iOS allows, is in [docs/proposals/ios.md](docs/proposals/ios.md).

## Build from source

Arara needs **nightly Rust** for `portable_simd`; the included
`rust-toolchain.toml` pins a dated nightly, which rustup selects (and
`rustup toolchain install` installs) in the checkout.

```sh
make run                    # build for this host and launch
make                        # local macOS: automatically tune for this CPU
# binary: target/release/ara
```

`make install`, and on macOS every local `make` and PGO build, uses
`-Ctarget-cpu=native`, letting rustc select the host CPU's instruction set
and scheduling. Set `ARARA_PORTABLE=1` for a transferable build, or use
`cargo build --release` for the portable defaults. CI, staged packages and
cross builds stay portable; explicit CPU flags are respected. This tunes
source builds, including dependencies, without recompiling at app startup.

On x86-64, portable means **x86-64-v2**: SSE4.2 and POPCNT, which every
x86-64 CPU since about 2009 has (Nehalem, Bulldozer, Jaguar, Silvermont and
later), with an x86-64-v3 (AVX2) copy of the hot paths chosen at run time.
On an older CPU Arara says which features it lacks and exits. To build
for one anyway, pass your own level, which replaces it:
`RUSTFLAGS=-Ctarget-cpu=x86-64 cargo build --release`.

<details>
<summary>Build dependencies per platform</summary>

| Platform | Command |
|----------|---------|
| Debian, Ubuntu | `sudo apt install build-essential pkg-config libx11-dev libxkbcommon-dev libwayland-dev` |
| Fedora | `sudo dnf install gcc pkgconf-pkg-config libX11-devel libxkbcommon-devel wayland-devel` |
| Arch Linux | `sudo pacman -S base-devel libx11 libxkbcommon wayland` |
| macOS | `xcode-select --install` |
| FreeBSD | `pkg install rust pkgconf xorg libX11 libxkbcommon wayland` |

</details>

The released x86-64 and arm64 Linux packages are profile-guided builds, laid
out by BOLT on x86-64. `make pgo` trains on the
built-in benchmark (about 5% faster than a plain release build, 13% on
interactive output) and, with Xvfb and libXtst installed on Linux or FreeBSD,
in a real window on a hidden display. `make pgo-use` trains further on your
own sessions, `make bolt` adds BOLT on Linux (about 3% more), and
`make install` does all of it for your CPU and installs the result. They need Python
3.10 and `rustup component add llvm-tools rust-src` (`rust-src` lets Linux builds
compile Rust's standard library with the profile too; the rest works without
it). `make doctor` shows what is missing. On Windows, run
`python scripts/pgo.py dist`. See
[profile-guided optimization](docs/performance.md#profile-guided-optimization).

## Configuration

Open **Settings** with the menu button (☰) by the tabs, **Arara → Settings…**
in the macOS menu bar or its [shortcut](#keyboard-shortcuts), or edit
`~/.config/arara/config.toml` (`~/Library/Application Support/arara/config.toml`
on macOS). Settings edits the same file and keeps your comments and unknown
keys.

```toml
theme = "catppuccin-mocha"
font_family = "JetBrains Mono"
font_size = 14          # points, 10–32
scrollback_lines = 5000
padding = 4
```

Every key, the themes, fonts, environment variables, shell integration,
session restore and terminfo are described in
[configuration](docs/configuration.md).

## Keyboard shortcuts

| Action | macOS | Linux and FreeBSD |
|--------|-------|-------------------|
| New tab | Cmd+T | Ctrl+Shift+N |
| Close pane, or tab with its last | Cmd+W | Ctrl+Shift+W |
| Split pane right / down | Cmd+D / Cmd+Shift+D | Ctrl+Shift+D / Ctrl+Shift+E |
| Focus pane left, right, up, down | Cmd+Option+arrows | Ctrl+Alt+arrows |
| Next / previous pane | Cmd+] / Cmd+[ | Ctrl+Alt+] / Ctrl+Alt+[ |
| Next / previous tab | Cmd+Shift+] / Cmd+Shift+[ | Ctrl+Tab / Ctrl+Shift+Tab |
| Go to tab 1–9 | Cmd+1–9 | Ctrl+1–9 |
| Copy / paste | Cmd+C / Cmd+V | Ctrl+Shift+C / Ctrl+Shift+V |
| Search scrollback | Cmd+F | Ctrl+Shift+F |
| Quick select: copy a URL, path or hash by its label | Cmd+Shift+Space | Ctrl+Shift+Space |
| Previous / next prompt | Cmd+Up / Cmd+Down | Ctrl+Shift+Up / Ctrl+Shift+Down |
| Zoom in / out / reset | Cmd+= / Cmd+- / Cmd+0 | Ctrl+= / Ctrl+- / Ctrl+0 |
| Settings | Cmd+, | Ctrl+, |
| Summon Arara from any app | Your choice, in Settings → Shortcuts | – |
| Command palette | Cmd+Shift+P | Ctrl+Shift+P |
| Cycle themes | Cmd+Shift+T | Ctrl+Shift+T |
| Open link, copy path | Cmd-click | Ctrl-click |

Drop files or folders from Finder, Dolphin or GNOME Files into the terminal,
or copy them there and paste, to insert their full paths. Each path is quoted as a separate shell argument.
Press Enter when the command is ready.

In search, **Enter** and **Shift+Enter** move to the next and previous
match, and **Esc** closes it. Search is case-insensitive for ASCII and finds
up to 10,000 matches. Zoom (6 to 72 points) lasts for the session; Settings
keeps the saved size. Prompt jumps need
[shell integration](docs/configuration.md#shell-integration). The mouse
wheel scrolls back unless the running program has enabled mouse reporting;
hold **Alt** while dragging to select a rectangle.

A tab splits into two panes side by side or stacked, and one of two side
by side splits again into one big pane beside two stacked ones. Each pane
runs its own shell; clicking a pane focuses it, and closing one gives its
room to the panes beside it.

Change bindings in **Settings → Shortcuts**, **Settings → Clipboard**
(including the Settings shortcut), and for panes in
**Settings → Panes** (click a binding and press a new chord), or with the
`shortcut_*` keys described in [configuration](docs/configuration.md#shortcuts).
On Linux, the clipboard needs `wl-clipboard` on Wayland or `xclip`/`xsel` on
X11.

## Protocols

Arara implements each sequence as its specification defines it, queries
and replies included, and ignores unknown ones silently. Highlights:
synchronized output (`?2026`), OSC 133 semantic prompts, OSC 7 working
directories, OSC 8 hyperlinks, OSC 52 clipboard writes (reads are refused),
the kitty keyboard protocol, styled underlines, Sixel and the kitty graphics
protocol. Details and limits are in [protocols](docs/protocols.md).

## Accessibility

[`ACCESSIBILITY.md`](ACCESSIBILITY.md) describes what works today (keyboard
shortcuts for every action, font sizes up to 32 points (72 with zoom), custom
high-contrast colors, no blinking), the known gaps such as screen reader
support, and how to report an accessibility problem.

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Development is test-driven. Start with [`AGENTS.md`](AGENTS.md) (for humans
and AI coding agents alike), then read about the
[architecture](docs/architecture.md), [testing](docs/testing.md),
[performance](docs/performance.md) and [unsafe code](docs/unsafe.md). CI
checks Linux, macOS and a real FreeBSD VM.

Questions and ideas are welcome [on Fluxer](https://fluxer.gg/WEYbeUX0), where we chat.
Want to help? Read [CONTRIBUTING.md](CONTRIBUTING.md) and the
[Code of Conduct](CODE_OF_CONDUCT.md). Report security problems privately as
described in [SECURITY.md](SECURITY.md), never in a public issue.

Releases are numbered `YY.M.PATCH` with a random codename per month. CI
releases every green commit on `main`: it bumps the version, updates the
changelog and Homebrew formula, tags, and publishes the Debian and RPM
packages. Changes reach `main` only through squashed pull requests; see
[AGENTS.md](AGENTS.md#branches-pull-requests-and-commits).

## License

Arara is free software: you can redistribute it and/or modify it under the
terms of the [GNU Affero General Public License](LICENSE) as published by the
Free Software Foundation, either version 3 of the License, or (at your option)
any later version. It is distributed in the hope that it will be useful, but
WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or
FITNESS FOR A PARTICULAR PURPOSE. Earlier releases were published under the
MIT License.

Copyright © 2026 apexsur and contributors. Third-party palette notices
(Catppuccin, Nord, and Rosé Pine) are in
[THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES).

Arara bundles DejaVu Sans Mono for Powerline as `assets/font.ttf`, under
the Bitstream Vera license with public-domain changes; see the
[DejaVu font license](https://dejavu-fonts.github.io/License.html).
