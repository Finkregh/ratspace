# Build a component

A component is a Rust program that draws a [Ratatui](https://ratatui.rs/) interface
in its own pane. In this guide, you'll build one that shows the filename
you select in [Explorer](components.md#explorer).

## 1. Start with the counter

With Rust and Cargo installed, run these commands in a Ratspace terminal.

```sh
ratspace component new my-panel
cd my-panel
ratspace component run .
```

<details>
<summary>Ratspace can't find the SDK?</summary>

If you installed a release binary, run these commands instead. Keep the
checkout around. Cargo uses it to build your panel.

```sh
git clone --depth 1 https://github.com/orhun/ratspace
ratspace component new my-panel --sdk ratspace/crates/ratspace-component
cd my-panel
ratspace component run .
```

</details>

Click the [ratcn](https://ratcn.com/) button or press <kbd>Enter</kbd>.
The count should go up. Note the pane ID printed in the terminal, such as `pane-2`.

## 2. Listen for a file

From `my-panel`, replace `src/main.rs` with the code below. The SDK includes Ratatui and ratcn.

```rust
use ratspace_component::prelude::*;

const FILE: Port<String> = Port::state("file");

#[derive(Default)]
struct Selection(String);

impl Component for Selection {
    fn ports(&self) -> Ports {
        Ports::new().input(FILE)
    }

    fn message(&mut self, message: &PortMessage) -> bool {
        let Ok(Some(path)) = FILE.read(message) else { return false };
        self.0 = path.rsplit('/').next().unwrap_or_default().to_owned();
        true
    }

    fn render(&mut self, buffer: &mut Buffer) {
        let text = if self.0.is_empty() {
            "Select a file in Explorer"
        } else {
            &self.0
        };
        Paragraph::new(text).render(buffer.area, buffer);
    }
}

fn main() -> std::io::Result<()> {
    run(Selection::default())
}
```

`ports` declares the input. When a path arrives, `message` keeps the filename and
returns `true` so Ratspace calls `render` again.

## 3. Connect Explorer

Return to the same terminal in `my-panel`. Reload your pane and open Explorer.

```sh
ratspace component run .
ratspace component run explorer
```

Your panel should now say **Select a file in Explorer**. Connect the two
panes using the IDs printed above. Put Explorer first and your panel second.

```sh
ratspace component connect pane-3 pane-2
```

Select `Cargo.toml` in Explorer, then `Cargo.lock`. The filename in your panel
should change immediately. You can also [draw the connection in Space](components.md#connect-panes).

If the filename stays the same, check the IDs with `ratspace pane list` and the
connection with `ratspace component inputs pane-2`.

## Connect panes and share data

A port is a named input or output. Both ends must agree on its name, kind and data type.

| Kind | What the receiver gets | Example |
| --- | --- | --- |
| State | The current value on connect, then changes | Explorer's selected file |
| Signal | Each action after connecting | Watcher reports a save |
| Stream | New chunks as they arrive | Runner's command output |

To publish a path, declare `Ports::new().output(FILE)` and call `FILE.send(&path)?`.
The [meter example](../../crates/ratspace-component/examples/meter.rs) shows
all three kinds, including how to clear data when a pane disconnects.

See [built-in inputs and outputs](components.md#how-panes-share-updates),
[CLI examples](api.md#component-ports) and the [port protocol](protocol.md#component-ports).

## Read local and remote inputs

Read from the linked pane's directory, even when the pane is
[on another machine](remotes.md#import-into-your-current-desktop).
Run these calls on a worker so the UI stays responsive.

```rust
for input in workspace::inputs()? {
    let status = input.git().status()?;
    eprintln!("{} changed files", status.changes.len());
}
```

| Call | Result |
| --- | --- |
| `input.read_dir(".")?` | Files and directories |
| `input.read_file("Cargo.toml")?` | File bytes |
| `input.git().diff()?` | Unstaged patch |

Remote reads are off by default. Enable only what you need in the source
machine's [configuration](configuration.md), then run `ratspace reload`.

```toml
[components]
remote_reads = ["git-status", "git-diff", "read-file", "read-dir"]
```

Use relative paths without symlinks or `..`. Check `truncated` on listings,
files and status results over 512 KiB. For larger files, use `read_file_stream`.

## Run an approved command

To let a component call `input.exec("cargo", ["test"])?`, add this rule
on the machine running the tests. Use the path from `command -v cargo`,
then run `ratspace reload`.

```toml
[[components.commands]]
name = "cargo"
executable = "/usr/bin/cargo"
args = ["test"]
```

Commands are off by default. The name and arguments must match exactly,
even locally. Only approve commands you trust connected viewers to run
as your user. For example, `cargo test` can execute project code.

Use `input.exec_stream` or `input.git().diff_stream` for live output. Return an error
from the callback to cancel. [See limits and output formats](protocol.md#source-queries).

## Run a component on the source machine

If your component needs direct access to a remote project, install its binary
there. Register it in that machine's config and run `ratspace reload`.

```toml
[components.registered.git-panel]
executable = "/home/me/.local/bin/git-panel"
placement = "source"
```

From your desktop, use the imported pane's local ID.

```sh
ratspace component run @git-panel --pane pane-2
```

Trusted viewers can launch this binary with your permissions. To include it
in your picker, register the same name locally with `placement = "source"`.

## Development tips

- Run `cargo run` to preview the UI in a terminal. Test connections inside Ratspace.
- Use `eprintln!` for logs. Ratspace uses stdin and stdout to talk to your component.
- Return `true` from `event`, `message` or `tick` when the pane needs a redraw.
- Use `ratspace_component::run_with_events` to send results from a worker to the UI.
- Add `--scope workspace` to keep your component open when its last source closes.
- Save settings with `snapshot_config` and `restore_config`. Leave out secrets and validate imported values.
- Only launch components you trust. They run with your user's permissions.
