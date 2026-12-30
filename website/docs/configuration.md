# Configuration

Run `ratspace config` or press <kbd>c</kbd> on the launch screen. Click a pane or the bar in the preview, or use <kbd>Tab</kbd> and the arrow keys to browse settings.

- **Themes** lets you preview 40 presets and the original `ratspace` colors. Press <kbd>Enter</kbd> to apply a palette to your draft.
- Press <kbd>Enter</kbd> to edit a value in place. Drag a slider or type a number. For colors, pick a swatch, adjust RGB or type a hex code. <kbd>Esc</kbd> cancels the edit.
- **Shortcuts** lets you select a binding and press <kbd>r</kbd> to record new keys.
- <kbd>Ctrl</kbd>+<kbd>Z</kbd> undoes a change. <kbd>Ctrl</kbd>+<kbd>S</kbd> saves, backs up the previous settings in `backups/` beside the config and reloads the current Ratspace session.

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

## Key bindings

Hold <kbd>Super</kbd> and press a key below. To change the modifier, edit `leader` in each mode's bindings, starting with `[bindings.multiplexer]`.

The [terminal viewer](remotes.md#from-an-ssh-terminal) uses <kbd>Alt</kbd> by default. Change `tui_leader` under `[keyboard]` to `"alt"`, `"ctrl"` or `"super"`.

| Key | Action |
| --- | --- |
| <kbd>N</kbd> or <kbd>Enter</kbd> | Open a terminal in the current tab. On the welcome screen, <kbd>Enter</kbd> alone works too. |
| <kbd>Q</kbd> or <kbd>Shift</kbd> + <kbd>Q</kbd> | Close the pane |
| <kbd>H</kbd> / <kbd>L</kbd> | Previous or next pane. In Space, cycle across tabs. |
| <kbd>←</kbd> <kbd>→</kbd> <kbd>↑</kbd> <kbd>↓</kbd> | Focus the pane in that direction. In Space, pan the view. |
| <kbd>I</kbd> | Cycle through work in progress, starting with the task shown in Spacebar. <kbd>Shift</kbd> + <kbd>A</kbd> returns. |
| <kbd>A</kbd> / <kbd>Shift</kbd> + <kbd>A</kbd> | [Jump to an alert](api.md#program-status) or return |
| <kbd>M</kbd> / <kbd>R</kbd> | Move or resize with arrows. <kbd>Enter</kbd> finishes. |
| <kbd>Z</kbd> | Toggle fullscreen for the focused pane in either view |
| <kbd>E</kbd> | Open scrollback in your editor |
| <kbd>P</kbd> | [Pin or unpin a pane across tabs](api.md#sticky-panes) |
| <kbd>T</kbd> / <kbd>X</kbd> | Open or close a tab |
| <kbd>1</kbd> to <kbd>9</kbd>, <kbd>0</kbd> | Switch to tabs 1 through 10 or create an empty tab |
| <kbd>Ctrl</kbd> + <kbd>1</kbd> to <kbd>9</kbd>, <kbd>0</kbd> | Switch to tabs 11 through 20 or create an empty tab |
| <kbd>Shift</kbd> + <kbd>1</kbd> to <kbd>9</kbd>, <kbd>0</kbd> | Move the pane to a tab and follow it |
| <kbd>Ctrl</kbd> + <kbd>Home</kbd> in Space | Reset the view to the focused pane |
| <kbd>Home</kbd> | Reset the focused pane font size. Add <kbd>Shift</kbd> to reset all panes. |
| <kbd>Shift</kbd> + <kbd>Enter</kbd> | Switch between an app and its shell |
| <kbd>W</kbd> | Close the app |
| <kbd>Shift</kbd> + <kbd>W</kbd> | Toggle the Wi-Fi popup ([sudo impala](https://github.com/pythops/impala)) |
| <kbd>Shift</kbd> + <kbd>B</kbd> | Toggle the Bluetooth popup ([bluetui](https://github.com/pythops/bluetui)) |
| <kbd>Shift</kbd> + <kbd>V</kbd> | Toggle the volume mixer popup ([wiremix](https://github.com/tsowell/wiremix)) |
| <kbd>C</kbd> | Open the [component picker](components.md#open-a-component) |
| <kbd>Y</kbd> | Open the [clipboard history](components.md#clipboard) |
| <kbd>.</kbd> | Open the [emoji picker](components.md#emoji) |
| <kbd>Space</kbd> | Toggle Space |
| <kbd>Shift</kbd> + <kbd>C</kbd> in Space | [Connect or disconnect panes](components.md#connect-panes) with the keyboard |
| <kbd>Shift</kbd> + <kbd>F</kbd> in Space | Fit the connected workflow or restore the previous view |
| <kbd>O</kbd> in Space | Arrange panes by tab and workflow, keeping their sizes and connections |
| <kbd>S</kbd> in Space | [Draw a snapshot](snapshots.md) |
| <kbd>Shift</kbd> + <kbd>L</kbd> | [Lock the screen](#screen-lock) |
| <kbd>Shift</kbd> + <kbd>S</kbd> | Lock Ratspace and suspend the local machine |
| <kbd>Shift</kbd> + <kbd>D</kbd> | Detach from your [session](sessions.md) |
| <kbd>Shift</kbd> + <kbd>R</kbd> | Reconnect the focused pane's [remote session](remotes.md) (`ReconnectRemote`) |

New panes and tabs inherit the current directory. Add <kbd>Shift</kbd> to <kbd>Super</kbd>+<kbd>N</kbd> or <kbd>Super</kbd>+<kbd>T</kbd> to start in your home directory.

To choose a split direction, add these bindings to `[bindings.multiplexer].keys`. They apply to the Split layout. In Space, Super+S still selects a snapshot.

```toml
{ key = "v", action = "SplitRight" },
{ key = "s", action = "SplitDown" },
```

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

## Touchscreen

Tap to focus a pane. Swipe inside a terminal or component to scroll. Drag a pane by its header or drag a split border to resize it.

In Space, drag the background to pan, pinch to zoom and double-tap empty space to open a terminal. Touch-aware Wayland apps handle their own gestures.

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

Volume keys adjust sound by 1% and play a short chirp at the new level using `pw-play`. Set `volume_feedback = false` under `[bindings.system]` to silence it.

Speaker and microphone mute keys toggle independently. Brightness keys adjust the display by 5%. Hold a volume or brightness key to repeat.

These shortcuts run locally, even when viewing a remote session. The defaults use `wpctl` for audio, `light` for brightness and `systemctl suspend` for sleep. Edit `[bindings.system].keys` to change the commands. Set `lock = true` to lock Ratspace before running a command.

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

## Screen lock

Press <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>L</kbd> in either view. Start typing to show the password prompt. Press <kbd>Enter</kbd> to unlock with your local Linux password or <kbd>Esc</kbd> to clear it.

```toml
[spacelock]
idle_seconds = 300   # 0 turns off automatic locking
animation = "random" # background
shader = "random"    # ratspace lettering
position = "center"  # ASCII logo
```

In `ratspace config`, open **Desktop → Screen lock** and select **animation** or **shader**. Use ↑ and ↓ to preview, <kbd>Space</kbd> to check favorites, <kbd>Enter</kbd> to apply and <kbd>Ctrl</kbd>+<kbd>S</kbd> to save.

Place the ASCII logo at `center`, `top`, `bottom` or in a corner (`top-left`, `top-right`, `bottom-left`, `bottom-right`).

Pick one effect to keep it fixed. A list like `animation = ["saturn", "galaxy"]` rotates every 15 seconds. `random` uses the space presets.

Ratspace includes Spacelock. After updating the binary, detach and reattach to refresh the lock screen.

<details>
<summary>Scenes and shaders</summary>

**Random scenes** · `saturn`, `eclipse`, `nebula`, `galaxy`, `horizon`, `comets`, `singularity`.

**Random lettering** · `moonlight`, `stardust`, `solar`.

**Other scenes** · `warp`, `aurora`, `rain`, `stars`, `grid`, `rays`, `julia`, `mandelbrot`, `ship`, `newton`, `kaleidoscope`, `tunnel`, `mandelbulb`, `menger`, `terrain`, `metaballs`, `voronoi`, `marble`, `apollonian`, `kleinian`, `hyperbolic`, `complex`, `mandelbox`, `kifs`.

**Other lettering** · `flow`, `plasma`, `pulse`, `sheen`, `rainbow`, `scanline`, `chrome`, `holo`, `fire`, `stripes`, `marble`, `lava`, `gold`, `glitter`.

With the standalone Spacelock binary, run `spacelock --preview --animation saturn --shader moonlight` to try effects without locking. Without a hardware Vulkan device, Spacelock uses simpler CPU animations.

</details>

To change the shortcut, edit the `LockScreen` entry in `[bindings.multiplexer].keys`. If you maintain your own list, add `{ key = "l", with = "shift", action = "LockScreen" }`. In Space, use <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>→</kbd> to move a pane right.

The lock covers the local Ratspace display. In a window it covers only that window. Other connected devices keep their own access. On a TTY, launch with `exec ratspace` to avoid leaving a signed-in shell underneath.

Spacelock uses PAM (`/etc/pam.d/spacelock` or the system `login` policy) and supports one password prompt. Check your policy before enabling automatic locking on a system that requires a second factor.

## Status bar

Click a tab to switch. A green dot marks recent output, a pulsing dot means work is in progress, ✓ means done and ! means a pane needs attention.

`activity` shows task names, progress and requests for input. Click a task to focus its pane. Completion alerts go to [Notifications](notifications.md).

Hover over a tab or remote to see its panes. Hover over the clock for a calendar or CPU and memory usage for the last minute of readings. Set `previews = false` under `[spacebar.theme]` to disable previews or `particles = false` to turn off sparks around changed items.

Hold the leader to see live pane previews on the **minimap**. Click a preview to focus that pane. In Space, click empty space to jump there or drag the yellow viewport to pan. Remote pane borders use their machine colors.

Set `minimap = false` under `[spacebar.tabs]` to keep the bar compact.

```toml
[bar]
visibility = "always"
position = "top"

[spacebar]
left = ["session", "remotes", "activity", "live"]
center = ["tabs"]
right = ["network", "bluetooth", "cpu", "memory", "disk", "volume", "battery", "clock"]
details = []
```

Set `warning` under `[spacebar.theme]` for the shared warning color. Each widget can override it.

```toml
[spacebar.battery]
warning = 15
warning_color = "#ff7357"
```

Battery and disk warn when charge or free space falls to 20% and 5% respectively. CPU and memory warn at 90% usage, temperature at 80°C and volume at 101%. Set a widget's `warning = 0` to disable its warning.

In Space, [drag a bar item onto a component](components.md#connect-spacebar) to share its value or trigger a command.

The `live` module shows one-line summaries from open components across tabs. Open Costs to see its total. Click the total to float that pane. Close it to remove the summary. Remote summaries use the color of the [planet you picked in Remotes](remotes.md#give-a-machine-a-name-and-planet).

Click a widget to open its tool in a regular pane. Network runs `sudo impala`, Bluetooth runs `bluetui`, CPU runs `btop` and volume runs `wiremix`. Install the tools separately. Customize system widget commands under `[spacebar.on_click]`, for example `cpu = ["htop"]`. Use `network = []` to disable a click action.

Add `"costs"` to `left` to keep Costs visible even when closed. The `network` item shows your local IPv4 address. Hover to see the interface, traffic totals and round-trip time in milliseconds for each connected remote session.

Choose `always` to reserve space, `auto` to reveal the bar at the screen edge, `leader` to show it while holding the leader or `hidden` to disable it. Fullscreen hides the bar.

Add `command = ["waybar"]` or `command = ["i3status"]` under `[bar]` to replace Spacebar. See [Spacebar settings](https://github.com/orhun/ratspace/tree/main/crates/spacebar) for modules, colors and standalone use.

## Clipboard history

Sessions share clipboard history until logout by default.

```toml
[clipboard]
history_entries = 100 # 0 disables the history
persist = false       # true stores the history unencrypted in ~/.local/state/ratspace/clipboard.db
```

Restart the session after changing `persist`. Turning it off leaves saved entries on disk.
To clear them first, set `history_entries = 0` with `persist = true` and run `ratspace reload`.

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

## Wallpaper

Use a PNG, JPEG or WebP in the multiplexer. Space keeps its starfield.

```toml
[theme]
background_image = "~/Pictures/wallpaper.jpg"
pane_opacity = 0.8
```

`pane_opacity` ranges from `0.0` (transparent) to `1.0` (opaque). Relative paths start at the config directory.

## X11 applications

Install `xwayland-satellite` with `-listenfd` support and restart your session. Each session gets its own X11 display, including `ratspace --headless`. XWayland starts when the first X11 app connects.

Apps that pass a launch token open in the pane that started them. Other X11 apps use the focused pane. For GPU acceleration, attach a graphical viewer before starting your first X11 app.

Set `DISPLAY` in `[env]` to use an existing X server instead. Restart the session after changing this setting.
