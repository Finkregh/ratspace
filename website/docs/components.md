# Components

Connect [Ratatui](https://ratatui.rs/) panes to terminals, apps or each other. Try them here with sample data.

<div class="component-start">
<section>

## Open a component

Press <kbd>Super</kbd>+<kbd>C</kbd>, search with <kbd>/</kbd> and press <kbd>Enter</kbd> to open your selection.

</section>
<section>

## Connect panes

In Space, drag **⊕** from a pane's edge to a component. A yellow dot follows each update.

Click **⊖** to pick up an end, then click another pane to reconnect or press
<kbd>Delete</kbd> to disconnect. You can also drag an end to another pane.
Press <kbd>Esc</kbd> or drop it in empty Space to keep the original connection.

</section>
</div>

<div id="component-picker">

[State](component-sdk.md#connect-panes-and-share-data) holds the latest value. A signal fires once. A stream delivers chunks as they arrive.

</div>

## Automate a project

### Watcher

Enter a glob, then press <kbd>Enter</kbd> to start or pause. Try `**/*.rs !**/generated/**`. Watcher follows the linked directory and respects `.gitignore` and `.ignore`.

<div class="component-demo" data-example="watcher"></div>

| Type | Input | Output |
| --- | --- | --- |
| State | Terminal directory | `root` · absolute path |
| Signal | Matching saves, grouped for 300 ms | `changed` · JSON array of paths |
| Workspace | Last change or watch error | [Activity](#activity) |

### Runner

Open Runner from Watcher. Type `cargo test` and press <kbd>Ctrl</kbd>+<kbd>A</kbd> to enable Auto-run. Save a Rust file to run the tests.

<div class="component-demo" data-example="runner"></div>

| Type | Input | Output |
| --- | --- | --- |
| Signal | `changed` or `run` with Auto-run on | `exit` · exit code |
| Stream | Command output | `stdout`, `stderr` · text chunks |
| State | `root` · directory | `latest` · stdout tail, `errors` · failure summary |
| Workspace | Run status | [Activity](#activity) |

<kbd>Enter</kbd> runs once. After a run, use <kbd>a</kbd> to toggle Auto-run, <kbd>t</kbd> for a timer, <kbd>h</kbd> for history or <kbd>e</kbd> to edit. <kbd>Esc</kbd> stops the command and turns off Auto-run and the timer.

## Work with an agent

### Window Capture

Choose a terminal or window with <kbd>←</kbd> or <kbd>→</kbd>. Press <kbd>Enter</kbd> to share a PNG. Press <kbd>r</kbd> to crop, move with arrows and hold <kbd>Shift</kbd> to resize.

<div class="component-demo" data-example="window-capture"></div>

| Type | Input | Output |
| --- | --- | --- |
| Workspace | Linked app or terminal | Local PNG file |
| Signal | `capture` or `exit` after pressing <kbd>a</kbd> | At most one capture per second |
| State | Saved image | `screenshot` · PNG path |

Window Capture and Diff each keep the last eight automatic PNGs per pane. Manual captures stay in the Ratspace cache.

### Prompt Builder

Use <kbd>Ctrl</kbd>+<kbd>T</kbd> to cycle templates and <kbd>Ctrl</kbd>+<kbd>S</kbd> to save a draft. Use <kbd>Tab</kbd> to choose a terminal. Press <kbd>Enter</kbd> to review and again to paste. Submit the draft in the agent terminal.

<div class="component-demo" data-example="prompt-builder"></div>

| Type | Input | Output |
| --- | --- | --- |
| State | `file`, `screenshot`, `errors`, `latest`, `diff`, `text` | `prompt` · reviewed text |
| Workspace | Visible terminal text | Optional paste into a linked terminal |

Use placeholders like `{{errors}}` and `{{diff}}` to include only those inputs. Use `{{terminal}}` for visible output.

### Activity

Open with <kbd>Super</kbd>+<kbd>A</kbd>. Review [requests](api.md#ask-for-approval) with <kbd>Enter</kbd>, then approve with <kbd>y</kbd> or deny with <kbd>n</kbd>.

<div class="component-demo" data-example="activity"></div>

| Type | Input | Output |
| --- | --- | --- |
| Workspace | [Program status](api.md#program-status) | Progress and attention requests |
| API | `approval.request` | `approval.respond` · one decision |

### Diff

Connect two sources or press <kbd>b</kbd> to pin the current input before the next change. Press <kbd>g</kbd> for Git and <kbd>[</kbd> or <kbd>]</kbd> to switch files.

<div class="component-demo" data-example="diff"></div>

| Type | Input | Output |
| --- | --- | --- |
| Git | Working tree and HEAD | Live patch |
| State | `file`, `text`, `latest` | `diff` · patch excerpt, `file` · Git selection |
| State | `screenshot` · PNG path | `screenshot` · highlighted changes, `diff` · pixel count |
| Signal | `refresh` | Recheck changes |

## Explore a project

### Explorer

Open with <kbd>Super</kbd>+<kbd>E</kbd>. Follow the shell's directory and press <kbd>p</kbd> on a file to open Preview.

<div class="component-demo" data-example="explorer"></div>

| Type | Input | Output |
| --- | --- | --- |
| State | File selection | `file` · selected path |
| Signal | <kbd>r</kbd> | `refresh` |

### Preview

Follow a linked file as it changes. Preview supports Markdown, JSON, text, patches and PNGs.

<div class="component-demo" data-example="preview"></div>

| Type | Input | Output |
| --- | --- | --- |
| State | `file`, `screenshot`, `diff` | Rendered file, image or patch |
| Signal | `refresh` | Reload from disk |

### Artifacts

Find recent edits, newest first. Press <kbd>Enter</kbd> to inspect a file.

<div class="component-demo" data-example="artifacts"></div>

| Type | Input | Output |
| --- | --- | --- |
| Git | Modified and untracked files | Open selection in Preview |

### Worktrees

Press <kbd>Enter</kbd> to open a shell in another checkout without switching branches.

<div class="component-demo" data-example="worktrees"></div>

| Type | Input | Output |
| --- | --- | --- |
| Git | Worktree paths | Terminal in the selected directory |

## Monitor your workspace

Press <kbd>Tab</kbd> in Activity, Processes or Costs to switch between connected panes and the whole workspace.

### Processes and ports

Press <kbd>p</kbd> to switch views or <kbd>Super</kbd>+<kbd>P</kbd> to open Ports directly.

<div class="component-demo" data-example="processes-and-ports"></div>

| Type | Input | Output |
| --- | --- | --- |
| System | Pane or app processes | Memory usage and sockets |
| Workspace | Selected row | Focus its pane or app |

### Costs

Track Codex and Claude Code sessions. **≈** marks an estimate.

<div class="component-demo" data-example="costs"></div>

| Type | Input | Output |
| --- | --- | --- |
| Workspace | Local logs and [cost reports](api.md#session-costs) | Spend and token counts |

## Sessions

[Switch desktops](sessions.md#switch-sessions) in the same window. Press <kbd>n</kbd> to create one or <kbd>F2</kbd> to rename it.

<div class="component-demo" data-example="sessions"></div>

| Type | Input | Output |
| --- | --- | --- |
| Workspace | Running or saved session | Attached or restored desktop |

## Create a component

```sh
"$RATSPACE_BIN" component new my-panel
"$RATSPACE_BIN" component run my-panel
```

[Build your own component](component-sdk.md) with Ratatui and [ratcn](https://ratcn.com/).
Learn how [state, signals and streams](component-sdk.md#connect-panes-and-share-data) work.
