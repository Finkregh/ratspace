# Getting started

Run terminals and graphical apps side by side on Linux.

## Install Ratspace

**Cargo** (Rust 1.101 or newer)

```sh
cargo install ratspace --features tty
```

**[Release binary](https://github.com/orhun/ratspace/releases)** (x86-64 Linux, when available)

```sh
curl -fsSLO https://ratspace.io/install.sh && sh install.sh
export PATH="$HOME/.local/bin:$PATH"
```

<details>
<summary>Build from source</summary>

```sh
cargo install --git https://github.com/orhun/ratspace --features tty ratspace
```

</details>

## Run Ratspace

Run `ratspace` on your desktop or from a Linux console (TTY).
Press <kbd>Super</kbd>+<kbd>D</kbd> to detach from your [session](sessions.md). Run `ratspace attach` to return.

## Try it out

Hold <kbd>Super</kbd> (the Windows key) for shortcuts. You can [change this key](#key-bindings).

1. Run `firefox`. Press <kbd>Super</kbd>+<kbd>Enter</kbd> to switch between Firefox and its shell.
2. Split with <kbd>Super</kbd>+<kbd>N</kbd>. Move between panes with <kbd>Super</kbd>+<kbd>H</kbd> and <kbd>Super</kbd>+<kbd>L</kbd>.
3. Press <kbd>Super</kbd>+<kbd>C</kbd> and choose Explorer. Select `README.md` and press <kbd>p</kbd> to preview it.
4. Press <kbd>Super</kbd>+<kbd>Space</kbd> to drag panes around. Press it again to tile them.

<div id="walkthrough">

[Play the interactive walkthrough](https://ratspace.io/demo/guide.html)

</div>

## Configuration

Edit `~/.config/ratspace/ratspace.toml` and run `ratspace reload` to apply changes.
If you don't have a config yet, download the [default config](../../crates/ratspace/config/ratspace.toml).

```sh
config="${XDG_CONFIG_HOME:-$HOME/.config}/ratspace/ratspace.toml"
test -e "$config" || curl -fsSL --create-dirs --remove-on-error \
  https://ratspace.io/ratspace.toml -o "$config"
```

### Key bindings

Hold <kbd>Super</kbd> and press a key. To use a different key, change `leader`
under `[bindings.multiplexer]` and in any other modes you use.

| Key | Action |
| --- | --- |
| <kbd>N</kbd> | Open a pane |
| <kbd>Q</kbd> or <kbd>Shift</kbd> + <kbd>Q</kbd> | Close the focused pane |
| <kbd>H</kbd> / <kbd>L</kbd> | Focus the previous or next pane. In Space, cycle through all tabs. |
| <kbd>A</kbd> / <kbd>Shift</kbd> + <kbd>A</kbd> | Jump to a pane [requesting attention](api.md#program-status) / return to where you started |
| <kbd>M</kbd> / <kbd>R</kbd> | Move or resize a pane |
| <kbd>E</kbd> | Open the focused terminal's scrollback in your editor |
| <kbd>P</kbd> | [Pin or unpin a pane across tabs](api.md#sticky-panes) |
| <kbd>T</kbd> / <kbd>X</kbd> | Open or close a tab |
| <kbd>1</kbd> to <kbd>9</kbd> | Switch to a tab or create it |
| <kbd>Shift</kbd> + <kbd>1</kbd> to <kbd>9</kbd> | Move the focused pane to a tab and follow it |
| <kbd>Enter</kbd> | Switch between an app and its shell |
| <kbd>W</kbd> | Close the app window |
| <kbd>C</kbd> | Open the [component picker](components.md#open-a-component) |
| <kbd>Space</kbd> | Enter or leave Space |
| <kbd>S</kbd> in Space | [Save or restore a snapshot](snapshots.md) |
| <kbd>D</kbd> | Detach from your [session](sessions.md) |

New panes and tabs open in the focused pane's working directory. Add <kbd>Shift</kbd>
to <kbd>Super</kbd>+<kbd>N</kbd> or <kbd>Super</kbd>+<kbd>T</kbd> to start in your home directory.

<kbd>Ctrl</kbd>+click a file path like `src/main.rs:42:7` to jump to the line and column in [Explorer](components.md#explorer). Relative paths use the terminal's current directory. Underlined web links (OSC 8) open with `xdg-open`.

When moving or resizing, use the arrow keys and press <kbd>Enter</kbd> to finish.
You can also [group windows by tab](api.md#group-windows-by-tab) with scripts or app rules.

Press <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Space</kbd> in a terminal to enter **Vi mode**.
Press it again or press <kbd>i</kbd> to return to the prompt.

<details id="vi-mode">
<summary>Vi mode shortcuts</summary>

Try it with `seq 1 500`. Enter Vi mode, type `/250` and press <kbd>Enter</kbd>. Press <kbd>V</kbd> then <kbd>y</kbd> to copy the line.

| Key | Action |
| --- | --- |
| <kbd>h</kbd> <kbd>j</kbd> <kbd>k</kbd> <kbd>l</kbd> or arrow keys | Move the cursor |
| <kbd>w</kbd> <kbd>b</kbd> <kbd>e</kbd> | Jump by word |
| <kbd>0</kbd> <kbd>^</kbd> <kbd>$</kbd> | Jump to the start, first nonblank or end of a line |
| <kbd>g</kbd> <kbd>G</kbd> | Jump to the oldest or newest row |
| <kbd>H</kbd> <kbd>M</kbd> <kbd>L</kbd> | Jump to the top, middle or bottom of the viewport |
| <kbd>Ctrl</kbd>+<kbd>U</kbd> / <kbd>Ctrl</kbd>+<kbd>D</kbd> | Scroll half a page |
| <kbd>Ctrl</kbd>+<kbd>B</kbd> / <kbd>Ctrl</kbd>+<kbd>F</kbd> | Scroll a page |
| <kbd>v</kbd> / <kbd>V</kbd> / <kbd>Ctrl</kbd>+<kbd>V</kbd> | Select characters, lines or a rectangle |
| <kbd>y</kbd> / <kbd>Y</kbd> | Copy the selection or copy to the end of the line |
| <kbd>/</kbd> or <kbd>?</kbd> | Search forward or backward with a regular expression |
| <kbd>n</kbd> / <kbd>N</kbd> | Jump to the next or previous match |
| <kbd>Tab</kbd> / <kbd>Shift</kbd>+<kbd>Tab</kbd> | Jump between web links and show the destination |
| <kbd>Enter</kbd> | Confirm a search or open the link under the cursor |
| <kbd>Esc</kbd> | Cancel a search or clear the selection |

To change the shortcut, edit `ToggleViMode` under `[bindings.terminal]`.

</details>

### Status bar

Hold <kbd>Super</kbd> for tab numbers or <kbd>Super</kbd>+<kbd>Shift</kbd> for the full bar.
Install [i3status](https://i3wm.org/docs/i3status.html) or use any command that speaks
the [i3bar protocol](https://i3wm.org/docs/i3bar-protocol.html). This example moves the bar to the bottom.

```toml
[bar]
command = ["i3status"]
position = "bottom"
font_size = 18.0
```

See [Notifications](notifications.md) to move or hide desktop banners.

### Animations

Set durations in milliseconds under `[compositor.animations]`. For example,
`tab_ms = 140` speeds up tab switches. Use `0` to skip a transition or
`enabled = false` to turn off compositor animations.

### Wallpaper

Set a PNG, JPEG or WebP image under `[theme]`. Paths can start with `~/` or
be relative to your config file. Space keeps its starfield.

```toml
[theme]
background_image = "~/Pictures/wallpaper.jpg"
pane_opacity = 0.8
```

Pane backgrounds range from `0.0` (transparent) to `1.0` (opaque). The default
is `0.8` with a wallpaper and `1.0` without one.
