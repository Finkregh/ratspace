# Configuration

Run `ratspace config` or press <kbd>c</kbd> on the launch screen. Pick a setting to preview it, then press <kbd>Ctrl</kbd>+<kbd>S</kbd> to save.

<div id="config-demo"></div>

To edit by hand, open `~/.config/ratspace/ratspace.toml` and run `ratspace reload`. If you set `XDG_CONFIG_HOME`, use `$XDG_CONFIG_HOME/ratspace/ratspace.toml`.

<details>
<summary>Download the default config</summary>

[View defaults](../../crates/ratspace/config/ratspace.toml) or create a config without overwriting an existing file.

```sh
config="${XDG_CONFIG_HOME:-$HOME/.config}/ratspace/ratspace.toml"
test -e "$config" || curl -fsSL --create-dirs --remove-on-error \
  https://ratspace.io/ratspace.toml -o "$config"
```

</details>

[Key bindings](#key-bindings) · [Status bar](#status-bar) · [Screen lock](#screen-lock) · [Wallpaper](#wallpaper)

## Key bindings

Hold <kbd>Super</kbd> and press a key below. To change the modifier, edit `leader` in each mode's bindings, starting with `[bindings.multiplexer]`.

### Panes and windows

| Key | Action |
| --- | --- |
| <kbd>N</kbd> or <kbd>Enter</kbd> | Open a terminal in the current tab. On the welcome screen, <kbd>Enter</kbd> alone works too. |
| <kbd>Ctrl</kbd> + <kbd>N</kbd> | Open a shell in the [focused remote pane's directory](remotes.md#import-into-your-current-desktop). Add <kbd>Shift</kbd> for the remote home directory. |
| <kbd>Q</kbd> or <kbd>Shift</kbd> + <kbd>Q</kbd> | Close the pane |
| <kbd>H</kbd> / <kbd>L</kbd> | Previous or next pane. In Space, cycle across tabs. |
| <kbd>←</kbd> <kbd>→</kbd> <kbd>↑</kbd> <kbd>↓</kbd> | Focus the pane in that direction. In Space, pan the view. |
| <kbd>M</kbd> / <kbd>R</kbd> | Move or resize with arrows. <kbd>Enter</kbd> finishes. |
| <kbd>Z</kbd> | Toggle fullscreen for the focused pane in either view |
| <kbd>Shift</kbd> + <kbd>Enter</kbd> | Switch between an app and its shell |
| <kbd>W</kbd> | Close the app |

### Tabs

| Key | Action |
| --- | --- |
| <kbd>P</kbd> | [Pin or unpin a pane across tabs](api.md#sticky-panes) |
| <kbd>T</kbd> / <kbd>X</kbd> | Open or close a tab |
| <kbd>1</kbd> to <kbd>9</kbd>, <kbd>0</kbd> | Switch to tabs 1 through 10 or create an empty tab |
| <kbd>Ctrl</kbd> + <kbd>1</kbd> to <kbd>9</kbd>, <kbd>0</kbd> | Switch to tabs 11 through 20 or create an empty tab |
| <kbd>Shift</kbd> + <kbd>1</kbd> to <kbd>9</kbd>, <kbd>0</kbd> | Move the pane to a tab and follow it |

New panes and tabs inherit the current directory. Add <kbd>Shift</kbd> to <kbd>Super</kbd>+<kbd>N</kbd> or <kbd>Super</kbd>+<kbd>T</kbd> to start in your home directory.

### Space

| Key | Action |
| --- | --- |
| <kbd>Space</kbd> | Toggle Space |
| <kbd>Ctrl</kbd> + <kbd>=</kbd> / <kbd>Ctrl</kbd> + <kbd>-</kbd> | Zoom in or out |
| <kbd>Ctrl</kbd> + <kbd>Home</kbd> | Reset the view to the focused pane |
| <kbd>Shift</kbd> + <kbd>C</kbd> | [Connect or disconnect panes](components.md#connect-panes) with the keyboard |
| <kbd>Shift</kbd> + <kbd>F</kbd> | Fit the connected workflow or restore the previous view |
| <kbd>O</kbd> | Arrange panes by tab and workflow, keeping their sizes and connections |
| <kbd>S</kbd> | [Draw a snapshot](snapshots.md) |

### Components and activity

| Key | Action |
| --- | --- |
| <kbd>C</kbd> | Open the [component picker](components.md#open-a-component) |
| <kbd>V</kbd> | Start or stop [dictation](components.md#voice) |
| <kbd>Y</kbd> | Open the [clipboard history](components.md#clipboard) |
| <kbd>.</kbd> | Open the [emoji picker](components.md#emoji-picker) |
| <kbd>I</kbd> | Cycle through work in progress, starting with the task shown in Spacebar. <kbd>Shift</kbd> + <kbd>A</kbd> returns. |
| <kbd>A</kbd> / <kbd>Shift</kbd> + <kbd>A</kbd> | [Jump to an alert](api.md#program-status) or return |

### System and sessions

| Key | Action |
| --- | --- |
| <kbd>Shift</kbd> + <kbd>W</kbd> | Toggle the Wi-Fi popup ([impala](https://github.com/pythops/impala)) |
| <kbd>Shift</kbd> + <kbd>B</kbd> | Toggle the Bluetooth popup ([bluetui](https://github.com/pythops/bluetui)) |
| <kbd>Shift</kbd> + <kbd>V</kbd> | Toggle the volume mixer popup ([wiremix](https://github.com/tsowell/wiremix)) |
| <kbd>Shift</kbd> + <kbd>L</kbd> | [Lock the screen](#screen-lock) |
| <kbd>Shift</kbd> + <kbd>S</kbd> | Lock Ratspace and suspend the local machine |
| <kbd>Shift</kbd> + <kbd>D</kbd> | Detach from your [session](sessions.md) |
| <kbd>Shift</kbd> + <kbd>R</kbd> | Reconnect the focused pane's [remote session](remotes.md)  |

### Terminal

| Key | Action |
| --- | --- |
| <kbd>=</kbd> / <kbd>-</kbd> | Increase or decrease the pane font size. Add <kbd>Shift</kbd> for all panes. |
| <kbd>E</kbd> | Open scrollback in your editor ([Zellij example](https://zellij.dev/news/edit-scrollback-compact/)) |
| <kbd>Home</kbd> | Reset the focused pane font size. Add <kbd>Shift</kbd> to reset all panes. |

In a terminal, use <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd> to copy and <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>V</kbd> to paste. Change these shortcuts under `[bindings.terminal]`. The focused terminal can also copy text using OSC 52, including over SSH. Clipboard reads are ignored.

Hover over an underlined link to highlight it. <kbd>Shift</kbd>+click to open it, or drag to select text. <kbd>Ctrl</kbd>+click also opens links and jumps to paths like `src/main.rs:42:7` in [Explorer](components.md#explorer).

<details id="vi-mode">
<summary>Vi mode shortcuts</summary>

Press <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Space</kbd> to navigate scrollback. Press <kbd>i</kbd> to return to the prompt.

| Key | Action |
| --- | --- |
| <kbd>h</kbd> <kbd>j</kbd> <kbd>k</kbd> <kbd>l</kbd> or arrow keys | Move the cursor |
| <kbd>w</kbd> <kbd>b</kbd> <kbd>e</kbd> | Jump by word |
| <kbd>0</kbd> <kbd>^</kbd> <kbd>$</kbd> | Line start, first nonblank or end |
| <kbd>g</kbd> <kbd>G</kbd> | Oldest or newest row |
| <kbd>H</kbd> <kbd>M</kbd> <kbd>L</kbd> | Top, middle or bottom of the screen |
| <kbd>Ctrl</kbd>+<kbd>U</kbd> / <kbd>Ctrl</kbd>+<kbd>D</kbd> | Scroll half a page |
| <kbd>Ctrl</kbd>+<kbd>B</kbd> / <kbd>Ctrl</kbd>+<kbd>F</kbd> | Scroll a page |
| <kbd>v</kbd> / <kbd>V</kbd> / <kbd>Ctrl</kbd>+<kbd>V</kbd> | Select characters, lines or a block |
| <kbd>y</kbd> / <kbd>Y</kbd> | Copy the selection or copy to the end of the line |
| <kbd>/</kbd> or <kbd>?</kbd> | Search forward or backward (regex) |
| <kbd>n</kbd> / <kbd>N</kbd> | Next or previous match |
| <kbd>Tab</kbd> / <kbd>Shift</kbd>+<kbd>Tab</kbd> | Next or previous link |
| <kbd>Enter</kbd> | Confirm search or open link |
| <kbd>Esc</kbd> | Cancel search or clear selection |

</details>

## Screenshots

Press <kbd>Print Screen</kbd> for the whole desktop, <kbd>Shift</kbd>+<kbd>Print Screen</kbd> to drag a region or <kbd>Super</kbd>+<kbd>Print Screen</kbd> for the visible part of the focused pane. Press <kbd>Esc</kbd> to cancel a selection.

Ratspace copies the PNG to its clipboard and saves it in `Pictures/Screenshots`. If you customize `[bindings.multiplexer].keys`, add these entries. Use `leader = false` for shortcuts that work without the leader.

```toml
{ key = "Print", leader = false, action = "Screenshot" },
{ key = "Print", leader = false, with = "shift", action = "ScreenshotRegion" },
{ key = "Print", action = "ScreenshotPane" },
```

## Run a command

Add a shortcut to `[bindings.multiplexer].keys` and run `ratspace reload`. `Exec` runs in the background in the active pane's directory. Each argument is passed literally.

```toml
{ key = "v", action = "Exec", command = ["vpn.sh", "select"] },
```

For interactive programs, use `ExecPopup` in either view. Press the shortcut again or quit the program to close the floating pane. Width and height are percentages from 10 to 100 and default to 80.

```toml
{ key = "g", with = "alt", action = "ExecPopup", command = ["lazygit"] },
{ key = "s", with = "alt", action = "ExecPopup", command = ["systemctl-tui"], width = 90, height = 90 },
```

To toggle a [component](components.md#open-a-component) as a popup in either view, add `popup = true` to its shortcut. The picker floats by default.

```toml
{ key = "e", with = "shift", action = "ToggleComponent", component = "explorer", popup = true, width = 70, height = 80 },
```

## System keys

Volume keys change audio by 1% (`wpctl`) and brightness keys change the display by 5% (`light`). Both control the local machine, even in a remote session.

Edit `[bindings.system].keys` to change commands. Set `volume_feedback = false` under `[bindings.system]` to mute the volume chirp.

## Autostart

Start programs once when a session starts, including headless sessions. Each list is a program and its arguments. Reloading or reconnecting won't start them again.

```toml
[autostart]
commands = [["firefox", "--new-window"]]
```

## Keyboard layout and options

Set an XKB layout or options and run `ratspace reload`. Omit them to use the XKB defaults.

```toml
[keyboard]
layout = "fr" # or "de", "us(dvorak)"
options = "caps:escape" # map Caps Lock to Escape, or e.g. "ctrl:nocaps,compose:ralt"
```

Shortcuts use unshifted characters. On AZERTY, rebind the tab shortcuts to the symbols on the number row.

## Mouse and touchpad

Mouse acceleration defaults to `"adaptive"`. Choose `"flat"` for a constant speed. Touchpads always use adaptive acceleration.

To focus a pane by hovering over it, enable `hover_focus` (off by default). Set a delay from 0 to 5000 milliseconds. Zero focuses immediately.

```toml
[pointer]
mouse_acceleration = -0.2 # -1.0 to 1.0
mouse_acceleration_profile = "flat"
touchpad_acceleration = 0.3
hover_focus = true
hover_focus_delay_ms = 250
```

In Space, hold <kbd>Super</kbd> and drag with the right mouse button anywhere on a pane to resize it.

## Touchscreen

Tap to focus a pane. Swipe inside a terminal or component to scroll. Drag a pane by its header or drag a split border to resize it.

In Space, drag the background to pan, pinch to zoom and double-tap empty space to open a terminal. Touch-aware Wayland apps handle their own gestures.

## Clipboard history

Sessions share clipboard history until logout by default.

```toml
[clipboard]
history_entries = 100 # 0 disables the history
persist = false       # true stores the history unencrypted in ~/.local/state/ratspace/clipboard.db
```

Restart the session after changing `persist`. Turning it off leaves saved entries on disk.
To clear them first, set `history_entries = 0` with `persist = true` and run `ratspace reload`.

<span id="status-bar"></span>

## Status bar (spacebar)

Ratspace includes [Spacebar](https://github.com/orhun/ratspace/tree/main/crates/spacebar), a status bar you can also run standalone on Wayland compositors with layer-shell support.

Hover over a widget for details. Hold <kbd>Super</kbd> to see the minimap and click a pane to focus it.

<div id="status-bar-demo"></div>

### Choose a layout

Edit `ratspace.toml` and run `ratspace reload`. Each list sets the order of the widgets.

**Top bar with activity and system stats**

```toml
[bar]
position = "top"
visibility = "always" # always, auto, leader or hidden

[spacebar]
left = ["session", "remotes", "activity", "live"]
center = ["tabs"]
right = ["cpu", "memory", "battery", "clock"]

[spacebar.clock]
format = "%H:%M:%S"
```

**Compact bottom bar**

```toml
[bar]
position = "bottom"

[spacebar]
left = ["tabs"]
center = ["clock"]
right = ["battery"]

[spacebar.clock]
format = "%A  %H:%M"

[spacebar.theme]
accent = "#a3be8c"
```

### Customize widgets

| Section | Setting | Effect |
| --- | --- | --- |
| `[spacebar.tabs]` | `minimap = false` | Hide the minimap |
| `[spacebar.theme]` | `previews = false` | Disable hover previews |
| `[spacebar.theme]` | `particles = false` | Turn off sparks on updates |
| `[spacebar.battery]` | `warning = 15` | Highlight the battery below 15% |
| `[spacebar.on_click]` | `cpu = ["htop"]` | Open `htop` when you click CPU usage |

The `live` widget shows summaries from open components. To keep a summary visible, add its name, such as `"costs"`, to a widget list.

In Space, [connect a widget to a component](components.md#connect-spacebar) to act on changes.

<span id="screen-lock"></span>

## Screen lock (spacelock)

Ratspace includes its own screen locker, [Spacelock](https://github.com/orhun/ratspace/tree/main/crates/spacelock). You can also run it standalone on Wayland compositors that support `ext-session-lock-v1`.

Press <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>L</kbd> to lock. Type your local account password and press <kbd>Enter</kbd> to unlock.

<div id="screen-lock-demo"></div>

Preview effects in `ratspace config` under **Desktop → Screen lock** or edit `ratspace.toml`.

```toml
[spacelock]
idle_seconds = 300   # 0 disables automatic locking
animation = "random" # background, e.g. "saturn" or ["galaxy", "eclipse"]
shader = "random"    # lettering, e.g. "moonlight", "stardust" or "solar"
position = "center"  # center, top, bottom or a corner such as bottom-left
```

A single effect stays fixed. Lists rotate every 15 seconds.

> Spacelock locks the local display only. In windowed mode it covers just the Ratspace window. Other connected devices keep their access.

## Animations

Under `[compositor.animations]`, set durations in milliseconds, such as `tab_ms = 140`. Use `0` to skip one animation or `enabled = false` to disable all.

Turn off individual effects with these settings.

| Setting | Effect |
| --- | --- |
| `startup = false` | Show the finished splash logo immediately. |
| `orbiting_borders = false` | Hide the moving light around panes reporting [work in progress](api.md#program-status). |
| `activity_traces = false` | Hide the four-second output graph in local and remote terminal titles. |

In Space, a small rat follows the connection when a component receives data. Set `transfer_style = "dot"` under `[compositor.animations]` to use a dot instead, or `transfer_ms = 0` to hide the animation.

Session rendering follows the display refresh rate up to 60 FPS. Change `max_fps` under `[output]` to set a different limit. Check it with `ratspace workspace stats`.

## X11 applications

Xwayland lets you run X11 apps alongside Wayland apps in Ratspace.

1. Install [xwayland-satellite](https://github.com/Supreeeme/xwayland-satellite) and Xwayland. On Arch Linux, use the following command.

   ```sh
   sudo pacman -S xwayland-satellite xorg-xwayland
   ```

2. Check that your version supports starting Xwayland on demand. This command should exit successfully.

   ```sh
   xwayland-satellite --test-listenfd-support
   ```

3. In `ratspace.toml`, leave `DISPLAY` unset so Ratspace can assign each session its own display. If you already set it under `[env]`, comment it out.

   ```toml
   [env]
   # DISPLAY = ":0"
   ```

4. Start a new session with `ratspace open`. In a terminal there, check that `DISPLAY` has a value like `:1`. Try an X11 app such as `xterm` if installed.

   ```sh
   echo "$DISPLAY"
   xterm
   ```

Xwayland starts when the first X11 app connects. For GPU acceleration in a headless session, attach a graphical viewer before launching that app.

## Wallpaper

Use a PNG, JPEG or WebP in the multiplexer. Space keeps its starfield.

```toml
[theme]
background_image = "~/Pictures/wallpaper.jpg"
pane_opacity = 0.8
```

`pane_opacity` ranges from `0.0` (transparent) to `1.0` (opaque). Relative paths start at the config directory.
