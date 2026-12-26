# Comparison

Ratspace brings terminals, graphical apps and coding tools together on a Wayland desktop.

![Ratspace sits where coding workspaces, terminal workspaces and Wayland desktops overlap.](comparison.svg)

## Coding workspaces

Suppose a coding agent is fixing a bug you can see in the browser.

| Tool | Where you work | What you can do |
| --- | --- | --- |
| Ratspace | Linux desktop or window | Send a Firefox screenshot from [Window Capture](components.md#window-capture) to [Prompt Builder](components.md#prompt-builder) and review the fix in [Diff](components.md#diff) |
| [Terminal Graph](https://terminalgraph.com/) | A canvas on macOS | Connect terminal and browser nodes and let an agent control them over MCP |
| [cmux](https://cmux.com/) | Split panes and vertical tabs | Keep an agent chat beside Chromium and see which tab needs attention |
| [Warp](https://www.warp.dev/terminal) | A terminal with a code editor | Review the agent's changes and send comments back for another pass |
| [Wave Terminal](https://www.waveterm.dev/) | A terminal workspace | Open a web view beside a shell and edit files in the same workspace |

## Terminal workspaces

| Tool | Pane contents | Reattach |
| --- | --- | --- |
| Ratspace | Terminals, Wayland apps and [Ratatui components](components.md) | [Locally](sessions.md) |
| [Rex](https://www.superlogical.com/rex/docs/what-is-rex) | Terminal blocks on a Rex server | SSH or Tailscale |
| [Herdr](https://herdr.dev/) | Terminals and coding agents | Locally or over [SSH](https://herdr.dev/core/) |
| [Zellij](https://zellij.dev/documentation/cli-actions.html#detach) | Terminals and [Wasm plugins](https://zellij.dev/documentation/plugins.html) | Terminal or [browser](https://zellij.dev/documentation/web-client.html) |
| [tmux](https://github.com/tmux/tmux/wiki/Getting-Started#attaching-and-detaching) | Terminals | `tmux attach` on the host |

## Platforms

| Workspace | Session host | Mobile access |
| --- | --- | --- |
| Ratspace | Linux (Wayland or [headless](sessions.md#run-without-a-display)) | iOS and Android planned |
| [Rex](https://www.superlogical.com/rex/docs/what-is-rex) | macOS, Linux, FreeBSD, Windows | iPhone and iPad |
| [Herdr](https://herdr.dev/core/) | macOS, Linux, Windows | [iPhone, iPad and Android](https://herdr.dev/mobile/) via SSH |
| [Zellij](https://zellij.dev/documentation/installation.html) | Linux, macOS, Windows | [Web client](https://zellij.dev/documentation/web-client.html) |
| [tmux](https://github.com/tmux/tmux) | Linux, macOS, BSD and other Unix systems | SSH app |

## Wayland desktops

| Desktop | Run `firefox` in a shell | Layout |
| --- | --- | --- |
| [Ratspace](./#try-it-out) | Switch between Firefox and its shell in one pane | Tiles or free placement in Space |
| [Sway](https://swaywm.org/) | Separate window | Splits, stacks or tabs |
| [Hyprland](https://wiki.hypr.land/configuring/layouts/) | Separate window | Dwindle, master, scrolling or monocle |
| [niri](https://github.com/niri-wm/niri) | New column by default | Horizontal scrolling |
