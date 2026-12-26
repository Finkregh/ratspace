# Sessions

Run `ratspace` and press <kbd>o</kbd> on the splash screen to open a running
or saved session. Press <kbd>Esc</kbd> to go back. The same menu appears
when you close the last pane.

Press <kbd>Enter</kbd> for a fresh desktop. Ratspace picks an unused name
like `cheese-orbit`.

Press <kbd>Super</kbd>+<kbd>D</kbd> to detach and keep your programs running.
Run `ratspace attach` and pick your session to return.

Closing the window stops the session and its programs. To detach on close
instead, set `detach_on_close = true` under `[compositor]` in your
[configuration](configuration.md). Pressing <kbd>q</kbd> on the splash always quits.

To choose your own name, run `ratspace open work`. Run it again to return to
`work`. Only one window or console can show a session at a time.

## Switch sessions

Press <kbd>Super</kbd>+<kbd>C</kbd> and choose **Sessions**, or run `ratspace open`
without a name. Select a session and press <kbd>Enter</kbd> to switch.
Inside a Ratspace pane, `ratspace open` and `ratspace attach` reuse the current
window or console. The previous session keeps running in the background.

[![Sessions with running and saved desktops](../components/sessions.png)](../components/sessions.png)

Press <kbd>r</kbd> to reload a running session's [configuration](configuration.md).
In the Sessions component, press <kbd>n</kbd> to create a session. Type a name
or press <kbd>Enter</kbd> for a random one.

To rename a running or saved session, select it and press <kbd>F2</kbd>.
Type the new name and press <kbd>Enter</kbd> to save or <kbd>Esc</kbd> to cancel.
Running programs keep their original `$RATSPACE_SESSION` value. New panes use the new name.

To delete the selected session, press <kbd>d</kbd> and confirm with <kbd>y</kbd>.
This stops its programs and removes the saved layout. Your project files stay on disk.

## Restore after a restart

After a reboot or `ratspace session stop work`, run `ratspace open work`.
Ratspace restores your tabs, pane layout, Space positions and component
connections. Each terminal starts a fresh shell in its previous directory.

Reopen graphical apps manually. Unsaved edits and scrollback don't survive a restart.

### Resume a command

Ratspace offers to resume Codex and Claude Code. To get the same prompt for
another command, start it with `--resume`.

```sh
ratspace -s work run --resume --label server -- npm run dev
```

Press <kbd>y</kbd> then <kbd>Enter</kbd> to run it again, or <kbd>Enter</kbd>
alone for a shell. Ratspace saves arguments in plain text, so keep secrets out of them.

## Manage sessions

| To | Run |
| --- | --- |
| List running sessions | `ratspace session list` |
| List saved layouts | `ratspace session saved` |
| Rename work to orbit | `ratspace session rename work orbit` |
| Reload a session's settings | `ratspace -s work reload` |
| Switch from work to docs | `ratspace -s work switch docs` |
| Detach and leave programs running | `ratspace detach work` |
| Stop programs and save the layout | `ratspace session stop work` |

Inside a pane, `ratspace detach` disconnects the current desktop. Outside
Ratspace, you can omit the name if only one session is attached.

## Run without a display

Start a build in the background and read its output from the [CLI](api.md).

```sh
ratspace open work --headless
ratspace -s work run --label build -- cargo build
ratspace -s work wait build
ratspace -s work capture -b build
```

Use `ratspace attach work` to view the desktop later on the same machine.

Ratspace uses the GPU when available. If you see rendering glitches, try a
fresh session with `RATSPACE_DISABLE_GPU=1 ratspace` to use software compositing.
