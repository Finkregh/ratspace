# Snapshots

Save part of your Space and open a fresh copy whenever you need it.

1. Enter Space with <kbd>Super</kbd>+<kbd>Space</kbd>. Press <kbd>Super</kbd>+<kbd>S</kbd>.
2. Drag a rectangle over the **centers** of the panes you want. Type a name on the top edge and press <kbd>Enter</kbd>.
3. Press <kbd>Super</kbd>+<kbd>S</kbd> again. Click a snapshot or select it with the arrow keys and press <kbd>Enter</kbd>.

<div id="walkthrough" data-demo="snapshots">

[Watch the snapshot walkthrough](https://ratspace.io/demo/snapshots.html)

</div>

**Drag the dashed top edge** to move the group. Click its name to fit the group on screen. Move or resize a single pane and the frame follows it. Your saved copy stays unchanged.

Each restore opens a new tab. Your panes keep their sizes, relative positions and connections to other selected panes. If the original spot is busy, the copy appears to the right.

In the picker, press <kbd>d</kbd> to copy a saved snapshot under another name, <kbd>Delete</kbd> to remove it or <kbd>Esc</kbd> to cancel.

## What comes back?

Shells start in their saved directories. A missing directory falls back to a fresh shell. Ratspace asks before relaunching an app, a saved agent or a command started with `ratspace run --resume`.

Components reconnect with their settings. For example, Watcher can resume watching `**/*.rs` and Runner remembers `cargo test`. Press <kbd>Enter</kbd> to run once or <kbd>a</kbd> to enable auto-run. Timers start paused. Prompt Builder restores the template and waits for you to send it.

For the same running processes, open your [session](sessions.md). Snapshots don't contain terminal history, browser tabs or unsaved edits.

## Share a workflow

```sh
ratspace snapshot export review review.json
ratspace snapshot import review.json team-review
ratspace snapshot restore team-review
```

Check the JSON before sharing. It can include paths, agent IDs, commands and prompt templates. Importing only adds the snapshot to your picker.
