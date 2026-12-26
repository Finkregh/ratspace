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

Press <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Space</kbd> to [navigate, search and copy output in Vi mode](vi-mode.md).

<kbd>Super</kbd>+<kbd>E</kbd> opens a temporary copy of your scrollback in `$EDITOR`, `$VISUAL` or an installed terminal editor.
Save a copy elsewhere to keep it. Quit the editor or press <kbd>Super</kbd>+<kbd>Q</kbd> to return to your running shell.

<kbd>Ctrl</kbd>+click an underlined web link (OSC 8) to open it with `xdg-open`.

When moving or resizing, use the arrow keys and press <kbd>Enter</kbd> to finish.
You can also [group windows by tab](api.md#group-windows-by-tab) with scripts or app rules.

### Multiplexer wallpaper

Set a PNG, JPEG or WebP image under `[theme]`. Paths can start with `~/` or
be relative to your config file. Space keeps its starfield.

```toml
[theme]
background_image = "~/Pictures/wallpaper.jpg"
pane_opacity = 0.8
```

Pane backgrounds range from `0.0` (transparent) to `1.0` (opaque). The default
is `0.8` with a wallpaper and `1.0` without one.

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

### Animations

Set durations in milliseconds under `[compositor.animations]`. For example,
`tab_ms = 140` speeds up tab switches. Use `0` to skip a transition or
`enabled = false` to turn off compositor animations.
