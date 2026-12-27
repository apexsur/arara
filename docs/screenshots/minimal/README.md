# Minimal desktop style

Open Settings with **⌘,** on macOS or **Ctrl+,** on Linux. In **Layout**,
select **Minimal** under **Chrome style** and click **Save**.
You can switch back to **Harpia** at any time. The older Flat and Bevel styles
are no longer offered; a config that names one opens in Harpia.

## Tab strip and status bar

The new tab button follows the last visible tab, leaving the rest of the
header available for dragging. A build in progress keeps its indicator.
The status bar shows the working directory and grid size at rest.

| Flat, no longer offered · macOS | Minimal · macOS |
| --- | --- |
| ![Flat tab strip and status bar](flat.png) | ![Minimal tabs in Tokyo Night](macos.png) |

| KDE Plasma | GNOME with the command palette open |
| --- | --- |
| ![Light theme with three window buttons](linux.png) | ![Eight commands and their Linux shortcuts](palette.png) |

## Settings

| Appearance | Layout |
| --- | --- |
| ![Previewing the Tokyo Night palette](appearance.png) | ![Choosing Minimal and saving it](settings.png) |

These previews use Arara's terminal parser, grid and UI renderer with a
sample session. The macOS traffic lights are drawn for the preview. Linux
uses the fallback button layouts for KDE and GNOME. Your desktop's button
settings take priority.

To match the dark preview, use these [configuration](../../configuration.md)
values. The style itself leaves your theme, padding and terminal font alone.

```toml
chrome_style = "minimal"
theme = "tokyo-night"
font_size = 15
padding = 18
show_bottom_bar = true
```

To regenerate these images from the repository root, run

```sh
ARARA_MOCKUP_DIR=docs/screenshots/minimal cargo test --lib -- --ignored desktop_preview
```
