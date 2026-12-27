# Remotes

Keep a build running on **bee** and watch it from your **ThinkPad**. Bring just the logs into your desktop, [use a terminal](#inside-a-terminal) or [open the whole desktop](#open-a-remote-desktop).

## Import a workspace

Open [Remotes](components.md#remotes) with <kbd>Super</kbd>+<kbd>C</kbd>. Pick a machine or press <kbd>N</kbd> and enter `bee:work`. Use <kbd>Enter</kbd> to browse, <kbd>I</kbd> to import and <kbd>Esc</kbd> to go back.

<div data-remote-demo="import"></div>

Both machines need [Ratspace](README.md) for imports. Use a [paired device](#pair-devices) or an SSH alias that works without a prompt.

<details>
<summary>Import from the CLI</summary>

```sh
ratspace workspace browse bee:work
ratspace workspace import bee:work --pane pane-2
ratspace workspace import bee:work --tab 1
ratspace workspace import bee:work
```

Use the IDs from `browse`. To share in the other direction, run `ratspace workspace import thinkpad:personal` on bee. Each side shares only its own panes.

</details>

<details>
<summary>Manage imported panes</summary>

- Move a pane or [connect a component](components.md#connect-panes) locally. The programs keep running on bee.
- Press <kbd>Super</kbd>+<kbd>Q</kbd> and choose <kbd>R</kbd> to remove locally or <kbd>C</kbd> to close on bee.
- Offline panes dim while Ratspace retries. In Remotes, select the connection and press <kbd>R</kbd> to retry or <kbd>D</kbd> to disconnect. If the session was replaced, import it again.

</details>

## Inside a terminal

Only the server needs Ratspace. SSH in, start a [headless session](sessions.md) and attach. Skip `open` if the session is running.

<div data-remote-demo="ssh"></div>

```sh
ssh bee
ratspace open work --headless
ratspace attach work
```

Press <kbd>Alt</kbd>+<kbd>Space</kbd> to spread out your panes. Drag a title to move it. <kbd>Alt</kbd>+<kbd>D</kbd> detaches and leaves your programs running.

<details>
<summary>Terminal controls and graphics</summary>

| Hold <kbd>Alt</kbd> and press | Action |
| --- | --- |
| <kbd>N</kbd> / <kbd>T</kbd> / <kbd>C</kbd> | Split, open a tab or pick a component |
| <kbd>H</kbd> / <kbd>L</kbd> | Focus a pane |
| <kbd>1</kbd> to <kbd>9</kbd> | Switch tabs |
| <kbd>M</kbd> / <kbd>R</kbd> | Move or resize with arrows. Press <kbd>Enter</kbd> to finish |
| Arrow keys | Pan in Space |
| <kbd>=</kbd> / <kbd>-</kbd> / <kbd>0</kbd> | Zoom in, out or reset |

The [terminal leader](configuration.md#key-bindings) is independent of the desktop leader. Use `ratspace attach --tui work` to force terminal mode.

You can click and type in graphical apps rendered with colored blocks. For sharper graphics in a compatible terminal, try `RATSPACE_TUI_GRAPHICS=kitty ratspace attach --tui work`.

</details>

## Open a remote desktop

Run `ratspace attach bee:work` on your laptop or press <kbd>A</kbd> on a session in [Remotes](components.md#remotes). Ratspace starts `work` if needed.

<div data-remote-demo="attach"></div>

Each viewer controls its own focus and camera. Both type into the same programs. Detach with <kbd>Super</kbd>+<kbd>D</kbd>.

## Pair devices

Run `ratspace pair` on bee, then run the printed `ratspace join` command on your laptop. The invitation expires after one use or five minutes.

> Pair only devices you control. Either device can read screens, type and run programs. Keep the invitation private.

List trusted devices with `ratspace devices`. Revoke access with `ratspace devices --revoke thinkpad`. Paired names take priority over SSH aliases.

## Share text or a port

<div data-remote-demo="port"></div>

<details>
<summary>Open a remote dev server in your browser</summary>

For P2P, run `ratspace allow-port thinkpad 3000` on bee. SSH uses the server's forwarding policy.

While the workspace is imported, press <kbd>F</kbd> on the connection in Remotes and enter `8080:3000`. Open `http://127.0.0.1:8080` on your laptop.

Press <kbd>S</kbd> and enter `8080` to stop. Disconnecting also closes the listener. Remove the P2P grant with `ratspace allow-port thinkpad 3000 --remove`.

</details>

<details>
<summary>Share clipboard text both ways</summary>

Sharing starts off. Run `ratspace -s work workspace clipboard on` on bee. On your laptop, press <kbd>C</kbd> on the connection in Remotes or run `ratspace workspace clipboard on --target bee:work`. Use `off` on either side to stop.

</details>

For the implementation, see [Session architecture](session-architecture.md).
