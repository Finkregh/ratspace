# Changelog

### ratspace v0.4.0 🐀🌌

- **[Snapshots](https://ratspace.io/docs/snapshots.html)**: Press `Super+S` in Space and draw around panes to save a workflow. Move the group, open a fresh copy or share it as JSON.
- **[Components](https://ratspace.io/docs/components.html)**: Run tests on save with Watcher and Runner, review changes in Diff or send a screenshot from Window Capture to Prompt Builder. [Paste outputs](https://ratspace.io/docs/components.html#paste-into-a-terminal-or-app) directly into terminals and apps.
- **[Component picker](https://ratspace.io/docs/components.html#open-a-component)**: Press `Super+C` for recently used components. Explorer now includes previews and file sorting. Processes includes ports.
- **[Notifications](https://ratspace.io/docs/notifications.html)**: Review desktop messages, program reports and approval requests in one inbox. Press `Super+A` to jump to a pane that needs attention.
- **[Sessions](https://ratspace.io/docs/sessions.html)**: Every desktop gets a name. Rename or switch sessions from the picker. Use `Super+D` to detach. Closing the window stops the session by default.
- **[Pane shortcuts](https://ratspace.io/docs/configuration.html#key-bindings)**: Switching to an unused tab number opens an empty tab. `Super+Enter` opens a terminal and `Super+Shift+Enter` switches between an app and its shell. [Pin a pane](https://ratspace.io/docs/api.html#sticky-panes) across tabs with `Super+P`.
- **[Terminal](https://ratspace.io/docs/configuration.html#key-bindings)**: New panes inherit the current directory. Navigate scrollback in Vi mode, edit it with `Super+E` or Ctrl+click a file reference to open it in Explorer.
- **[Component SDK](https://ratspace.io/docs/component-sdk.html#connect-panes-and-share-data)**: Connect typed state, signals and streams. Components can render images and save settings in snapshots.
- **[Rendering](https://ratspace.io/docs/configuration.html#animations)**: Share frames through DMA-BUF on supported GPUs, skip hidden windows and copy only changed regions. Check the rendering path with `ratspace workspace stats`.

### ratspace v0.3.0 🐀🌌

- **[Persistent sessions](https://ratspace.io/docs/sessions.html)**: Start with `ratspace open work`, detach with `Super+D` and reconnect with `ratspace attach work`. Terminals, apps and components keep running on the same machine.
- **[Session recovery](https://ratspace.io/docs/sessions.html#restore-after-a-restart)**: After a reboot, `ratspace open work` restores your layout, directories and component connections. Ratspace asks before resuming agents and saved commands.
- **[Session picker](https://ratspace.io/docs/sessions.html#switch-sessions)**: Switch desktops, reload settings or delete sessions from the CLI or the Sessions component.
- **[Headless mode](https://ratspace.io/docs/sessions.html#run-without-a-display)**: Run a desktop without a display using `ratspace open work --headless`. On a [Linux console](https://ratspace.io/docs/#run-ratspace), `ratspace` now detects TTY mode automatically.
- **[Shortcuts](https://ratspace.io/docs/configuration.html#key-bindings)**: Super is the new default leader. Existing settings take precedence. Move a pane with `Super+Shift` and a tab number or [group apps automatically](https://ratspace.io/docs/api.html#group-windows-by-tab).
- **[Live config reload](https://ratspace.io/docs/configuration.html)**: Tune [animation timings](https://ratspace.io/docs/configuration.html#animations) and two-finger scrolling, then run `ratspace reload` without restarting your apps.
- **Wayland apps**: Child dialogs open in linked panes. Firefox extension popups stay inside the browser. Electron apps can detect the Wayland session.
- **[Components](https://ratspace.io/docs/components.html#open-a-component)**: Search with `/`, navigate with `hjkl` and see data travel along [connections](https://ratspace.io/docs/components.html#connect-panes). Built-ins launch from any directory.
- **Desktop**: The splash screen now accepts `Enter` and `q`. Terminal text and stars render faster. Apps with enhanced keyboard input can distinguish `Shift+Enter` from `Ctrl+Enter`.
- **[Website](https://ratspace.io/)**: Watch Ratspace launch from a TTY and try a [coding agent workflow](https://ratspace.io/#components) with connected components.
- **[Building from source](https://ratspace.io/docs/#install-ratspace)**: Ratspace now requires Rust 1.101 or newer.

### ratspace v0.2.0 🐀🌌

- **[Native components](https://ratspace.io/docs/components.html)**: Explorer, Preview, Activity, Costs, Processes, Ports, Artifacts and Worktrees.
- **[Connected workflows](https://ratspace.io/docs/components.html#connect-panes)**: Drag connections between panes and components to share live data.
- **[Component SDK](https://ratspace.io/docs/component-sdk.html)**: Build your own desktop components with [Ratatui](https://ratatui.rs/) and [ratcn](https://ratcn.com/).
- **[Workspace API and CLI](https://ratspace.io/docs/api.html)**: Control your desktop programmatically, run commands, capture output and subscribe to events.
- **[Program status](https://ratspace.io/docs/api.html#program-status)**: Report progress, errors and attention requests directly from programs.
- **[Desktop improvements](https://ratspace.io/docs/configuration.html)**: Clipboard support, independent pane font sizes, keyboard move mode and XDG configuration.
- **[New website and documentation](https://ratspace.io/)**: Interactive demos and a visual tour of the architecture.
