# Workspace API and CLI

Ratspace starts its API when you open the desktop. You can use the CLI from
any shell on the same machine. To target a specific [session](sessions.md),
add `-s NAME` before the command.

If you use `cargo run`, substitute `"$RATSPACE_BIN"` for `ratspace` inside a pane.

## Find a pane

```sh
ratspace tab list
ratspace pane list
ratspace app list
```

Use the IDs from the lists in place of `pane-1` and `app-1`. IDs last until
Ratspace exits. You can also focus a tab by its number.

| To | Run |
| --- | --- |
| Switch to the second tab | `ratspace tab focus 2` |
| Reveal a terminal | `ratspace pane focus pane-1` |
| Save a window or terminal as a PNG | `ratspace screenshot app-1` or `ratspace screenshot pane-1` |
| Bring a window forward | `ratspace app focus app-1` |
| Fit the current tab in Space | `ratspace mode space --fit` |
| Tile the panes again | `ratspace mode multiplexer` |
| Inspect the current pane | `ratspace pane inspect` |
| Get the entire workspace | `ratspace workspace snapshot --json` |

## Drive a terminal

Start a command in a new tab, answer its prompt and read the result.

```sh
ratspace run --label greet -- sh -c 'echo "Name?"; read -r name; echo "Hello, $name!"'
ratspace send -b greet --submit Ada
ratspace wait greet --timeout 30
ratspace capture -b greet
```

You should see `Hello, Ada!`. The label lets you refer to the same command
after it exits. Use the pane ID if you plan to reuse the label.

- `send` types one line. Use `--submit` for <kbd>Enter</kbd> or `--key ctrl+c` for <kbd>Ctrl</kbd>+<kbd>C</kbd>.
- `wait` returns the command's exit code. A timeout leaves it running.
- `capture` reads visible text. If a graphical app covers the terminal,
  `send` and `capture` still target the terminal underneath.

