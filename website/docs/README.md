# Getting started

Run terminals and graphical apps side by side on Linux.

## Install Ratspace

[Find a package for your distribution on Repology](https://repology.org/project/ratspace/versions).

**Cargo** (Rust 1.101 or newer)

```sh
cargo install ratspace
```

TTY support is on by default. Cargo needs the development libraries for libinput, libseat and libudev.

**[Release binary](https://github.com/orhun/ratspace/releases)** (x86-64 Linux, when available)

```sh
curl -fsSLO https://ratspace.io/install.sh && sh install.sh
export PATH="$HOME/.local/bin:$PATH"
```

<details>
<summary>Build from source</summary>

```sh
cargo install --git https://github.com/orhun/ratspace ratspace
```

To skip TTY support and keep P2P, add `--no-default-features --features p2p` to either Cargo command.

</details>

## Run Ratspace

Run `ratspace` on your desktop or from a Linux console (TTY). Press <kbd>Enter</kbd> to start.

## Try it out

Hold <kbd>Super</kbd> (the Windows key) for [shortcuts](configuration.md#key-bindings).

1. Run `firefox`. <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>Enter</kbd> switches between Firefox and its shell.
2. Split with <kbd>Super</kbd>+<kbd>N</kbd>. Switch panes with <kbd>Super</kbd>+<kbd>H</kbd> or <kbd>Super</kbd>+<kbd>L</kbd>.
3. Press <kbd>Super</kbd>+<kbd>C</kbd> and choose Explorer. Select `README.md` and press <kbd>p</kbd> to preview it.
4. Press <kbd>Super</kbd>+<kbd>Space</kbd> to arrange panes freely or return to tiles.

<div id="walkthrough">

[Play the interactive walkthrough](https://ratspace.io/demo/guide.html)

</div>

Detach with <kbd>Super</kbd>+<kbd>D</kbd> to keep your [session](sessions.md) running. Return with `ratspace attach`.
