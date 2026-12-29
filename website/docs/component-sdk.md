# Build a component

A native component runs as a separate program. Ratspace sends it input and
displays the cells it draws with Ratatui. There's no shell or PTY in the pane.

## Run the counter

In a Ratspace terminal, create a project from the
[counter example](../../crates/ratspace-component/examples/counter.rs).
If you installed a release binary, clone [Ratspace](https://github.com/orhun/ratspace)
and add `--sdk /path/to/ratspace/crates/ratspace-component` to the first command.

```sh
"$RATSPACE_BIN" component new my-panel
"$RATSPACE_BIN" component run my-panel
```

Click the button or press <kbd>Enter</kbd>. Try changing its label in `my-panel/src/main.rs`,
then run the second command again. The counter resets in the same pane.
If the build fails, the previous version keeps running.

To try the component in a regular terminal, run `cargo run` inside `my-panel`.
Press <kbd>Ctrl</kbd>+<kbd>C</kbd> to exit the preview.

The generated project uses the SDK in your checkout. Keep that directory in place.

> Only run components you trust. They have the same permissions as your shell.

## Draw a widget

Replace `my-panel/src/main.rs` with this example. It combines a Ratatui
paragraph with a [ratcn](https://ratcn.com/) progress bar.

```rust
use ratspace_component::prelude::*;

struct Build;

impl Component for Build {
    fn render(&mut self, buffer: &mut Buffer) {
        let [title, bar] =
            Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(buffer.area);
        Paragraph::new("Building Ratspace").bold().render(title, buffer);
        ProgressWidget::new(0.75).render(bar, buffer);
    }
}

fn main() -> std::io::Result<()> {
    run(Build)
}
```

| Method | When to use it |
| --- | --- |
| `render` | Draw the pane. The SDK sends only changed cells. |
| `event` | Handle keyboard, mouse, paste, focus and resize events. |
| `tick` | Check for updates between input events. |

Return `true` from `event` or `tick` to redraw. Mouse coordinates start at
`(0, 0)` in the pane's content area. A held key sends one `Press`, then `Repeat`
events. For interactive [ratcn](https://ratcn.com/) controls, see how
the counter pairs `render_into` with `handle_event`.

Call `workspace::set_title("README.md")?` when the selected file changes.
The caption appears next to the component name. Pass `""` to clear it.

For a native image, call `ratspace_component::protocol::draw_image` during each render. Reuse the same pixel `Arc` to skip unchanged image transfers. Omit the call to clear the image.

Use stderr for logs. The SDK uses stdin and stdout for its
[display protocol](protocol.md#display-protocol).

## Snapshot settings

To keep settings in a [snapshot](snapshots.md), implement these optional methods on `Component`.

```rust,ignore
fn snapshot_config(&self) -> serde_json::Value {
    serde_json::json!({ "compact": self.compact })
}

fn restore_config(&mut self, config: &serde_json::Value) {
    self.compact = config["compact"].as_bool().unwrap_or(false);
}
```

Use `ratspace_component::serde_json`. The SDK sends changes with the next draw, up to 16 KiB of JSON. Return `null` to clear settings. Restore runs before the first resize. Validate imported values, leave out secrets and ask before running commands.

## Connect panes and share data

A **port** is a named input or output. Connect two panes and Ratspace matches
ports with the same name, kind and type. Each message includes the source pane ID.

| Kind | Example | On connect |
| --- | --- | --- |
| State | Explorer's selected file | Receive the latest value |
| Signal | Refresh Explorer | Wait for the next action |
| Stream | Terminal output | Receive new chunks only |

Every pane exposes [program reports](api.md#program-status) as JSON. Subscribe to
`PROGRAM_STATUS` and `PROGRAM_USAGE` for current state or `PROGRAM_ATTENTION` and
`PROGRAM_COMPLETED` for new requests, errors and completions.

Try the [meter](../../crates/ratspace-component/examples/meter.rs) from a Ratspace
terminal in the repository. It counts bytes from each connected terminal and
publishes the total as state.

```sh
cargo build -p ratspace-component --example meter
ratspace component run ./target/debug/examples/meter
printf 'hello\n'
ratspace component signal "$RATSPACE_PANE" reset
```

Explorer and Diff publish the selected path on `file`. An empty path clears
the selection. Window Capture publishes a local PNG path on `screenshot`.
Diff shares a patch excerpt on `diff`. Prompt Builder publishes confirmed text on `prompt`. These ports use string state.

[Watcher](components.md#watcher) sends a JSON array on `changed`. [Runner](components.md#runner) streams text on `stdout` and `stderr` and signals `exit` with an `i64` code.

For native worker events, use `ratspace_component::run_with_events(create, on_event)`.
Pass the supplied `EventSender` to your worker. Its bounded queue blocks when full.
Return `true` from `on_event` to redraw. Stop the worker when `send` returns `false`.

To follow a file selection, declare a string input and handle it in your component.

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
        self.0 = path;
        true
    }

    fn render(&mut self, buffer: &mut Buffer) {
        Paragraph::new(self.0.as_str()).render(buffer.area, buffer);
    }
}

fn main() -> std::io::Result<()> {
    run(Selection::default())
}
```

- To send a selection, declare `Ports::new().output(FILE)` and call `FILE.send(&path)?`.
- Use `Port::<()>::signal("refresh")` for actions. Send `&()` for an empty payload.
- Use `Port::<u64>::stream("samples")` and `send_batch(&samples)` for frequent updates.
  Check `message.sequence` per source and port for gaps.
- To receive raw PTY bytes, add `.input(TERMINAL_OUTPUT)` and call
  `TERMINAL_OUTPUT.read(message)?` followed by `chunk.bytes()?`. Chunks can
  split UTF-8 characters and contain escape sequences or private text.
- For a custom Serde struct, implement `Payload` with a shared type name
  such as `const TYPE: &'static str = "build.result.v1";`. Handle decoding errors
  from `read` when the sender supplies invalid data.

Return `true` to redraw once per batch. Use `disconnected(&mut self, source: &str)`
to clear cached values for a removed or replaced source. Only live connections
deliver messages, even with `Scope::Workspace`.

`workspace::inputs()?` still returns directories, legacy `workspace::publish`
data and a `state` map. Use `Scope::current().snapshot()?` to inspect panes, apps
and tabs. Call `Scope::Workspace.activate()?` or `Scope::Pane.activate()?` to change scope.

See the [CLI examples](api.md#component-ports) and [wire format](protocol.md#component-ports).

## Read local and remote inputs

Use the same calls for local and [imported panes](remotes.md#import-into-your-current-desktop).
Ratspace runs them in the linked pane's directory on its machine. Call them
from a worker so the UI stays responsive.

```rust
for input in ratspace_component::workspace::inputs()? {
    let files = input.read_dir(".")?;
    let manifest = input.read_file("Cargo.toml")?;
    let status = input.git().status()?;
    let patch = input.git().diff()?; // Unstaged changes
}
```

On the source machine, enable only the remote reads you need and run
`ratspace reload`. All four are off by default.

```toml
[components]
remote_reads = ["git-status", "git-diff", "read-file", "read-dir"]
```

File and directory paths must be relative. Symlinks and `..` are rejected.
Check `truncated` on files, directory listings and Git status over 512 KiB.
Up to three reads run at once per host. Extra reads wait in a bounded queue.
Overlapping requests for the same listing, status or file share a read within a session.
To follow edits, connect [Watcher](components.md#watcher) to your component
and listen for its `changed` signal.

## Run an approved command

Commands are disabled by default, even for local inputs. On the machine
that owns the pane, add an exact command to `ratspace.toml` and run `ratspace reload`.

```toml
[[components.commands]]
name = "cargo"
executable = "/usr/bin/cargo"
args = ["test"]
```

Use the actual path to Cargo on that machine. Only approve commands you
trust connected viewers to run as your user. For example, `cargo test` can
execute code from the project. Changing the arguments requires a separate rule.

```rust
let tests = input.exec("cargo", ["test"])?;
if !tests.status.success() {
    eprintln!("{}", String::from_utf8_lossy(&tests.stderr));
}
```

To save a local log as the tests run, handle each block as it arrives.
Return an error to cancel.

```rust
use ratspace_component::workspace::Chunk;
use std::io::Write;

let mut log = std::fs::File::create("test.log")?;
let status = input.exec_stream("cargo", ["test"], |block| match block {
    Chunk::Stdout(bytes) => log.write_all(bytes),
    Chunk::Stderr(bytes) => std::io::stderr().write_all(bytes),
})?;
```

Use `input.git().diff_stream(callback)` for patches and
`input.read_file_stream(path, callback)` for larger files. Blocks can split a UTF-8 character.
Commands run for up to 60 seconds, two at a time per host. Check
`status.stdout_truncated` (8 MiB) and `status.stderr_truncated` (1 MiB).
File streams return `true` if the file exceeds 8 MiB.

## Run a component on the source machine

For a tool that needs the full repository, install its binary on the machine
that owns the pane. Register it in that machine's [config](configuration.md).

```toml
[components.registered.git-panel]
executable = "/home/me/.local/bin/git-panel"
placement = "source"
```

Run `ratspace reload` there. From your desktop, use the imported pane's local ID.

```sh
ratspace component run @git-panel --pane pane-2
```

The host starts its own copy in the pane's directory. Only the name travels
over the connection. Register only tools you trust, since connected viewers
can launch them with your user permissions. The default placement is `"local"`.

Register the same name locally to show it in the component picker. Set
`placement = "source"` on both machines to follow the selected pane.

## Give an agent a task

Try this prompt in an agent running inside Ratspace.

> Create a component with `"$RATSPACE_BIN" component new git-summary`.
> Edit its `src/main.rs` to show the current branch and changed file count.
> Run `"$RATSPACE_BIN" component run git-summary --json`, then use the returned
> pane ID with `"$RATSPACE_BIN" component inspect ID` to verify the result.

The CLI waits up to five seconds for the first frame. If it times out, check
`ratspace pane list` before retrying. The component may still be starting.

## Add a shortcut

In [your config](configuration.md), add a binding to the `keys` array
under `[bindings.multiplexer]`. If you don't have a `keys` array yet, copy it
from the [default config](../../crates/ratspace/config/ratspace.toml) to keep
the other shortcuts. Use the executable path from `component run --json`.

```toml
{ key = "u", action = "ToggleComponent", component = "/absolute/path/to/my-panel" },
```

Run `ratspace reload`, then press <kbd>Super</kbd>+<kbd>U</kbd> to toggle your component.
