# Remotes

Use the same session [from Ratspace](#from-ratspace) on your laptop or [from an SSH terminal](#from-an-ssh-terminal) on any machine.

## From Ratspace

Install [Ratspace](README.md) locally. Use [SSH](#open-the-full-remote-desktop) if you can log in without a prompt. For P2P, install Ratspace on both machines and pair them.

### Pair devices

Run `ratspace pair` on the server. Copy the full `ratspace join` command it prints and run it on your laptop. The invitation works once and expires after five minutes.

<div data-remote-demo="pair"></div>

> Pair only devices you control. Either device can read screens, type and run programs. Keep the invitation private.

List trusted devices with `ratspace devices`. Revoke access with `ratspace devices --revoke laptop`. Paired names take priority over SSH aliases.

### Open the full remote desktop

Press <kbd>Super</kbd>+<kbd>C</kbd> and choose [Remotes](components.md#remotes). Press <kbd>n</kbd> to save an SSH host like `user@server`, or enter `server:work` to open a session directly.

<kbd>S</kbd> shows or hides hosts from `~/.ssh/config`. Press <kbd>Enter</kbd> on a machine to list sessions. <kbd>Delete</kbd> forgets a saved host without changing your SSH config or disconnecting live panes.

If the server has no Ratspace binary, press <kbd>y</kbd> to copy your local build to `~/.local/bin/ratspace` over SSH or <kbd>Esc</kbd> to cancel. The server needs a compatible Linux system and libraries.

Press <kbd>a</kbd> to **attach**. You see the server's tabs, panes and graphical apps in a separate session. Your local desktop stays as you left it.

```sh
ratspace attach server:work
```

<div data-remote-demo="attach"></div>

Press <kbd>Super</kbd>+<kbd>D</kbd> to **detach**. If you attached from inside Ratspace, you return to your previous session. Your programs keep running on the server. Run the same command to come back.

### Import into your current desktop

Keep server logs beside your local editor. In [Remotes](components.md#remotes), expand a session to see its tabs and panes. Press <kbd>i</kbd> to import the selected item or <kbd>w</kbd> for the whole workspace. Press <kbd>Enter</kbd> on a ✓ pane to focus it.

<div data-remote-demo="import"></div>

Resizing an imported terminal also resizes programs like Zellij on the server. If someone is using the desktop directly on the server, their display sets the size.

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

#### Give a machine a name and color

Select any row on that machine and press <kbd>e</kbd>. Type a name, pick a color with <kbd>←</kbd> or <kbd>→</kbd> and press <kbd>Enter</kbd>. Its pane titles update immediately. Your SSH alias or paired device name stays the same.

#### Use components with remote panes

Focus an imported pane and press <kbd>Super</kbd>+<kbd>C</kbd>. [Explorer](components.md#explorer) opens the server's directory. [Processes and ports](components.md#processes-and-ports) and [Costs](components.md#costs) inspect the server too.

[Notifications](notifications.md) stays on your desktop. You can switch tabs, wait for a remote agent to ask for attention and jump back from its banner.

## From an SSH terminal

Only the server needs Ratspace. SSH in and attach to the session from your terminal. Skip `ratspace open` if the [session](sessions.md) is already running.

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

You can click and type in graphical apps rendered with colored blocks. If your terminal supports Kitty Unicode placeholders, try `RATSPACE_TUI_GRAPHICS=kitty ratspace attach --tui work` for a sharper view of the focused app. Space keeps using blocks.

</details>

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
