# Using Ratspace

Ratspace starts in the **multiplexer**, where panes tile to fill the screen. Press <kbd>Super</kbd>+<kbd>Space</kbd> to arrange the same panes freely in **Space**. Press it again to return to tiles.

<div id="walkthrough" data-demo="desktop">

[Try moving panes in Space](https://ratspace.io/demo/guide.html?desktop)

</div>

## Open an app

Type `firefox` in a terminal. The browser takes over that pane and the shell stays underneath. Press <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>Enter</kbd> to switch between them.

- <kbd>Super</kbd>+<kbd>W</kbd> closes the graphical window.
- <kbd>Super</kbd>+<kbd>Q</kbd> closes the pane, including its shell.

## Arrange panes

Split the current pane and choose where the new terminal starts.

- <kbd>Super</kbd>+<kbd>N</kbd> opens it in the current directory.
- <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>N</kbd> opens it in your home directory (`~`).

In the multiplexer, press <kbd>Super</kbd>+<kbd>&#92;</kbd> to cycle through Split, Master stack, Grid and Scrolling. Press <kbd>Super</kbd>+<kbd>F</kbd> to float a pane above the tiles or return it to the layout.

| Action | Mouse | Keyboard |
| --- | --- | --- |
| Focus a pane | Click it | <kbd>Super</kbd>+<kbd>H</kbd> or <kbd>Super</kbd>+<kbd>L</kbd> |
| Move | Drag the title bar or hold <kbd>Super</kbd> and drag the pane | <kbd>Super</kbd>+<kbd>M</kbd>, then arrow keys |
| Resize | Drag a divider or the bottom right corner in Space | <kbd>Super</kbd>+<kbd>R</kbd>, then arrow keys |

Press <kbd>Enter</kbd> to finish a keyboard move or resize. <kbd>Super</kbd>+<kbd>Z</kbd> toggles fullscreen in either view.

### Navigate Space

Drag the background to pan. Pinch to zoom. Press <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> to fit a connected workflow on screen, or <kbd>Super</kbd>+<kbd>O</kbd> to tidy up the panes.

[Connect components](components.md#connect-panes) to pass data between panes. [Save a snapshot](snapshots.md) to reuse the arrangement later.

## Work with tabs

Press <kbd>Super</kbd>+<kbd>T</kbd> to open a tab with a terminal. <kbd>Super</kbd>+<kbd>[</kbd> and <kbd>Super</kbd>+<kbd>]</kbd> switch tabs.

Use <kbd>Super</kbd>+<kbd>1</kbd> through <kbd>9</kbd> or <kbd>0</kbd> for tabs 1 through 10. Add <kbd>Ctrl</kbd> for tabs 11 through 20. If the tab is empty, press <kbd>Super</kbd>+<kbd>Enter</kbd> to start a shell.

To move a pane and follow it, press <kbd>Super</kbd>+<kbd>Shift</kbd> and a number key. For example, <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>0</kbd> moves the pane and its apps to tab 10.

### Sticky panes

Press <kbd>Super</kbd>+<kbd>P</kbd> to show the same pane on every tab, including new ones. Press it again to keep the pane on the current tab. Closing it closes it everywhere.

You can also [pin a pane to specific tabs](api.md#sticky-panes).

### Group apps automatically

Find the app's `app_id` with `ratspace app list --json`. Add rules to [your config](configuration.md) and run `ratspace reload`.

```toml
[window_groups]
firefox = 2
discord = [1, 3]
spotify = "*"
```

Firefox opens on tab 2, Discord appears on tabs 1 and 3, and Spotify appears on every tab. Rules apply to the first window from each shell. An explicit `--tab` wins.

## Screenshots and clipboard

Use <kbd>Print Screen</kbd> for the whole desktop, <kbd>Shift</kbd>+<kbd>Print Screen</kbd> to select a region or <kbd>Super</kbd>+<kbd>Print Screen</kbd> for the visible part of a pane. Ratspace copies the image and saves a PNG in `Pictures/Screenshots`.

In a terminal, use <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd> to copy and <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>V</kbd> to paste. Press <kbd>Super</kbd>+<kbd>Y</kbd> to search [clipboard history](components.md#clipboard).

See [key bindings](key-bindings.md) or [customize your desktop](configuration.md).
