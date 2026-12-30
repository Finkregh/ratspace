# Status bar (spacebar)

Ratspace includes [Spacebar](https://github.com/orhun/ratspace/tree/main/crates/spacebar), a status bar you can also run standalone on Wayland compositors with layer-shell support.

Hover over a widget for details. Hold <kbd>Super</kbd> to see the minimap and click a pane to focus it.

[![Spacebar at the top with a calendar and minimap, then at the bottom with a battery preview](../demo/recordings/bar.webp)](../demo/recordings/bar.mp4)

## Choose a layout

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

## Customize widgets

| Section | Setting | Effect |
| --- | --- | --- |
| `[spacebar.tabs]` | `minimap = false` | Hide the minimap |
| `[spacebar.theme]` | `previews = false` | Disable hover previews |
| `[spacebar.theme]` | `particles = false` | Turn off sparks on updates |
| `[spacebar.battery]` | `warning = 15` | Highlight the battery below 15% |
| `[spacebar.on_click]` | `cpu = ["htop"]` | Open `htop` when you click CPU usage |

The `live` widget shows summaries from open components. To keep a summary visible, add its name, such as `"costs"`, to a widget list.

In Space, [connect a widget to a component](components.md#connect-spacebar) to act on changes.