[Use `run --resume`](sessions.md#resume-a-command) to
save the command and ask before running it again after a restart.

## Group windows by tab

Use a tab to keep related terminals and apps together. An app moves with
the shell that launched it.

### Move a window with the keyboard

Focus a pane and press <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>3</kbd> to move it
to tab 3 and follow it. Pick any number from 1 to 9. Ratspace creates the tab
if needed.

### Group panes from a script

Give commands the same `--tab` number to start them together.

```sh
ratspace run --tab 3 --label server -- python3 -m http.server --bind 127.0.0.1
ratspace run --tab 3 -- sh
```

Move the server without restarting it. You can also use a [pane or app ID](#find-a-pane)
instead of the label.

```sh
ratspace move server --tab 2
```

### Sticky panes

Press <kbd>Super</kbd>+<kbd>P</kbd> to pin the focused pane to every tab, including new ones. Press it again to keep it only here.

Each tab has its own layout. The same program stays open across tabs and appears once in Space. Closing a tab keeps shared panes alive. Closing the pane closes it everywhere.

```sh
ratspace pin pane-1 --tabs 1,3
ratspace pin pane-1 --all
ratspace unpin pane-1
```

### Group apps automatically

Find each app's Wayland `app_id` with `ratspace app list --json`. Map the
exact IDs to one tab, a list of tabs or `"*"` in [ratspace.toml](./#configuration).

```toml
[window_groups]
firefox = 2
discord = [1, 3]
spotify = "*"
```

Run `ratspace reload`. Firefox opens on tab 2, Discord shares tabs 1 and 3, and Spotify follows you everywhere. Rules apply to the first window opened from each shell. An explicit `--tab` takes priority.

## Snapshots

In Space, [save a workflow](snapshots.md) from the current tab or choose pane IDs.

```sh
ratspace snapshot save review --panes pane-1,pane-2
ratspace snapshot list
ratspace snapshot duplicate review second
ratspace snapshot restore second
ratspace snapshot delete second
```

## Native components

Open [Explorer and Diff](components.md#explore-a-project) beside the same pane.

```sh
ratspace component run explorer --pane pane-1
ratspace component run diff --pane pane-1
```

Use the two IDs printed above. If Explorer is `pane-2` and Diff is
`pane-3`, connect them with these commands.

```sh
ratspace component connect pane-2 pane-3
ratspace component inputs pane-3
```

Select a modified file in Explorer to see its patch in Diff. Run
`ratspace component disconnect pane-2 pane-3` to remove the link.

Use `ratspace component list` for all built-ins. Run `ratspace component run notifications`
to see the whole workspace or add `--pane pane-3` to follow one pane.

### Test on save

Open these from a project terminal. Replace the example pane IDs with the IDs printed by each command.

```sh
ratspace component run watcher --pane "$RATSPACE_PANE"
ratspace component run runner --pane pane-2
ratspace component run notifications --pane pane-3
ratspace component watch pane-3 stderr
```

In [Watcher](components.md#watcher), type `**/*.rs` and press <kbd>Enter</kbd> for Rust files. In Runner, type `cargo test` and press <kbd>Ctrl</kbd>+<kbd>A</kbd> to enable Auto-run. Save a Rust file to run the tests.

### Build a prompt

Open Prompt Builder from your agent terminal. Connect Window Capture from a browser
pane to the builder. Replace the example pane IDs with the ones printed by the CLI.

```sh
ratspace component run prompt-builder --pane pane-1
ratspace component run window-capture --pane pane-2
ratspace component connect pane-4 pane-3
```

Window Capture takes the first screenshot automatically. Now [review the prompt](components.md#prompt-builder).

### Component ports

In a project with a README, send its path to Explorer. Run these commands from
the same terminal. Explorer receives the selection as soon as it connects.

```sh
ratspace component state "$RATSPACE_PANE" file --text "$PWD/README.md"
ratspace component run explorer --pane "$RATSPACE_PANE"
ratspace component signal "$RATSPACE_PANE" refresh
```

Inspect a pane's ports and state, publish samples or follow one output.

```sh
ratspace component ports pane-1
ratspace component stream pane-1 samples '[12,15,19]' --type u64 --batch
ratspace component watch pane-1 samples
```

The first watch line describes the port and its latest state. Subsequent lines
are JSON notifications. Send more samples from another shell. To follow raw
terminal bytes, watch `terminal.output` **from a different pane**.

The first publish sets a terminal port's [type](protocol.md#component-ports).
Components declare their ports in the [SDK](component-sdk.md#connect-panes-and-share-data).

## Program status

Choose Notifications from the component picker. Run this in the original Ratspace terminal
and watch the build go from 37% to complete.

```sh
(
  ratspace status working "Compiling" --app cargo --progress 37
  sleep 3
  ratspace status done "Build complete"
)
```

Use `blocked` to request input, `error` to report a failure and `idle` to
mark a task as inactive. Track multiple tasks with `--id`.

```sh
ratspace status blocked "Deploy?" --id deploy --kind permission
ratspace status clear --id deploy
```

<kbd>Leader</kbd>+<kbd>A</kbd> visits approvals, questions, failures and completed tasks across tabs.
Add <kbd>Shift</kbd> to return. In [Codex](https://learn.chatgpt.com/docs/hooks) or
[Claude Code](https://code.claude.com/docs/en/hooks), a `PermissionRequest` hook can
report `blocked` and a `Stop` hook can report `done`.

Use `--session-id ID` to identify a run. Add `--resume PROGRAM ARGS...` last to offer
that command on restore. Ratspace asks before running it.

Outside Ratspace, pass `--pane pane-1` to choose a terminal.

### Ask for approval

A script can wait for a decision in [Notifications](components.md#notifications).

```sh
ratspace ask "Run the UI tests?" && npm test
```

Only approval returns success. Denying the request or losing the connection
stops the example before the tests run. To answer from another terminal,
get the request number from `ratspace pane inspect pane-1` and run
`ratspace answer pane-1 1 approve` or `ratspace answer pane-1 1 deny`.

## Session costs

[Costs](components.md#costs) reads local Codex and Claude Code logs.
If several Codex sessions share a directory, use `codex resume <session-id>`
to pick one. For other tools, report **cumulative** totals from their pane.

```sh
ratspace cost report --session-id review --usd 0.125 --input-tokens 500 --output-tokens 80
ratspace cost list
```

Each report replaces the previous totals for that session in that pane.
The CLI lists explicit reports only.

## Watch for changes

Run `ratspace events` and open a pane. You'll get the initial workspace,
then one JSON update per line. Use `ratspace timeline` for recent changes.

## Socket protocol

Add `--json` to a command for scripts. To use the API directly, see the
[JSON-RPC reference](protocol.md) or run `ratspace api list`.
