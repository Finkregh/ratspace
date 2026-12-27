# Remotes

You can use the same remote session three ways. [Mix remote and local panes](#work-with-local-and-remote-panes), [connect from a terminal](#work-in-an-ssh-terminal) or [use the full graphical desktop](#work-on-the-full-remote-desktop).

In `server:work`, replace `server` with your SSH alias or paired device name and `work` with your session name.

## Work with local and remote panes

Import a pane, a tab or a whole workspace into your current desktop. For example, keep server logs beside your local editor.

Open [Remotes](components.md#remotes) with <kbd>Super</kbd>+<kbd>C</kbd>. Pick a machine or press <kbd>N</kbd> and enter `server:work`. Use <kbd>Enter</kbd> to browse, <kbd>I</kbd> to import and <kbd>Esc</kbd> to go back.

<div data-remote-demo="import"></div>

Install [Ratspace](README.md) on both machines. [Pair them](#pair-devices) or set up SSH to connect without a prompt.

<details>
<summary>Import from the CLI</summary>

```sh
ratspace workspace browse server:work
ratspace workspace import server:work --pane pane-2
ratspace workspace import server:work --tab 1
ratspace workspace import server:work
```

Use the IDs from `browse`. To share in the other direction, run `ratspace workspace import laptop:personal` on the server. Each side shares only its own panes.

</details>

<details>
<summary>Manage imported panes</summary>

- Move a pane or [connect a component](components.md#connect-panes) locally. The programs keep running on the server.
- Press <kbd>Super</kbd>+<kbd>Q</kbd> and choose <kbd>R</kbd> to remove locally or <kbd>C</kbd> to close on the server.
- Offline panes dim while Ratspace retries. In Remotes, select the connection and press <kbd>R</kbd> to retry or <kbd>D</kbd> to disconnect. If the session was replaced, import it again.

</details>

### Use components with remote panes

Focus an imported pane and press <kbd>Super</kbd>+<kbd>C</kbd>. [Explorer](components.md#explorer) opens the server's directory. [Processes and ports](components.md#processes-and-ports) and [Costs](components.md#costs) inspect the server too.

[Notifications](notifications.md) stays on your desktop. You can switch tabs, wait for a remote agent to ask for attention and jump back from its banner.

## Work in an SSH terminal

Use the remote session in any terminal. Only the server needs Ratspace. Skip `ratspace open` if the [session](sessions.md) is already running.

<div data-remote-demo="ssh"></div>

```sh
ssh server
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

## Work on the full remote desktop

Use Ratspace on your laptop to see all the server's tabs, panes and graphical apps. Your local tabs stay separate.

On your laptop, select `work` in [Remotes](components.md#remotes) and press <kbd>a</kbd>. Or run this from a local terminal.

```sh
ratspace attach server:work
```

<div data-remote-demo="attach"></div>

Press <kbd>Super</kbd>+<kbd>D</kbd> to **detach**. Your programs keep running on the server. Run the same command to come back. Ratspace starts `work` if needed.

## Pair devices

Run `ratspace pair` on the server, then run the printed `ratspace join` command on your laptop. The invitation expires after one use or five minutes.

> Pair only devices you control. Either device can read screens, type and run programs. Keep the invitation private.

List trusted devices with `ratspace devices`. Revoke access with `ratspace devices --revoke laptop`. Paired names take priority over SSH aliases.

## Share text or a port

After importing a pane, tab or workspace, select `server:work` in [Remotes](components.md#remotes) on your laptop.

### Share clipboard text

Clipboard sharing is off by default. Enable it on both machines to copy text on one and paste it on the other.

1. On the server, run `ratspace -s work workspace clipboard on`.
2. On your laptop, press <kbd>c</kbd> in Remotes or run `ratspace workspace clipboard on --target server:work`.

Only newly copied text is shared, up to 128 KiB at a time. Press <kbd>c</kbd> again or use `off` on either machine to stop.

### Forward a port

Say your dev server listens on port `3000`. Forward it to port `8080` on your laptop to open the app in your local browser.

<div data-remote-demo="port"></div>

1. For P2P, run `ratspace allow-port laptop 3000` on the server. SSH uses the server's forwarding policy.
2. On your laptop, press <kbd>f</kbd> in Remotes and enter `8080:3000` (local port first).
3. Open `http://127.0.0.1:8080`. The forwarded port is only available on your laptop.

To stop forwarding, press <kbd>s</kbd> and enter `8080`, or disconnect. To revoke P2P access to the port, run `ratspace allow-port laptop 3000 --remove` on the server.

For the implementation, see [Session architecture](session-architecture.md).
