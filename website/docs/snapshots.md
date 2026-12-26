# Snapshots

Save part of your Space and open a fresh copy whenever you need it.

1. Enter Space with <kbd>Super</kbd>+<kbd>Space</kbd>. Press <kbd>Super</kbd>+<kbd>S</kbd>.
2. Drag the crosshair over the **centers** of the panes you want.
3. Type a name on the dashed frame or keep the suggested name. Press <kbd>Enter</kbd> to save or <kbd>Esc</kbd> to cancel.

<div id="walkthrough" data-demo="snapshots">

[Watch the snapshot walkthrough](https://ratspace.io/demo/snapshots.html)

</div>

**Drag the dashed top edge** to move the group. Click its name to fit the group on screen. Move or resize a single pane and the frame follows it. Your saved copy stays unchanged.

## Manage snapshots

Press <kbd>Super</kbd>+<kbd>C</kbd> and choose **Snapshots**. Click a name or press <kbd>Enter</kbd> to open a fresh copy in a new tab. Your panes keep their sizes, relative positions and connections to other selected panes. If the original spot is busy, the copy appears to the right.

Press <kbd>n</kbd> to draw a new snapshot, <kbd>d</kbd> to duplicate one or <kbd>Delete</kbd> to remove it. Deleting a snapshot leaves its panes open.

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

Check the JSON before sharing. It can include paths, agent IDs, commands and prompt templates. Imported snapshots appear in the Snapshots component.
