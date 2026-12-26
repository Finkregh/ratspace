# Vi mode

Press <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Space</kbd> in a terminal. The yellow cursor lets you read earlier output while the program keeps running. Press the shortcut again or <kbd>i</kbd> to return to the prompt.

Try it with `seq 1 500`. Enter Vi mode, type `/250` and press <kbd>Enter</kbd>. Press <kbd>V</kbd> then <kbd>y</kbd> to copy the line.

| Key | Action |
| --- | --- |
| `h j k l` or arrow keys | Move the cursor |
| `w b e` | Jump by word |
| `0 ^ $` | Jump to the start, first nonblank or end of a line |
| `g G` | Jump to the oldest or newest row |
| `H M L` | Jump to the top, middle or bottom of the viewport |
| `Ctrl+U` / `Ctrl+D` | Scroll half a page |
| `Ctrl+B` / `Ctrl+F` | Scroll a page |
| `v` / `V` / `Ctrl+V` | Select characters, lines or a rectangle |
| `y` / `Y` | Copy the selection or copy to the end of the line |
| `/` / `?` | Search forward or backward with a regular expression |
| `n` / `N` | Jump to the next or previous match |
| `Tab` / `Shift+Tab` | Jump between web links and show the destination |
| `Enter` | Confirm a search or open the link under the cursor |
| `Esc` | Cancel a search or clear the selection |

To change the shortcut, edit this entry in the `[bindings.terminal]` keys list in [your config](./#configuration).

```toml
{ key = "Space", with = "ctrl|shift", action = "ToggleViMode" }
```
