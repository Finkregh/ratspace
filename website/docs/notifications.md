# Notifications

Press <kbd>Super</kbd>+<kbd>C</kbd> and choose **Notifications**. Desktop messages appear alongside [program reports](api.md#program-status) and [approval requests](api.md#ask-for-approval).

## Where messages appear

In **Space**, messages appear beside the pane that sent them when there is room. In the multiplexer, or when the source is off screen or unknown, they appear in your chosen corner.

Pick a symbol below to send a sample. Messages from the same app and source share a heading. Turn off **Space** to try each corner.

<div id="banner-demo"></div>

A shooting star marks a message, a star marks success, a ringed planet marks a warning and a flare marks an error or urgent alert. Ratspace uses the app's urgency and category first, then looks for words like `passed` or `failed` in the text.

## Visibility

Press <kbd>s</kbd> in Notifications. Use <kbd>↑</kbd> and <kbd>↓</kbd> to pick a setting, then <kbd>←</kbd> and <kbd>→</kbd> to change it. Press <kbd>Enter</kbd> to save or <kbd>Esc</kbd> to cancel.

Turn **Banners** off to stay focused. Ratspace keeps the latest **250 desktop messages** per session, even when the component is closed. Once the inbox is full, each new message replaces only the oldest one. Updating a message moves it to the top without removing another.

## Read and respond

- Click a message to focus its source and run the app's default action, if available. Right-click to dismiss just that message.
- In the [component](components.md#notifications), press <kbd>Enter</kbd> to review a message. Choose an action with <kbd>←</kbd> or <kbd>→</kbd> and press <kbd>Enter</kbd> to run it.
- Press <kbd>o</kbd> to focus a linked app or <kbd>d</kbd> to dismiss a message. For approvals, use <kbd>y</kbd> to approve or <kbd>n</kbd> to decline.
- Press <kbd>Tab</kbd> to switch between the workspace and connected panes. Messages without a known source appear in the workspace view.

## Configuration

The settings panel saves to [ratspace.toml](configuration.md). If you edit the file by hand, run `ratspace reload`.

```toml
[notifications]
enabled = true
position = "top-right" # top-left, top-right, bottom-left or bottom-right
timeout = 5            # seconds
width = 46             # columns
margin = 12            # pixels
max_visible = 3
```

`max_visible` counts messages, including those under a shared heading. An app can expire its message sooner. The symbols follow the [bar animation timings](configuration.md#animations).

## Test a notification

Run `notify-send "Build complete" "All tests passed"` in a Ratspace terminal.

Only one service can receive desktop notifications on a D-Bus session bus. If another desktop or Ratspace session already handles them, new messages go there. Program reports and approvals still work.
