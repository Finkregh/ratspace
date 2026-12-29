# Spacebar

A single-line status bar for Wayland compositors with layer-shell support. Ratspace includes Spacebar in its binary and starts it when you attach a graphical viewer.

Click a tab or scroll over the numbers to switch tabs. Tiny rectangles show how the panes are arranged. Click the session name or a remote to open its component. Click a progress message or approval request to focus the relevant pane. Hold the leader to see the layout, focused pane and date.

## Inside Ratspace

Edit `~/.config/ratspace/ratspace.toml` and run `ratspace reload`.

```toml
[bar]
command = ["spacebar"]
visibility = "always" # always, auto, leader or hidden
position = "top"      # top or bottom

[spacebar]
left = ["tabs", "session", "remotes"]
center = ["activity"]
right = ["network", "volume", "battery", "clock"]

[spacebar.appearance]
height = 30
font = "monospace"
font_size = 16.0
spacing = 14
background = "#111827"
foreground = "#d6deeb"
accent = "#f6c453"
muted = "#91a4bc"
success = "#a3be8c"
warning = "#eca09a"

[spacebar.tabs]
layout_preview = true
progress = true
attention = true

[spacebar.activity]
max_length = 40

[spacebar.battery]
format = "{icon} {percent}%"
warning = 20

[spacebar.clock]
format = "%H:%M"
```

With `always`, tiled panes leave room for the bar. With `auto`, move the pointer to the configured edge to reveal it. With `leader`, hold the leader to see it. Both overlay modes leave the layout alone. Use `hidden` to disable the bar.

To replace Spacebar, set `command = ["waybar"]` or use another panel with `backend = "layer-shell"` under `[bar]`. External panels control their own placement. Existing [i3bar providers](https://i3wm.org/docs/i3bar-protocol.html) such as `command = ["i3status"]` still use Ratspace's built-in status renderer.

## Standalone

From the repository root, run `cargo install --path crates/spacebar`. Start `spacebar` from your compositor's startup configuration. Use `spacebar -c PATH` for another file or `spacebar --no-ratspace` to skip workspace integration.

Spacebar reads `$XDG_CONFIG_HOME/spacebar/config.toml` (normally `~/.config/spacebar/config.toml`). Use the same settings as above without the `spacebar.` prefix. Ratspace also reads this file, then applies its inline overrides and bar position.

```toml
position = "bottom"
integration = false
left = ["network", "volume"]
center = ["clock"]
right = ["cpu", "memory", "battery"]

[clock]
format = "%a %d %b  %H:%M"
```

## Modules

| Group | Names |
| --- | --- |
| Workspace | `tabs`, `session`, `remotes`, `layout`, `mode`, `pane`, `components` |
| Reports | `activity`, `attention`, `notifications`, `costs` |
| System | `network`, `volume`, `battery`, `clock`, `cpu`, `memory`, `temperature`, `disk`, `bluetooth` |
| External | `i3status`, `custom.NAME` |

Workspace modules use `RATSPACE_SOCKET` when available. Volume listens to PulseAudio or PipeWire's Pulse server. Modules without a data source disappear.

To mix i3bar blocks and scripts with Spacebar modules, add them to a list. Only use commands you trust. Spacebar runs custom commands with `sh -c` and reads their text output. The interval is in seconds.

```toml
[spacebar]
right = ["custom.kernel", "i3status", "clock"]

[spacebar.custom.kernel]
command = "uname -r"
interval = 3600
on_click = "notify-send Kernel \"$(uname -r)\""

[spacebar.i3status]
command = ["i3status"]
```
