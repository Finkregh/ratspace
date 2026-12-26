# Components

Components are native [Ratatui](https://ratatui.rs/) panes. Connect them to a terminal, an app or another component. Try the controls below each pane with sample data.

<div class="component-start">
<section>

## Open a component

Press <kbd>Super</kbd>+<kbd>C</kbd>. Use the arrows or <kbd>j</kbd> and <kbd>k</kbd> to move, <kbd>/</kbd> to search and <kbd>Enter</kbd> or <kbd>l</kbd> to open. Recent picks come first.

</section>
<section>

## Connect panes

In Space, drag **⊕** to a component. A yellow dot follows each update. Click **⊖** to pick up a link. Click another pane to reconnect, click empty space to disconnect or press <kbd>Esc</kbd> to cancel.

</section>
</div>

## How panes share updates

- **State** is the latest value, like the file selected in Explorer. A new connection gets it immediately.
- **Signal** is a one-time event, like a save. Only panes connected at that moment receive it.
- **Stream** delivers output as it arrives, like lines from a test run.
- **Workspace** means every pane in this session. Press <kbd>Tab</kbd> in Notifications, Processes or Costs to switch between connected panes and the workspace.

<div id="component-picker"></div>

## Automate a project

### Watcher

Type a pattern to see matching files. Try `**/*.rs !**/generated/**`. Press <kbd>Enter</kbd> to start watching or pause to edit. Watcher follows the connected directory and respects `.gitignore` and `.ignore`.

<div class="component-demo" data-example="watcher"></div>

### Runner

Open Runner from Watcher. Type a command or press <kbd>Tab</kbd> for presets. <kbd>Enter</kbd> runs it once.

**Auto-run** waits for the next save. Press <kbd>Ctrl</kbd>+<kbd>A</kbd> while editing or <kbd>a</kbd> after a run. Watcher groups saves until 300 ms of quiet. Runner starts on its `changed` signal or a connected `run` signal. While busy, it queues one rerun.

<div class="component-demo" data-example="runner"></div>

Press <kbd>t</kbd> after a run for a separate timer, <kbd>h</kbd> for history or <kbd>e</kbd> to edit. <kbd>Esc</kbd> stops the command and automation.

## Work with an agent

### Window Capture

Connect a terminal or app to capture it once. <kbd>Tab</kbd> changes targets, <kbd>Enter</kbd> captures again and <kbd>r</kbd> selects a region. Use arrows to move and hold <kbd>Shift</kbd> to resize.

<div class="component-demo" data-example="window-capture"></div>

Press <kbd>a</kbd> for auto-capture. It samples the connected pane for new output or window updates and responds to save, exit and `capture` signals. It keeps the last eight automatic PNGs.

### Prompt Builder

Connect an agent terminal and a source like Window Capture. Press <kbd>?</kbd> for examples (<kbd>F1</kbd> while typing) or <kbd>Ctrl</kbd>+<kbd>T</kbd> for templates. Try `Explain {{screenshot}}`. Review opens when every variable has a value.

<div class="component-demo" data-example="prompt-builder"></div>

Use <kbd>Tab</kbd> to pick the destination. <kbd>Enter</kbd> reviews a plain draft, then pastes the review without submitting. <kbd>Esc</kbd> returns to editing.

**Auto-publish** with <kbd>Ctrl</kbd>+<kbd>P</kbd> pastes and presses Enter once, immediately from review or when all inputs are ready. Check the target first. A shell may execute the text as commands.

### Notifications

See desktop messages, program reports and [approval requests](api.md#ask-for-approval). Press <kbd>Enter</kbd> to review an item or <kbd>s</kbd> to [change banner visibility and placement](notifications.md#visibility).

<div class="component-demo" data-example="notifications"></div>

### Diff

Press <kbd>c</kbd> for the file list and <kbd>d</kbd> for the selected patch. Use <kbd>[</kbd> and <kbd>]</kbd> to switch files.

<div class="component-demo" data-example="diff"></div>

Connect two files, text sources or screenshots to compare them. Press <kbd>b</kbd> to pin a baseline or <kbd>g</kbd> to return to Git.

## Explore a project

### Explorer

Follow the terminal's directory. Open a file with <kbd>Enter</kbd> or <kbd>p</kbd> to view text, Markdown or images in place. Press <kbd>Esc</kbd> to go back.

<div class="component-demo" data-example="explorer"></div>

Use <kbd>s</kbd> to sort by name or newest first, <kbd>c</kbd> for Git changes and <kbd>d</kbd> for a diff.

### Worktrees

Watch Git checkouts appear and disappear. Press <kbd>Enter</kbd> to open a terminal in another worktree.

<div class="component-demo" data-example="worktrees"></div>

## Monitor your workspace

### Processes and ports

Inspect memory and running processes. Press <kbd>p</kbd> to see which ports they use.

<div class="component-demo" data-example="processes-and-ports"></div>

### Costs

Track Codex and Claude Code token usage in the current session. Costs combines local estimates with [reported usage](api.md#session-costs).

<div class="component-demo" data-example="costs"></div>

## Snapshots

[Save a group of panes](snapshots.md) with <kbd>n</kbd>. Press <kbd>Enter</kbd> to open a fresh copy, <kbd>d</kbd> to duplicate it or <kbd>Delete</kbd> to remove it.

<div class="component-demo" data-example="snapshots"></div>

## Sessions

[Switch desktops](sessions.md#switch-sessions) in place. Press <kbd>n</kbd> to create one or <kbd>F2</kbd> to rename it.

<div class="component-demo" data-example="sessions"></div>

## Create a component

[Build your own component](component-sdk.md) with Ratatui and [ratcn](https://ratcn.com/). Learn how to [connect inputs and outputs](component-sdk.md#connect-panes-and-share-data).
