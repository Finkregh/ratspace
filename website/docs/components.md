# Components

Components are interactive panes. For example, you can connect Explorer to
Preview to read files as you browse a project. Built-in components ship with Ratspace.

<div class="component-grid">
<section>

## Open a component

Press <kbd>Super</kbd>+<kbd>C</kbd> to open the picker. Search with <kbd>/</kbd>
or browse with <kbd>j</kbd> and <kbd>k</kbd>. Press <kbd>Enter</kbd> or click a
component to open it beside the focused pane.

</section>

[![Component picker with Explorer selected](../components/picker.png)](../components/picker.png)

<section>

## Connect panes

In Space, hover over the middle of a pane's edge. Drag **⊕** to a component.
Repeat to disconnect, or press <kbd>Esc</kbd> to cancel.

You can link several panes. When the last one closes, only components in
the workspace view stay open.

</section>
</div>

## Work with an agent

### Window Capture

Open Window Capture from a graphical app. Use <kbd>←</kbd> and <kbd>→</kbd>
to pick a linked window, then press <kbd>Enter</kbd> to save a PNG. Captures
stay in `$XDG_CACHE_HOME/ratspace/captures` (usually `~/.cache/ratspace/captures`).

### Prompt Builder

Open Prompt Builder from the agent's terminal. Connect Explorer for the selected
file, Window Capture for a screenshot or another terminal for its visible output.

1. Type your request. Press <kbd>Tab</kbd> to choose a linked terminal or publish only.
2. Press <kbd>Enter</kbd> to review the file and terminal excerpts and local PNG paths.
3. Press <kbd>Esc</kbd> to edit or <kbd>Enter</kbd> to publish and paste. Submit in the agent terminal yourself.

The agent needs access to the image path. Check for private text before sharing.
The reviewed prompt is available to connected components on the `prompt` port.

### Diff

Review local Git changes against HEAD, including staged edits and untracked files.
Press <kbd>[</kbd> or <kbd>]</kbd> to switch files and <kbd>Esc</kbd> to open the list.
Connect Explorer to follow a changed file as you select it.

## Explore a project

<div class="component-grid">
<section>

### Explorer

[![Explorer showing Git changes in a project tree](../components/explorer.png)](../components/explorer.png)

Press <kbd>Super</kbd>+<kbd>E</kbd> to browse the terminal's current directory. Try `cd src` in
the terminal. Explorer follows along. Press <kbd>c</kbd> to see changes and <kbd>d</kbd>
to view a diff.

</section>
<section>

### Preview

[![Preview rendering a Markdown checklist and table](../components/preview.png)](../components/preview.png)

Press <kbd>p</kbd> on a file in Explorer. Preview follows your selection and reloads
the file when it changes. It supports plain text, Markdown and JSON.

</section>
<section>

### Artifacts

[![Artifacts listing recently changed files and their sizes](../components/artifacts.png)](../components/artifacts.png)

Find the files a build or agent just changed. Artifacts lists modified and
untracked files, newest first. Press <kbd>Enter</kbd> to preview one.

</section>
<section>

### Worktrees

[![Worktrees showing Git branches and checkout paths](../components/worktrees.png)](../components/worktrees.png)

Select a Git worktree and press <kbd>Enter</kbd> to open a terminal there in a new
tab. Your current checkout stays on the same branch.

</section>
</div>

## Monitor your workspace

Press <kbd>Tab</kbd> in any of these components to switch between the linked panes
and the whole workspace. Press <kbd>Enter</kbd> on a row to focus its pane.

<div class="component-grid">
<section>

### Activity

[![Activity showing an approval request and build progress](../components/activity.png)](../components/activity.png)

Press <kbd>Super</kbd>+<kbd>A</kbd> to see which tasks need your attention. Activity shows
[status reports](api.md#program-status) with blocked tasks first. For an explicit
[approval request](api.md#ask-for-approval), press <kbd>Enter</kbd> to review,
then <kbd>y</kbd> to approve or <kbd>n</kbd> to deny. Other reports only take you to the source pane.

</section>
<section>

### Costs

[![Costs showing a session breakdown and token counts](../components/costs.png)](../components/costs.png)

Track Codex and Claude Code sessions from local logs. **≈** marks an estimate.
For other tools, [report session totals](api.md#session-costs).

</section>
<section>

### Processes and ports

[![Processes showing process IDs, state and memory use](../components/processes.png)](../components/processes.png)

See the processes a command started and their memory use. Press <kbd>p</kbd>
to switch between processes and sockets. Press <kbd>r</kbd> to refresh.

</section>
<section>

### Open directly in Ports

[![Ports showing Python services listening on localhost](../components/ports.png)](../components/ports.png)

Press <kbd>Super</kbd>+<kbd>P</kbd> to start in the ports view. With Firefox in
front, you'll see its connections. Switch to the terminal to see the shell's services.

</section>
</div>

## Sessions

[![Sessions showing live and saved desktops](../components/sessions.png)](../components/sessions.png)

[Switch sessions](sessions.md#switch-sessions) without opening another window.
Choose a detached desktop to reconnect or a saved one to restore its layout.

## Create a component

Run these commands in a Ratspace terminal to open a counter you can click.

```sh
"$RATSPACE_BIN" component new my-panel
"$RATSPACE_BIN" component run my-panel
```

[Build your own component](component-sdk.md) with Ratatui and [ratcn](https://ratcn.com/).
