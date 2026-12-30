# Using Ratspace

The **multiplexer** tiles your panes. In **Space**, you can move them freely.

<div id="walkthrough" data-demo="desktop">

[Try moving panes in Space](https://ratspace.io/demo/guide.html?desktop)

</div>

## Try it yourself

1. <span id="open-an-app"></span>Run `firefox` in a terminal. The browser takes over that pane.
2. Press <kbd>Super</kbd>+<kbd>N</kbd> to open a terminal beside it.
3. <span id="navigate-space"></span>Press <kbd>Super</kbd>+<kbd>Space</kbd> and drag either pane by its title.

<details>
<summary>Switch between an app and its shell</summary>

Press <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>Enter</kbd> to reveal the shell. Press it again to return to the app. Both keep running.

</details>

<details id="arrange-panes">
<summary>Split, move or resize panes</summary>

<kbd>Super</kbd>+<kbd>N</kbd> opens a terminal in the current directory. <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>N</kbd> opens one in your home directory (`~`).

Press <kbd>Super</kbd>+<kbd>&#92;</kbd> to cycle through Split, Master stack, Grid and Scrolling. <kbd>Super</kbd>+<kbd>F</kbd> floats a pane above the tiles.

Drag a divider to resize a tiled pane. In Space, drag its bottom right corner. Drag the background to pan or pinch to zoom.

</details>

<details id="work-with-tabs">
<summary>Open a tab or move a pane to it</summary>

Press <kbd>Super</kbd>+<kbd>T</kbd> to open a tab. Use <kbd>Super</kbd>+<kbd>2</kbd> to switch to tab 2 or <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>2</kbd> to bring the focused pane with you.

If the tab is empty, press <kbd>Super</kbd>+<kbd>Enter</kbd> to start a shell.

</details>

<details id="sticky-panes">
<summary>Pin a pane across tabs</summary>

Press <kbd>Super</kbd>+<kbd>P</kbd> to show the same pane on every tab. Press it again to keep it here. Closing it closes it everywhere.

You can also [pin a pane to specific tabs](api.md#sticky-panes).

</details>

<details id="group-apps-automatically">
<summary>Open apps on specific tabs</summary>

Find the app's `app_id` with `ratspace app list --json`. Add rules to [your config](configuration.md) and run `ratspace reload`.

```toml
[window_groups]
firefox = 2
discord = [1, 3]
spotify = "*" # all tabs
```

Rules apply to the first window from each shell. An explicit `--tab` wins.

</details>

<details id="screenshots-and-clipboard">
<summary>Take a screenshot and paste it</summary>

Press <kbd>Print Screen</kbd> to capture the desktop or <kbd>Shift</kbd>+<kbd>Print Screen</kbd> to select a region. Ratspace copies the image to the clipboard and saves a PNG in `Pictures/Screenshots`.

Paste it into an app that accepts images. For a terminal on another machine, see [Paste a screenshot](remotes.md#paste-a-screenshot).

</details>

[Key bindings](key-bindings.md) · [Connect components](components.md#connect-panes) · [Save a snapshot](snapshots.md)
