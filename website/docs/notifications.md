# Notifications

Press <kbd>Super</kbd>+<kbd>C</kbd> and choose **Notifications** for desktop messages, [program reports](api.md#program-status) and [approval requests](api.md#ask-for-approval).

## Where messages appear

In Space, banners appear beside the source pane when possible. Otherwise they appear in your chosen corner.

[Imported panes](remotes.md#work-with-local-and-remote-panes) bring new alerts with them. Respond to a remote app's notification here and the action runs on the server. Graphical apps need Ratspace to own the notification service on that machine.

Terminal programs can send alerts with OSC 9, 99 or 777. A bell also works when the terminal is unfocused.

<div id="banner-demo"></div>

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

```sh
printf '\033]9;Terminal task finished\007'
notify-send "Build complete" "All tests passed"
```

No banner? Another desktop or session may own the D-Bus notification service. Program reports and approvals still work.
