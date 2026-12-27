# Components

Components are [Ratatui](https://ratatui.rs/) panes that share data with terminals, apps and each other. Try the demos below.

<div class="component-start">
<section>

## Open a component

Press <kbd>Super</kbd>+<kbd>C</kbd>. Browse with the arrows or search with <kbd>/</kbd>. Press <kbd>Enter</kbd> to open.

</section>
<section>

## Connect panes

In Space, drag **⊕** from the sender to the receiver. Yellow dots show updates. Click **⊖** to move a link. Click empty space to disconnect.

</section>
</div>

## How panes share updates

- **State** holds the latest value, such as a selected file.
- **Signals** announce events, such as a save, to current connections.
- **Streams** deliver continuous output, such as test logs.
- **Workspace** includes every pane in the session. In Notifications, Processes and Costs, <kbd>Tab</kbd> switches between connected panes and the workspace.

<details id="component-ports">
<summary>Component inputs and outputs</summary>

| Component | Input | Output |
| --- | --- | --- |
| [Watcher](#watcher) | Directory and glob | Watched root and file changes (signal) |
| [Runner](#runner) | Root, file changes or run signal | Logs (streams), latest output, errors and exit signal |
| [Window Capture](#window-capture) | App, terminal or capture trigger | PNG screenshot |
| [Prompt Builder](#prompt-builder) | Files, screenshots, diffs, logs or text | Reviewed prompt |
| [Diff](#diff) | Git changes, files, text or screenshots | Patch or image comparison |
| [Explorer](#explorer) | Directory, file, screenshot, diff or refresh signal | Selected path and refresh signal |
| [Notifications](#notifications) | Alerts, reports and requests | Dismissals and replies |
| [Worktrees](#worktrees) | Git repository | Terminal in a worktree |
| [Processes and ports](#processes-and-ports) | Panes or workspace | Processes and listening ports |
| [Costs](#costs) | Usage reports | Token counts and cost estimates |
| [Snapshots](#snapshots) | Selected panes | Reusable workflow |
| [Sessions](#sessions) | Running and saved desktops | Attached session |
| [Remotes](#remotes) | SSH hosts and paired devices | Live panes, tabs or workspaces |

</details>

### Paste into a terminal or app

Drag from a component to the destination pane. **Window Capture** sends its current image immediately. **Prompt Builder** waits for review. In **Explorer**, **Diff**, **Runner** or **Watcher**, press <kbd>Ctrl</kbd>+<kbd>Y</kbd> to send the selection, patch, latest output or watched directory.

Terminals get a draft with file paths. Apps get text or the file through a private paste. If the app can't take focus, press <kbd>Ctrl</kbd>+<kbd>V</kbd> there.

<div id="component-picker"></div>

## Automate a project

### Watcher

Try `**/*.rs !**/generated/**` to watch Rust files outside generated directories. <kbd>Enter</kbd> starts or pauses watching. Watcher respects `.gitignore` and `.ignore`.

<div class="component-demo" data-example="watcher"></div>

### Runner

Open Runner from Watcher. Type `cargo test` or pick a preset with <kbd>Tab</kbd>. <kbd>Enter</kbd> runs it once.

For **auto-run on the next save**, press <kbd>Ctrl</kbd>+<kbd>A</kbd> while editing or <kbd>a</kbd> after a run. <kbd>Esc</kbd> stops the command and automation.

<div class="component-demo" data-example="runner"></div>

## Work with an agent

### Window Capture

Connect a pane for an instant screenshot. <kbd>Tab</kbd> switches targets, <kbd>Enter</kbd> captures again and <kbd>a</kbd> captures changes.

<div class="component-demo" data-example="window-capture"></div>

Press <kbd>r</kbd> to crop. Move with the arrows and hold <kbd>Shift</kbd> to resize.

### Prompt Builder

Connect an agent terminal and Window Capture. Type `Explain {{screenshot}}`. Review opens when all inputs are ready. Press <kbd>?</kbd> for examples or <kbd>Ctrl</kbd>+<kbd>T</kbd> for templates.

<div class="component-demo" data-example="prompt-builder"></div>

An output link takes priority. Use <kbd>Tab</kbd> to cycle targets or publish only. In review, <kbd>Enter</kbd> pastes a draft. **<kbd>Ctrl</kbd>+<kbd>P</kbd> submits once** to a terminal when ready. Check the target first. A shell may execute the prompt.

### Notifications

Review messages and [approvals](api.md#ask-for-approval) with <kbd>Enter</kbd>. Press <kbd>s</kbd> for [banner settings](notifications.md#visibility).

<div class="component-demo" data-example="notifications"></div>

### Diff

Review Git changes or compare two files, text sources or screenshots. <kbd>b</kbd> pins a baseline. <kbd>g</kbd> returns to Git.

<div class="component-demo" data-example="diff"></div>

## Explore a project

### Explorer

Browse the terminal's directory. <kbd>Enter</kbd> previews text, Markdown and images. <kbd>Esc</kbd> goes back. Use <kbd>c</kbd> for Git changes and <kbd>d</kbd> for a diff.

<div class="component-demo" data-example="explorer"></div>

### Worktrees

Press <kbd>Enter</kbd> to open a terminal in the selected Git worktree.

<div class="component-demo" data-example="worktrees"></div>

## Monitor your workspace

### Processes and ports

Check memory use. Press <kbd>p</kbd> to see which processes own each port.

<div class="component-demo" data-example="processes-and-ports"></div>

### Costs

Track Codex and Claude Code token usage, estimated costs and [reported totals](api.md#session-costs).

<div class="component-demo" data-example="costs"></div>

## Snapshots

[Save a group of panes](snapshots.md) with <kbd>n</kbd>. Press <kbd>Enter</kbd> to open a fresh copy.

<div class="component-demo" data-example="snapshots"></div>

## Sessions

[Switch desktops](sessions.md#switch-sessions) while your programs keep running.

<div class="component-demo" data-example="sessions"></div>

## Remotes

Press <kbd>n</kbd> to add a [remote machine](remotes.md) or <kbd>S</kbd> to show SSH aliases. Browse sessions, tabs and panes with the arrows. Press <kbd>Enter</kbd> on a pane to import it or jump to it if it's already here. Press <kbd>e</kbd> to [name and color the machine](remotes.md#give-a-machine-a-name-and-color).

Press <kbd>?</kbd> for shortcuts on the selected row. Try importing **server logs**, then give the server a name and color.

<div class="component-demo" data-example="remotes"></div>

## Create a component

[Build a component](component-sdk.md) with Ratatui and [ratcn](https://ratcn.com/), then [connect its inputs and outputs](component-sdk.md#connect-panes-and-share-data).
