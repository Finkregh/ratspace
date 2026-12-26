# Comparison

Ratspace combines a terminal multiplexer and a Wayland desktop for Linux.

![Ratspace combines terminal workspaces like tmux, Zellij, Rex and Herdr with a Wayland desktop like Sway, Hyprland and niri.](comparison.svg)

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
