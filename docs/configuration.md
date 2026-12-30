# Configuration

Everything Arara can be told: the config file and its keys, themes and
fonts, environment variables, shortcuts, shell integration, sessions and
terminfo. Settings (the menu button, ☰, by the tabs) edits the same file.

- [Config file](#config-file)
- [Themes](#themes)
- [Fonts](#fonts)
- [Layout and window](#layout-and-window)
- [Environment variables](#environment-variables)
- [Shortcuts](#shortcuts)
- [Command blocks](#command-blocks)
- [Shell integration](#shell-integration)
- [Working directories and session restore](#working-directories-and-session-restore)
- [Login shell](#login-shell)
- [macOS app bundle](#macos-app-bundle)
- [Terminfo](#terminfo)

## Themes

Arara includes Dark Mode, Light Mode, the official Nord palette, all three
Rosé Pine variants (Main, Moon, Dawn), all four Catppuccin flavors, Bark, AMOLED
Black, Dracula and its light Alucard, Gruvbox Dark and Light, Tokyo Night,
Solarized, One Dark, One Half Light, Kanagawa, Everforest Dark, Ayu, Sonokai (a
Monokai Pro-like palette), Night Owl and Light Owl, and signature Arara themes. A theme recolors the terminal itself: its 16 ANSI colors, default
foreground and background, and (where the theme publishes them) cursor and
selection. Switching themes recolors text already on screen and in scrollback;
colors a program set with OSC 4, 10–12, 17 or 19 stay on top of the new theme.
On light themes, bright colors 8–15 are darkened only as far as needed to read.

Name a theme in `config.toml` with `theme = "…"`. The community themes are
named `tokyo-night`, `tokyo-night-storm`, `tokyo-night-light`,
`solarized-dark` (or `solarized`), `solarized-light`, `one-dark`,
`one-half-light` (or `one-light`), `kanagawa-wave` (or `kanagawa`),
`kanagawa-dragon`, `kanagawa-lotus`, `everforest-dark` (or `everforest`), `ayu-dark` (or `ayu`), `ayu-mirage`, `ayu-light`,
`sonokai`, `night-owl` and `light-owl` (or `night-owl-light`). Where a
published text color is too faint for tabs, buttons and popovers to stay at
WCAG AA, a stronger color of the same palette draws the text: `base1` in
Solarized Dark, `base02` in Solarized Light `lotusInk2` in Kanagawa Lotus
and the opaque text color in Ayu Light.

To follow the desktop's light or dark appearance, name a theme for each:

```toml
theme_light = "catppuccin-latte"
theme_dark = "catppuccin-mocha"
```

The window switches as soon as the desktop does. While the desktop has not
said, or for an appearance without its own key, `theme` shows; and
`ARARA_THEME` wins over all three.

| Theme | Author | License | Source |
|-------|--------|---------|--------|
| Nord | Arctic Ice Studio & Sven Greb | MIT | nordtheme.com |
| Rosé Pine, Moon, Dawn | Rosé Pine | MIT | rosepinetheme.com |
| Catppuccin (all flavors) | Catppuccin | MIT | catppuccin.com |
| Dracula, Alucard | Zeno Rocha and Dracula Theme | MIT | draculatheme.com |
| Gruvbox Dark, Light | Pavel Pertsev | MIT | github.com/morhetz/gruvbox |
| Tokyo Night, Storm, Light | Enkia | MIT | github.com/enkia/tokyo-night-vscode-theme |
| Solarized Dark, Light | Ethan Schoonover | MIT | github.com/altercation/solarized |
| One Dark | Joshua Dick | MIT | github.com/joshdick/onedark.vim |
| One Half Light | Son A. Pham | MIT | github.com/sonph/onehalf |
| Kanagawa Wave, Dragon, Lotus | Tommaso Laurenzi | MIT | github.com/rebelot/kanagawa.nvim |
| Everforest Dark | sainnhe | MIT | github.com/sainnhe/everforest |
| Ayu Dark, Mirage, Light | Konstantin Pschera & Ike Kurghinyan | MIT | github.com/ayu-theme/vscode-ayu |
| Sonokai | sainnhe | MIT | github.com/sainnhe/sonokai |
| Night Owl, Light Owl | Sarah Drasner | MIT | github.com/sdras/night-owl-vscode-theme |
| Bark | after Chris Kempson's base16 | MIT | github.com/chriskempson/base16 |
| Dark/Light Mode, AMOLED Black, Arara | Arara contributors | AGPL-3.0-or-later | this repository |

Settings shows the picked theme's credit under the picker. Choose a theme in **Settings** or press
**Cmd+Shift+T** on macOS or **Ctrl+Shift+T** elsewhere to cycle through them. The selection is saved to a config file
and restored on the next launch. AMOLED Black uses a pure black background with
warm gold accents.

## Config file

The default config path is `~/Library/Application Support/arara/config.toml`
on macOS and `~/.config/arara/config.toml` on Linux and FreeBSD (or
`$XDG_CONFIG_HOME/arara/config.toml` when `XDG_CONFIG_HOME` is set). Open
tabs are kept in `$XDG_STATE_HOME/arara` and generated files in
`$XDG_DATA_HOME/arara`. Directories [from before the
rename](#from-poopterm-to-arara) are renamed. Create
the file or open **Settings** from the menu button (☰) by the tabs. Settings
opens in a separate window with a theme picker, wallpaper chooser and strength
control, font-size and scrollback controls, session restore, tab visibility and
orientation, compact tabs, tab-button visibility, and a bottom-bar toggle.
Compact mode gives the active horizontal tab more space while shrinking inactive
tabs. In vertical mode it collapses the sidebar into a narrow icon rail. Click
**Save** to apply the preferences:

```toml
theme = "catppuccin-mocha"
font_size = 18          # Points, 10–32; fractions such as 13.5 work
scrollback_lines = 5000 # 0–100000; 0 disables history
restore_sessions = true
opacity = 100           # main window opacity, 60–100 (macOS, Linux, BSDs)
blur = false            # blur what shows through a translucent window
show_tabs = true
vertical_tabs = false
compact_tabs = false
chrome_style = "harpia" # "harpia" or "minimal"
finish = "steel"        # Harpia's surfaces: "steel", "line", "soft" or "contrast"
blocks = false          # set each command and its output off as a block
show_new_tab_button = true
show_settings_button = true
show_bottom_bar = true
padding = 16            # Space around the grid in logical pixels, 0–32
reduce_motion = false   # Hold kitty graphics animations on their current frame
touch_ui = "auto"       # "auto", "on" or "off": the key bar and on-screen keyboard
screen_checksums = "off" # "off", "alternate" or "on": answer DECRQCRA (vttest, esctest); on by default in development builds
wallpaper = "/Users/you/Pictures/terminal.webp" # optional PNG, JPEG, or WebP
wallpaper_strength = 35 # 0–100; 0 hides the image, 100 shows it at full strength
shortcut_new_tab = "super+t"
shortcut_settings = "super+,"
shortcut_command_palette = "super+shift+p"
shortcut_cycle_theme = "super+shift+t"
shortcut_search = "super+f"
shortcut_close_tab = "super+w"
```

`renderer` accepts `auto` (the default), `gpu` and `software`. On Linux and
FreeBSD, `auto` and `gpu` draw the terminal grid with Vulkan on Wayland and Xlib
windows, while software paints the wallpaper, tabs and bars around it; elsewhere
all three draw in software for now
([#30](https://github.com/apexsur/arara/issues/30)). `auto`
leaves the window to software when the only Vulkan device is drawn by the CPU
(llvmpipe), which is slower than our software renderer; `gpu` uses it. Both fall
back to software, with a message on standard error, when no device suits the
window or the GPU fails while drawing. The `ARARA_RENDERER` environment variable, set to one
of the same three values, overrides `renderer` for one run without changing the
file; any other value is ignored.

The Vulkan renderer uses some optional extensions when the device offers them
and works as before without them. `ARARA_VULKAN_DISABLE` turns them off by
short name, comma-separated, or all of them with `all`, for a driver that offers
one but gets it wrong:

| Short name | Extension | What it does |
|---|---|---|
| `incremental_present` | `VK_KHR_incremental_present` | Tells the compositor which rows changed, so it redraws only those |
| `fifo_latest_ready` | `VK_KHR_present_mode_fifo_latest_ready`, or the older `VK_EXT_present_mode_fifo_latest_ready` | Where the window has no mailbox mode (NVIDIA under XWayland), shows the newest frame ready at each refresh instead of the oldest queued, so typing reaches the screen sooner |
| `memory_budget` | `VK_EXT_memory_budget` | Keeps the glyph atlas to half of the video memory still free, leaving room for other programs, instead of a fixed 256 MB cap |

`decorations` chooses who draws the title bar on Linux and FreeBSD Wayland:
`auto` (the default), `client` or `server`. With `auto`, Arara puts the
minimize, maximize and close buttons in its tab header, and lets the edges
resize the window, only where the compositor draws no title bar of its own
(GNOME) and the horizontal tab header is shown; elsewhere (sway, KDE, X11) the
desktop keeps decorating. `client` always draws them, `server` never does. The
buttons follow the desktop's `button-layout` read from the settings portal.
When the portal does not answer, plain GNOME gets a close button on the right,
and every other desktop minimize, maximize and close. The settings window does not change this key; edit the file.

`window_frame` makes the window a plain square. `normal` (the default) keeps
the platform's frame; `"none"` removes the title bar, the window buttons (the
macOS traffic lights, or the buttons Arara draws on Linux and FreeBSD) and
the rounded corners, leaving the terminal, with the tab bar along the top when
tabs are shown. The empty part of the tab bar still drags the window, and the
edges still resize it. On Linux and FreeBSD it overrides `decorations` and
applies as soon as Settings saves it; on macOS the window is created without a
frame, so the change takes effect at the next launch. Settings > Layout has a
"Square window (no title bar)" switch for it, and unknown values keep the frame.

`chrome_style` chooses how tabs, bars, popovers and Settings are drawn. Pick
Harpia or Minimal under **Settings → Layout → Chrome style**, then **Save**.
Both work with any theme, and an unknown value falls back to `harpia`. So do
`flat` and `bevel`, two older styles that are no longer offered.

- **Harpia** (the default) is steel under one light from above. The tab bar and
  the status bar are the terminal's own ground, so the window is one surface.
  The open tab is a plate with a lamp on it. What you can press is a plate too,
  what is on or selected is lit, and fields and switches are grooves. The status
  bar says what runs and how large it is at the left, and where at the right.
  Settings lays its rows on cards. The steel is worked out from the theme's own
  background and text, on light themes too.
- **[Minimal](screenshots/minimal/)** uses smaller toolbar text, an accent
  on the current tab, and a status bar that blends into the terminal. It
  keeps the directory, grid size, running commands, errors, and broadcast
  warnings visible. It omits the theme name and successful exit codes.
  The new tab button follows the tabs when they fit, leaving space to drag
  the window. Appearance shows the selected theme's eight standard ANSI
  colors before you save.

Saving other settings leaves `chrome_style` as you wrote it.

`finish` changes the surfaces Harpia draws, in every theme. Pick it under
**Settings → Layout → Finish**; Minimal has no finish.

- **Steel** (the default) is lit from above.
- **Line** is flat, with thin outlines and tighter corners.
- **Soft** is flat, with round corners and no outlines.
- **Contrast** is flat, with outlines that stand out at 3:1 or more.

With Harpia and Minimal, the command palette shows up to eight matches at a time.
Use the arrow keys, mouse wheel or trackpad to move through results.
Press Enter or click a row to run a command. The shortcut hints follow
your configured bindings.

`touch_ui` turns on the phone UI: tapping the terminal raises the on-screen
keyboard, and a key bar above it adds Esc, Ctrl (held for the next key), Tab,
the arrows, the command palette and a key that hides the keyboard. With
`auto` (the default) it is on when every output is phone-sized (under 600
logical pixels on its short side, in either orientation), or once a finger
touches the window while no mouse or touchpad has moved in it, so a tablet
gets it at the first touch and a laptop's touch screen keeps the desktop UI.
`on` and `off` force it either way. In the phone UI the window has no
minimum size and does not ask for one at launch, so the compositor's size
(Phosh, Plasma Mobile, Sxmo) holds, and the keyboard comes up at launch. On
Linux and FreeBSD the keyboard is raised through the input method (Wayland's
`text-input-v3`), which squeekboard and Maliit answer (as a terminal, so squeekboard shows its
terminal layout); the window allows it
only in the phone UI, and not while Settings is open. iOS always has the
phone UI and ignores the key. The settings window does not change it; edit
the file.

`screen_checksums` decides whether programs may ask for checksums of the
screen (DECRQCRA), which vttest and esctest use to check what was drawn.
Asked one cell at a time they read the screen back, to a remote host as
well, so release builds keep it `off`; `alternate` answers only on the
alternate screen, where a full-screen program draws, never on the shell's
own; `on` always answers. Development builds default to `on`. It applies
to tabs opened after the change.

### Your own theme

**[Settings → Theme](screenshots/theme-page/)** makes a theme of your own. Click
one of its 21 colors, then drag in the square and the strip under it, or type
or paste six hex digits. The arrow keys move between colors, and a few lines of
terminal show the result. **Start from** takes every color of a built-in theme;
the arrows beside it choose which. **Save** keeps the colors and turns the theme on.

They are kept in the config file, and apply only while `theme = "custom"`, so
you can try another theme and come back:

```toml
theme = "custom"
custom_background = "#0b0c0f"
custom_foreground = "#eceef2"
custom_cursor = "#bcd0e4"
custom_selection = "#566779"
custom_border = "#20242c"
custom_color0 = "#20242c" # and so on, to custom_color15
```

A color left out is the custom theme's own, below. Text on the selection is
the theme's text or background color, whichever is easier to read there.

### Theme names and custom colors

`theme` accepts `arara`, `arara-light`, `cocoa`, `darkmode`, `light-mode`,
`nord`, `rose-pine` (or the legacy `rosepine` alias), `rose-pine-moon`,
`rose-pine-dawn`, `catppuccin-latte`, `catppuccin-frappe`,
`catppuccin-macchiato`, `catppuccin-mocha`, `bark`, `amoled-black`, `dracula`,
`alucard` (or `dracula-light`), `gruvbox-dark` (or `gruvbox`), `gruvbox-light`,
or `custom`. `color8` to `color15`
set the bright colors. The custom theme starts from the Arara
palette and accepts optional six-digit RGB overrides. Color keys can also
override a built-in theme; AMOLED Black keeps its pure black background. The older `macos-dark` and
`macos-light` values remain accepted for existing configs.

```toml
theme = "custom"
foreground = "#E8D5B0"
background = "#24170B"
border = "#7A4E1F"
color0 = "#1E1409"
color1 = "#D9534F"
color2 = "#8BC34A"
color3 = "#E0B040"
color4 = "#5C9BD6"
color5 = "#B06AC8"
color6 = "#4FB6B0"
color7 = "#E8D5B0"
font_family = "JetBrains Mono"
font_weight = 400       # Regular cut; Settings lists the weights the family has
```

## Fonts

`font_family` picks an installed font by family name (any case). Arara keeps
a database of installed fonts in `~/.cache/arara/fonts.db` (under
`$XDG_CACHE_HOME`), checks it against the font directories' modification times
at startup, and reads only new or changed fonts when they differ.
It scans `fonts` in each XDG data directory, `~/.fonts`, and the directories
fontconfig's configuration names (`/etc/fonts/fonts.conf` or `FONTCONFIG_FILE`,
with the files it includes), so fonts installed only there, as on NixOS, are
found too.
`font_weight` picks the regular weight from the cuts the family has, using
CSS font weights (`400` is regular, `700` bold). The Settings Fonts page lists
only real upright cuts and previews them; a family without the number uses its
nearest weight. Bold text uses the next heavier cut, or is synthesized when the
chosen weight is already the heaviest.
`font_features` chooses the OpenType features used to shape terminal text.
The default is `"ccmp,rlig,liga,calt"`, which keeps composition and the
ligature features fonts expect. Add coding features such as `zero`, `ss01` or
`cv01`, or remove `calt` to turn ligatures off:

```toml
font_features = "ccmp,rlig,liga,calt,zero,ss01"
# The array form is accepted too:
# font_features = ["ccmp", "rlig", "liga", "calt", "zero", "ss01"]
```

Tags are four ASCII letters or digits and are case-insensitive. Features
that substitute a single character are applied per cell; the rest shape
ordinary runs. A feature the font does not have is harmless.

`font_path` or the `ARARA_FONT` environment variable selects a font file
instead, and takes precedence over `font_family`; `ARARA_FONT` takes
precedence over `font_path`. Glyphs missing from a custom font fall back to the
bundled DejaVu Sans Mono for Powerline font. Emoji draw in color from an installed color font: bitmaps (CBDT, such as Noto Color Emoji; sbix, such as Apple Color Emoji) or layered COLR version 0 outlines (such as Twemoji Mozilla), including ZWJ sequences, keycaps, flags and skin tones; COLR version 1 and SVG glyphs are not read yet. For complete htop or other Nerd
Font icon coverage, choose a Nerd Font Mono family or file. Use a monospaced
font for predictable cell alignment.

Tabs, the status bar, search, the command palette and Settings are drawn in a
proportional UI font: `ui_font_family` when it is installed, otherwise the
first installed of Inter, Adwaita Sans, Cantarell, Noto Sans, Roboto, Ubuntu,
DejaVu Sans and Liberation Sans (SF Pro Text, SF Pro, Helvetica Neue,
Helvetica and Arial on macOS), and the bundled font when none is.

Arara also searches common system font directories for up to eight TTF
fonts with Nerd Font, Symbol, or Awesome in their filenames. Characters none
of those fonts have (CJK, math, rare scripts) are drawn from an installed font
that has them, found through the font cache and always the same one:
monospace before proportional, upright regular weights first, then smaller
files.

## Layout and window

`padding` (also on the Settings Layout page) is the space around the grid: 16
pixels by default, 8 on a phone, and 0 to fill the window. Whatever the padding, the space left over where the
window is not a whole number of cells takes the colors of the cells at the
grid's edges, so full-screen programs' backgrounds reach the window edge.
Settings changes apply immediately after saving; session restore takes effect on
the next launch. Reducing scrollback discards the oldest lines. Invalid numbers
fall back to defaults or are clamped to supported limits. Other config keys and
comments are preserved when Settings saves. Toolbar text keeps its own size.

Use the **Window opacity** controls in Settings and save to make the main
window translucent; the separate Settings window stays opaque. The default is
100%.

- On macOS, the entire terminal window fades, text included.
- On Linux and the BSDs, only the background and the wallpaper are drawn at
  that opacity; text, images, the tab and status bars' controls and the
  window's border stay opaque. The window is made transparent from the
  start, so changes apply as soon as Settings saves. It takes a compositor
  that shows windows' alpha (any Wayland compositor; on X11, a compositing
  window manager such as KWin, Mutter or picom). The GPU renderer needs the
  surface to offer pre-multiplied alpha, as Mesa's and NVIDIA's drivers do;
  the software renderer shows it through its own Wayland presenter, which
  sends ARGB8888 buffers. Without either, as under X11 with the software
  renderer, the window stays opaque.

The **Blur** switch beside the opacity stepper (`blur = true`) blurs what is
behind a translucent window, where the system can. At 100% opacity nothing is
asked of it. How strong the blur is, the system or compositor decides.

- On macOS, through the window server's background blur, which has no public
  API (the call apps such as terminals commonly use). To show it, the
  window's content is faded over a clear backing rather than the whole
  window, which looks the same apart from the blur.
- On Wayland, through `ext-background-effect-v1` where the compositor offers
  it and says it can blur, else through KDE's `org_kde_kwin_blur`.
  Compositors with neither show the window unblurred.
- On X11, through the `_KDE_NET_WM_BLUR_BEHIND_REGION` window property, which
  KWin and some other compositing window managers read.
- On Linux and the BSDs the window must also show its alpha, as above.

On Linux and FreeBSD, windows carry the Wayland app id and X11 class
`arara`, which matches `arara.desktop`. Start Arara with
`--app-id NAME` to give one instance its own id, so compositor rules can
single it out, for example a floating dropdown terminal on sway:

```sh
# ~/.config/sway/config
for_window [app_id="dropdown"] floating enable, resize set 1200 600
bindsym $mod+grave exec ara --app-id dropdown
```

The name is 1 to 255 letters, digits, dots, underscores and dashes. Windows
opened with another id no longer match `arara.desktop`, so docks may show a
generic icon for them.

## Environment variables

Set `ARARA_CONFIG` to use a config file at another path. `ARARA_THEME`
can override the saved setting for a single launch, for example:

```sh
ARARA_THEME=catppuccin-mocha cargo run --release
```

```sh
ARARA_THEME=catppuccin-latte ara
```

## Shortcuts

The `shortcut_new_tab`, `shortcut_command_palette`, `shortcut_cycle_theme`,
`shortcut_search`, `shortcut_close_tab`, `shortcut_previous_prompt`,
`shortcut_next_prompt`, `shortcut_zoom_in`, `shortcut_zoom_out`, and
`shortcut_zoom_reset` config keys accept `ctrl`, `shift`, `alt`, and `super`
plus a character key or one of `up`, `down`, `left`, `right`, `pageup`,
`pagedown`, `home`, `end`, `tab`, `enter`, `space`, or `plus`. Defaults use the platform's common
shortcuts listed in the [README](../README.md#keyboard-shortcuts): **Cmd+T** / **Ctrl+Shift+N** opens a tab, **Cmd+Shift+P** / **Ctrl+Shift+P**
opens the command palette, **Cmd+Shift+T** / **Ctrl+Shift+T** cycles themes, **Cmd+F** /
**Ctrl+Shift+F** searches, **Cmd+W** / **Ctrl+Shift+W** closes a tab, and
**Cmd+Up/Down** / **Ctrl+Shift+Up/Down** jumps between prompts, and **Cmd** /
**Ctrl** with **=**, **-** or **0** zooms. The sample values
above are for macOS. Selecting tabs 1 to 9 with **Cmd** / **Ctrl** and a
digit is a fixed binding.

**Cmd+,** on macOS or **Ctrl+,** elsewhere opens Settings or focuses its
existing window. Change `shortcut_settings` on the Clipboard page. On macOS
**Arara → Settings…** in the menu bar opens it too, whatever the chord is and
with the menu button hidden.
A chord the config gives to one action is taken from any other action it is the
default of, which then has none until you bind it.

Copy, paste and tab cycling have their own keys, also on the **Settings →
Clipboard** page: `shortcut_copy` and `shortcut_paste` (**Cmd+C** and
**Cmd+V** / **Ctrl+Shift+C** and **Ctrl+Shift+V**), and
`shortcut_next_tab` and `shortcut_previous_tab` (**Cmd+Shift+]** and
**Cmd+Shift+[** on macOS, written `super+shift+}` and `super+shift+{` since
Shift makes the brackets braces; **Ctrl+Tab** and **Ctrl+Shift+Tab** elsewhere).
To use Ctrl+Tab on macOS, record it on that page. Paste works in the search bar too. A
chord bound to one of them no longer reaches the program, and the old one
does again: `shortcut_paste = "shift+insert"` frees **Ctrl+Shift+V**.

`shortcut_quick_select` (**Cmd+Shift+Space** / **Ctrl+Shift+Space**) labels the URLs,
paths, commit hashes and IPv4 addresses on the focused pane's screen with
one or two letters, those nearest the bottom first and the same text with
the same label. Typing a label copies its text; ending it with a capital
opens it as a modifier-click on a link does (hashes and addresses are
copied). **Backspace** takes back a letter and **Esc** leaves.

Split panes have their own keys, also on the **Settings → Panes** page:
`shortcut_split_right` (**Cmd+D** / **Ctrl+Shift+D**),
`shortcut_split_down` (**Cmd+Shift+D** / **Ctrl+Shift+E**),
`shortcut_focus_pane_left`, `shortcut_focus_pane_right`,
`shortcut_focus_pane_up` and `shortcut_focus_pane_down` (**Cmd+Option** /
**Ctrl+Alt** with an arrow), and `shortcut_next_pane` and
`shortcut_previous_pane` (**Cmd+]** and **Cmd+[** / **Ctrl+Alt+]** and
**Ctrl+Alt+[**). `shortcut_close_tab` closes the focused pane, and the tab
with its last pane.

On macOS every default uses **Cmd**. Older versions saved the **Ctrl** defaults
into the file, so a chord there that is just an action's old **Ctrl** default
now means its **Cmd** one. Chords of your own stay. Saving in Settings adds
`shortcut_defaults = 2`, after which every chord is taken as written; add that
line yourself to write an old default by hand. **Ctrl** with a letter goes to
the program in the terminal, as always.

`shortcut_summon` (macOS) brings Arara in front from any app, and hides it
again if it is in front already. It has no chord until you record one on
**Settings → Shortcuts → Summon Arara**: click it and press the chord, or
**Backspace** to have none. In the file: `shortcut_summon = "alt+space"`.
Arara has to be running, so with a chord set, closing its window only puts it
away: what runs in its tabs goes on, and closing the last tab leaves a new one
to be summoned. **Cmd+Q** quits. If another app has the chord, Settings says
so. The chord needs no extra permission from macOS.

Pasting files copied in Finder, Dolphin or GNOME Files inserts their full
paths, each quoted as a shell argument, just as dropping them does. In the
search bar, a paste is always text.

On Linux, clipboard shortcuts need a clipboard command-line tool: `wl-clipboard`
for Wayland (`wl-copy` and `wl-paste`), or `xclip`/`xsel` for X11. Pasting
files needs `wl-paste` or `xclip`; `xsel` only reads text.

## Command blocks

`blocks = true`, or **Settings → Layout → Command blocks**, sets every command
and its output off from the next. It is off by default and needs
[shell integration](#shell-integration).

- A line goes above each prompt, and a rail beside each command: red when it
  failed, in the accent color while it runs, quiet otherwise.
- At the right end of the command's line stand its exit code, if it failed, and
  how long it took. **Copy output** copies what it printed. **Use again** puts
  the command back at the prompt without running it, so you can read it first;
  a command line with control characters in it is not offered. Words that would
  touch the command are left out.
- Marks at the window's right edge show where commands are in the whole history.
- Tabs along the top get a second line with the shell's directory, and a dot for
  how its last command went.

Full-screen programs and tabs split into panes show no blocks. Rails need a
`padding` of 8 or more.

## Shell integration

Arara's hooks report command start/exit and the current working directory.
They power prompt jumps, "Copy last command output", and a tab marker (plus a window attention request) when a
command of 10 s or more finishes while you are not looking.

**zsh, fish, bash and nushell load them automatically**, without editing your
startup files (zsh through a temporary `ZDOTDIR` that then restores yours, fish
and nushell through `XDG_DATA_DIRS`, bash through `--rcfile`). Bash's loader reads `/etc/profile`
and the first available login profile before installing hooks, or `.bashrc`
when no login profile exists. Bash ignores `--rcfile` with `-l`, so this shell
is interactive but does not set bash's `login_shell` flag. Set `shell_integration = "off"` in `config.toml` to disable
this. The hooks also make `ssh` connect with `TERM=xterm-256color`, since
remote hosts rarely have Arara's terminfo entry; set
`ARARA_SSH_KEEP_TERM=1` to keep it. fish 4 marks its prompts itself
(its `mark-prompt` feature), so there the fish hook only reports the
directory.

Nushell marks prompts and commands and reports the directory itself (as
`$env.config.shell_integration` sets, on by default), so its hook only adds
the command line, with OSC 633 E. It loads from nushell's vendor autoload
directories, after `config.nu` (a nushell with `$nu.vendor-autoload-dirs`;
older ones need it added by hand, as below). Instead of wrapping `ssh`, which
would replace an `ssh` command you define in `config.nu`, it sets
`TERM=xterm-256color` while a command line that runs `ssh` runs, and restores it
at the next prompt; nothing else, `SSH_AUTH_SOCK` included, changes.

At a PowerShell prompt, Arara loads the hooks itself with
`-NoExit -Command`, after the user's profile, so nothing needs editing there;
`cmd.exe` has no hook mechanism and is started bare. To install the hooks by
hand, review the output and append it to the startup file for the shell you
use:

```sh
ara --print-shell-integration zsh >> ~/.zshrc
ara --print-shell-integration bash >> ~/.bashrc
ara --print-shell-integration fish >> ~/.config/fish/config.fish
ara --print-shell-integration nu | save --append $nu.config-path
ara --print-shell-integration powershell | Add-Content $PROFILE
```

Use only the command matching your shell. Restart the shell after adding it.
Remove the generated block between the `arara shell integration` comments to
disable the hooks. Without them, Arara still launches the
shell and tracks OSC 7/133 markers emitted by other integrations.

## Working directories and session restore

New tabs inherit the active shell's directory. macOS and Linux discover the
shell directory when opening a tab or closing the window. Shells can also report
it using OSC 7. On BSD, install the optional shell hooks above to report
directory changes. A directory reported from another host, such as a shell over
ssh, is not used for new tabs; the status bar names that host instead.
Close the window to save its tabs; reopening starts fresh login shells in the
saved directories. Running programs and terminal output are not restored.
Closing a tab removes it from the saved list, including the last tab.
When a program other than the shell has the terminal (an editor, a build,
`top`), closing its pane or tab asks first, naming the program: **Enter**, or
the close shortcut again, closes it and ends the program, and **Esc** keeps it.
A shell waiting at its prompt closes at once.
State is stored in `sessions.txt` in the state directory (`$XDG_STATE_HOME/arara`,
or `~/Library/Application Support/arara` on macOS), with a limit of 12
restored tabs. Missing directories fall back to the home directory.

A dot marks unseen background output; `!` marks a terminal bell. Switching to a
tab clears its indicator.

## Login shell

Arara launches the shell from `$SHELL` (falling back to `/bin/sh`) as a login
shell on macOS, Linux, and BSD. For zsh, this loads both `~/.zprofile` and
`~/.zshrc`.

## macOS app bundle

`ara --install-app` copies `Arara.app` from Homebrew to `~/Applications`. The
copy checks Homebrew's version when it starts and replaces itself if that has
changed. If you linked the app there before, or its Dock icon is a question
mark, run the command once, remove the old icon and drag the app to the Dock.
To uninstall, delete the app as well as running `brew uninstall arara`.

Put Homebrew's `shellenv` setup in `~/.zprofile` so GUI-launched shells inherit
its PATH. For Apple Silicon:

```sh
eval "$(/opt/homebrew/bin/brew shellenv)"
```

For Intel Macs, use `/usr/local/bin/brew` instead. Commands such as `hyfetch`
must be installed and available on the PATH in that login shell.

## Terminfo

Shells run with `TERM=xterm-arara`, an entry that advertises only what
Arara supports (truecolor, styled underlines, synchronized output, focus
events, …), when it is installed system-wide; otherwise they get
`TERM=xterm-256color`. A per-user copy (`~/.terminfo`) is not used, because
`sudo` cannot see it and programs such as `sudo dmesg` would lose their
colors. `make install` installs the entry system-wide, or run
`ara --print-terminfo | sudo tic -x -`.

There are two entries under the same name. The full one advertises every
capability Arara implements and needs ncurses 6.1 or later (Linux, the
BSDs, Homebrew's ncurses). macOS's own `/usr/bin/tic` is ncurses 6.0, which
refuses compiled entries over 4096 bytes ("error writing"); it gets the
small entry, `ara --print-terminfo small`, which leaves out the
standard margin capabilities, Ctrl+Alt keys, reply patterns and the Sixel
and styled-underline flags. `make install` tries the full entry and falls
back to the small one by itself. Set `term = "xterm-256color"`
(or any name) in `config.toml` to override.

## From Poopterm to Arara

Arara was called Poopterm until December 2026. What you set up under the old
name keeps working:

- **Files.** A `poopterm` directory for the configuration, data, state or
  cache is renamed to `arara` the first time Arara starts, with everything in
  it, and paths into it in `config.toml` are changed to match. If there is an
  `arara` directory already, that one is used and the old one is left as it
  is. An older Poopterm no longer finds a renamed directory: to go back, close
  Arara and rename it, for example `mv ~/.config/arara ~/.config/poopterm`.
- **What `make install` put on the system.** The old command, menu entry,
  icons and terminfo entry stay until you run `make migrate`; see
  [below](#removing-what-is-left).
- **Variables.** `POOPTERM_CONFIG`, `POOPTERM_THEME` and the others are read
  where the `ARARA_` one is not set. Each prints one warning, with its new name.
- **Theme.** `theme = "poop"` is gone. A configuration that still says it opens
  in the default, steel. The browns it had are `theme = "cocoa"`.
- **Shell hooks.** A block you added to a startup file before the rename may
  stay. It and the new hooks notice each other, so prompts are marked once.

These changed, and may need you:

- **The command is `ara`.** The name `arara` was taken by a tool for TeX.
- **Window rules and pinned icons.** The Wayland app id and X11 class are
  `arara`, so rules for `poopterm` no longer match, and a pinned launcher has
  to be pinned again. Change the rules, or start Arara with
  `ara --app-id poopterm`.
- **`TERM` is `xterm-arara`.** The packages' terminfo entry has both names;
  `make install` keeps the old one where it is already. A remote host that has only `xterm-poopterm` matters if you set
  `ARARA_SSH_KEEP_TERM=1`: install the entry there again, or put
  `term = "xterm-poopterm"` in `config.toml`.

### Removing what is left

If you installed Poopterm with `make install`, install Arara the same way and
then run, in Arara:

```sh
make migrate
```

It removes the old command, menu entry, icons and terminfo entries, from the
system and from your home directory, and lists them. It asks for root only if
one of them needs it. Files of a package are left to its package manager.

An old directory of yours beside an `arara` one goes only if there is nothing
in it, or if it is the cache; any other is named and kept. The terminfo entry
stays if `term` in your `config.toml` still names it. While a Poopterm is
running, nothing is removed.

### Upgrading the Debian package

`sudo apt upgrade` replaces the `poopterm` package with `arara`. `apt-get
upgrade` keeps the old one, because it never installs a package you did not
have; use `sudo apt-get dist-upgrade` instead.

If you added the package feed at its old address, which ended in
`/pooplabs-apt-repo/`, [remove that one](https://apexsur.github.io/packages/#moving).
It gets no more updates and is no longer part of this project.
