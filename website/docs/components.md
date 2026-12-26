# Components

Components are [Ratatui](https://ratatui.rs/) panes that share data with terminals, apps and each other. Try the demos below.

<div class="component-start">
<section>

## Open a component

Press <kbd>Super</kbd>+<kbd>C</kbd>. Browse with the arrows or search with <kbd>/</kbd>. Press <kbd>Enter</kbd> to open.

</section>
<section>

## Connect panes

In Space, drag **⊕** to a component. Yellow dots show updates. Click **⊖** to move a link. Click empty space to disconnect.

</section>
</div>

## How panes share updates

- **State** holds the latest value, such as a selected file.
- **Signals** announce events, such as a save, to current connections.
- **Streams** deliver continuous output, such as test logs.
- **Workspace** includes every pane in the session. In Notifications, Processes and Costs, <kbd>Tab</kbd> switches between connected panes and the workspace.

<div id="component-picker"></div>

## Automate a project

### Watcher

Try `**/*.rs !**/generated/**` to watch Rust files outside generated directories. <kbd>Enter</kbd> starts or pauses watching. Watcher respects `.gitignore` and `.ignore`.

<div class="component-demo" data-example="watcher"></div>

### Runner

Open Runner from Watcher. Type `cargo test` or pick a preset with <kbd>Tab</kbd>. <kbd>Enter</kbd> runs it once.

For **auto-run on the next save**, press <kbd>Ctrl</kbd>+<kbd>A</kbd> while editing or <kbd>a</kbd> after a run. <kbd>Esc</kbd> stops the command and automation.

<div class="component-demo" data-example="runner"></div>

### Wormhole

In Space, drag from the source to Wormhole, then from Wormhole to a terminal or app. The arrow points to the selected destination.

Try **Explorer → Wormhole → Firefox**. Select a PNG, press <kbd>Enter</kbd> in Wormhole, then <kbd>Ctrl</kbd>+<kbd>V</kbd> in Firefox. Your clipboard stays intact.

<div class="component-demo" data-example="wormhole"></div>

- Use <kbd>↑</kbd> and <kbd>↓</kbd> to pick a row, then <kbd>←</kbd> and <kbd>→</kbd> to change the source, destination or file. Terminals receive a draft.
- <kbd>p</kbd> toggles auto-paste. <kbd>Enter</kbd> focuses the app and pastes without submitting.
- <kbd>r</kbd> refreshes the terminal selection or visible text.
- <kbd>a</kbd> forwards new updates automatically. Try Watcher with `**/*.png`. For terminals, auto-send waits for a [completion report](api.md#program-status). <kbd>Esc</kbd> stops it.

With both options on, updates paste only while the app has focus. Otherwise, press <kbd>Ctrl</kbd>+<kbd>V</kbd> there to paste the latest update.

To enable auto-paste for new Wormholes, add this to [ratspace.toml](configuration.md).

```toml
[components.wormhole]
auto_paste = true
```

## Work with an agent

### Window Capture

Connect a pane for an instant screenshot. <kbd>Tab</kbd> switches targets, <kbd>Enter</kbd> captures again and <kbd>a</kbd> captures changes.

<div class="component-demo" data-example="window-capture"></div>

Press <kbd>r</kbd> to crop. Move with the arrows and hold <kbd>Shift</kbd> to resize.

### Prompt Builder

Connect an agent terminal and Window Capture. Type `Explain {{screenshot}}`. Review opens when all inputs are ready. Press <kbd>?</kbd> for examples or <kbd>Ctrl</kbd>+<kbd>T</kbd> for templates.

<div class="component-demo" data-example="prompt-builder"></div>

Choose a target with <kbd>Tab</kbd>. In review, <kbd>Enter</kbd> pastes a draft. **<kbd>Ctrl</kbd>+<kbd>P</kbd> submits once** when ready. Check the target first. A shell may execute the prompt.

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

## Create a component

[Build a component](component-sdk.md) with Ratatui and [ratcn](https://ratcn.com/), then [connect its inputs and outputs](component-sdk.md#connect-panes-and-share-data).
