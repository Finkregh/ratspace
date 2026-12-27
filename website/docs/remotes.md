# Remotes

Work on a server from a terminal, open its whole desktop or bring its tabs into your current one. Programs keep running on the machine that started them.

## Inside a terminal

Only the server needs [Ratspace](README.md). From a regular terminal, connect to the server and open a [session](sessions.md).

```sh
ssh bee
ratspace open work --headless
ratspace attach work
```

Already running? Skip the `open` command. Use `ratspace attach --tui work` to choose the terminal viewer explicitly.

| Hold <kbd>Alt</kbd> and press | Action |
| --- | --- |
| <kbd>N</kbd> / <kbd>T</kbd> / <kbd>C</kbd> | Split, open a tab or pick a component |
| <kbd>H</kbd> / <kbd>L</kbd> | Focus a pane |
| <kbd>1</kbd> to <kbd>9</kbd> | Switch tabs |
| <kbd>Space</kbd> | Switch between tiles and Space |
| <kbd>M</kbd> / <kbd>R</kbd> | Move or resize with arrows. Press <kbd>Enter</kbd> to finish |
| <kbd>←</kbd> / <kbd>→</kbd> / <kbd>↑</kbd> / <kbd>↓</kbd> | Pan in Space |
| <kbd>=</kbd> / <kbd>-</kbd> / <kbd>0</kbd> | Zoom in, out or reset |
| <kbd>D</kbd> | Detach |

In Space, drag a title to move a pane or its bottom right corner to resize it. The [terminal leader](configuration.md#key-bindings) is independent of the desktop leader.

Graphical apps accept clicks and typing. The viewer draws them with colored blocks. For a sharper focused app in tiled mode, try `RATSPACE_TUI_GRAPHICS=kitty ratspace attach --tui work` in a compatible terminal.

## Open a remote desktop

Install matching Ratspace versions on both machines. Set up [P2P](#pair-devices) or check that `ssh bee ratspace --version` works without a prompt. Ratspace uses your SSH config and keys.

```sh
ratspace attach bee:work
```

The host starts `work` if needed. Each viewer has its own focus and camera. Typing goes to the same live programs. Detach with <kbd>Super</kbd>+<kbd>D</kbd>. You can return through [Sessions](sessions.md).

## Import a workspace

From a Ratspace terminal on your laptop, run the following command.

```sh
ratspace workspace import bee:work
```

Each remote tab appears alongside yours. Move panes between local tabs, [connect components](components.md#connect-panes) and follow notifications from either machine. Moving an imported pane leaves the host's tabs alone.

To share in both directions, run `ratspace workspace import thinkpad:personal` on bee. Each side shares only its own panes.

- Press <kbd>Super</kbd>+<kbd>Q</kbd> on a remote pane. Choose <kbd>R</kbd> to remove it locally or <kbd>C</kbd> to close it on the host.
- A disconnected pane dims while Ratspace retries. If the host replaced the session, disconnect and import it again.
- Open [Remotes](components.md#remotes) with <kbd>Super</kbd>+<kbd>C</kbd> to manage connections. Press <kbd>N</kbd> to enter a target like `bee:work`.

## Pair devices

Run `ratspace pair` on bee. On the laptop, run the printed `ratspace join` command. The invitation and QR code expire after five minutes or one use.

> Pair only devices you control. Either device can read screens, type and run programs in your sessions. Keep the invitation private.

Use `ratspace devices` to list trusted machines and `ratspace devices --revoke thinkpad` to cut access from a device. A paired name takes precedence over an SSH alias with the same name.

## Share text or a port

Clipboard sharing starts off. Enable it on the host with `ratspace -s work workspace clipboard on` and on the laptop with `ratspace workspace clipboard on --target bee:work`. New clipboard text flows both ways. Use `off` on either side to stop.

To reach a web server running on bee, allow the port on bee for P2P with `ratspace allow-port thinkpad 3000`. SSH uses the server's forwarding policy. On the laptop, run the following commands while the workspace is imported.

```sh
ratspace workspace forward bee:work 3000 --local 8080
# Open http://127.0.0.1:8080, then stop forwarding
ratspace workspace forward bee:work 3000 --local 8080 --stop
```

The listener closes on disconnect. Remove the P2P grant with `ratspace allow-port thinkpad 3000 --remove` on bee.
