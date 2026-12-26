# Getting started

Run terminals and graphical apps side by side on Linux.

## Install Ratspace

**Cargo** (Rust 1.101 or newer)

```sh
cargo install ratspace --features tty
```

**[Release binary](https://github.com/orhun/ratspace/releases)** (x86-64 Linux, when available)

```sh
curl -fsSLO https://ratspace.io/install.sh && sh install.sh
export PATH="$HOME/.local/bin:$PATH"
```

<details>
<summary>Build from source</summary>

```sh
cargo install --git https://github.com/orhun/ratspace --features tty ratspace
```

</details>

## Run Ratspace

Run `ratspace` on your desktop or from a Linux console (TTY).
Press <kbd>Super</kbd>+<kbd>D</kbd> to detach from your [session](sessions.md). Run `ratspace attach` to return.

## Try it out

Hold <kbd>Super</kbd> (the Windows key) for shortcuts. You can [change this key](configuration.md#key-bindings).

1. Run `firefox`. Press <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>Enter</kbd> to switch between Firefox and its shell.
2. Split with <kbd>Super</kbd>+<kbd>N</kbd>. Move between panes with <kbd>Super</kbd>+<kbd>H</kbd> and <kbd>Super</kbd>+<kbd>L</kbd>.
3. Press <kbd>Super</kbd>+<kbd>C</kbd> and choose Explorer. Select `README.md` and press <kbd>p</kbd> to preview it.
4. Press <kbd>Super</kbd>+<kbd>Space</kbd> to drag panes around. Press it again to tile them.

<div id="walkthrough">

[Play the interactive walkthrough](https://ratspace.io/demo/guide.html)

</div>
