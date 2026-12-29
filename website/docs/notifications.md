# Notifications

Press <kbd>Super</kbd>+<kbd>C</kbd> and choose **Notifications** for desktop messages, [program reports](api.md#program-status) and [approval requests](api.md#ask-for-approval).

Connect [Runner](components.md#runner) → Notifications to get an alert when a command finishes or fails. Reverse the connection to [play a sound](#play-a-sound) when a message arrives.

## Where messages appear

In Space, banners appear beside the source pane when possible. Otherwise they appear in your chosen corner.

<div id="banner-demo"></div>

[Imported panes](remotes.md#import-into-your-current-desktop) show alerts here. If you click an action, it runs on the server. For graphical apps, Ratspace must handle desktop notifications on that machine.

## Filter the list

Press <kbd>f</kbd> to see sources and notification types with counts. Choose one with <kbd>↑</kbd> or <kbd>↓</kbd> and press <kbd>Enter</kbd>. Press <kbd>Esc</kbd> to clear the filter.

**Needs attention** shows approvals, blocked tasks, warnings and errors. Filtering leaves banners and history unchanged.

## Play a sound

1. In Space, drag from **Notifications** to **Runner**.
2. In Runner, type `mpv --no-video --really-quiet ~/Sounds/ping.ogg` or the path to your script.
3. Press <kbd>Ctrl</kbd>+<kbd>A</kbd> to turn on auto-run. Press <kbd>Esc</kbd> to stop.

Only new messages in the current scope and filter trigger the command. History and edits to existing messages stay quiet. Runner never receives the message text.

## Visibility

Press <kbd>s</kbd> in Notifications. Use <kbd>↑</kbd> and <kbd>↓</kbd> to select a setting, <kbd>←</kbd> and <kbd>→</kbd> to change it. <kbd>Enter</kbd> saves, <kbd>Esc</kbd> cancels.

The preview updates as you edit. Press <kbd>r</kbd> to test the timeout. Select **Max visible** to preview a stack.

Turn off **Banners** to silence popups. Each session keeps the latest **250 desktop messages**, even with Notifications closed.

## Read and respond

Click a banner to focus its source and run the default action. Right-click to dismiss it.

| Key | In Notifications |
| --- | --- |
| <kbd>Enter</kbd> | Review a message or run the selected action |
| <kbd>←</kbd> / <kbd>→</kbd> | Choose an action |
| <kbd>y</kbd> / <kbd>n</kbd> | Approve or deny a request |
| <kbd>o</kbd> / <kbd>d</kbd> | Open the source app or dismiss the message |
| <kbd>Tab</kbd> | Switch between connected panes and the whole workspace |

## Configuration

Settings save to [ratspace.toml](configuration.md). Run `ratspace reload` after manual edits.

```toml
[notifications]
enabled = true
position = "top-right" # top-left, top-right, bottom-left or bottom-right
timeout = 5            # seconds
font_size = 26         # pixels, 12 to 48
width = 46             # columns
margin = 12            # pixels
max_visible = 3
```

## Test a notification

Run either command in a Ratspace terminal. The first sends a terminal alert. The second uses the desktop notification service.

```sh
printf '\033]9;Terminal task finished\007'
notify-send "Build complete" "All tests passed"
```

If only the first works, another desktop or session may be handling D-Bus notifications.

Terminal programs can use OSC 9, 99 or 777. A bell also works when the terminal is unfocused.
