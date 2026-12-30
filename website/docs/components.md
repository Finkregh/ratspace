# Components

**Unix pipes for your desktop.**

A component is a small program with its own pane. Connect it to a terminal, a graphical app or another component to share data like file paths, screenshots and command output.

In a Git project, connect **Explorer → Diff**. Select a modified file in Explorer and its changes appear in Diff.

<div id="component-picker"></div>

<div class="component-start">
<section>

## Open a component

Press <kbd>Super</kbd>+<kbd>C</kbd> to open the picker over your workspace. Browse with the arrows or search with <kbd>/</kbd>.

Press <kbd>Enter</kbd> or click to open a pane. Hold <kbd>Shift</kbd> while choosing to open a floating popup. Both stay connected to the original pane.

</section>
<section>

## Connect panes

In Space (<kbd>Super</kbd>+<kbd>Space</kbd>), drag **⊕** from sender to receiver. Drag from an unconnected local pane to empty Space to choose a component. A yellow marker follows each update. Click **⊖**, then a new pane to reconnect or empty space to disconnect.

From a focused pane, press <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>C</kbd>. Use the arrows or <kbd>j</kbd>/<kbd>k</kbd> to select a connection. Press <kbd>Enter</kbd> to connect **⊕**, <kbd>Delete</kbd> to disconnect **⊖** or <kbd>Esc</kbd> to cancel.

</section>
</div>

## Try it with two apps

1. Open a browser and a chat app in separate panes. Click the chat's message box.
2. Focus the browser and open **Window Capture**. It takes a screenshot.
3. In Space, drag **⊕** from Window Capture to the chat pane. If the app accepts pasted images, the screenshot appears in your draft.

## How panes share updates

| Kind | What the receiver gets | Example |
| --- | --- | --- |
| State | The latest value, even if you connect later | Explorer's selected file |
| Signal | An event after you connect | Watcher reports a save |
| Stream | New output as it arrives | Runner's test log |

In Notifications, Processes and Costs, press <kbd>Tab</kbd> to switch between connected panes and the **workspace** (all panes in this session).

<details id="component-actions" class="component-table">
<summary>What happens when you connect components?</summary>

| Connect | What happens |
| --- | --- |
| Watcher → [Runner](#runner) | Each matching save runs your command if auto-run is on. |
| Runner → Runner | With auto-run on, the second Runner starts only if the first succeeds. |
| Runner → [Notifications](#notifications) | Get the command, exit code and duration on success or failure. Cancelled runs stay quiet. |
| Notifications → Runner | With auto-run on, new messages matching the current filter trigger your command. |
| Watcher → Notifications | Get one alert per batch of matching file changes. |
| Watcher or Runner → Explorer, Diff or Worktrees | The view refreshes on file changes or command exits. |
| Explorer → [Diff](#diff) | Select a modified file to see its patch. |
| Runner → [Prompt Builder](#prompt-builder) | Use `{{errors}}` to include the last failure in a prompt. |
| [Voice](#voice) → Prompt Builder | Dictate a prompt and press <kbd>Enter</kbd> to fill `{{text}}`. |
| Window Capture → Prompt Builder | Use `{{screenshot}}` to attach the latest capture. |
| Prompt Builder → Diff | Press <kbd>b</kbd> in Diff to compare the next published prompt with the current one. |
| [Spacebar](#connect-spacebar) → Runner | Run a command when the reading changes. Use `$RATSPACE_WIDGET`, `$RATSPACE_TEXT` and `$RATSPACE_VALUE` (JSON) in your script. |
| Spacebar → Notifications | Show a notification when the reading changes. |
| Spacebar → Prompt Builder | Insert the current reading with `{{text}}`. |

</details>

<details id="component-ports" class="component-table">
<summary>Component inputs and outputs</summary>

| Component | Input | Output |
| --- | --- | --- |
| [Watcher](#watcher) | Directory and glob | Watched root and file changes (signal) |
| [Runner](#runner) | Root, file or Spacebar changes, notifications, successful exit or run signal | Directory, logs, latest output, errors and exit signal |
| [Window Capture](#window-capture) | App, terminal, component or capture trigger | PNG screenshot |
| [Voice](#voice) | Microphone, connected text or recording signals | Recording status, live partials and published text |
| [Prompt Builder](#prompt-builder) | Files, screenshots, diffs, logs or text | Reviewed prompt |
| [Diff](#diff) | Git changes, files, prompts, text or screenshots | Patch or image comparison |
| [Explorer](#explorer) | Directory, file, screenshot, diff or refresh signal | Selected path and refresh signal |
| [Notifications](#notifications) | Runner results, Watcher saves, Spacebar changes, alerts and approvals | New message signal, dismissals and replies |
| [Worktrees](#worktrees) | Git repository | Terminal in a worktree |
| [Processes and ports](#processes-and-ports) | Panes, workspace or Runner exit | Processes and listening ports |
| [Costs](#costs) | Usage reports | Token counts and cost estimates |
| [Snapshots](#snapshots) | Selected panes | Reusable workflow |
| [Sessions](#sessions) | Running and saved desktops | Attached session |
| [Remotes](#remotes) | SSH hosts and paired devices | Live panes, tabs or workspaces |

</details>

## Automate a project

### Watcher

Try `**/*.rs !**/generated/**` to watch Rust files outside generated directories. <kbd>Enter</kbd> starts or pauses watching. Watcher respects `.gitignore` and `.ignore`.

<div class="component-demo" data-example="watcher"></div>

### Runner

With Watcher focused, open Runner. Type `cargo test` or choose a preset with <kbd>Tab</kbd>. Press <kbd>Enter</kbd> to run once.

To run on each matching save, press <kbd>Ctrl</kbd>+<kbd>A</kbd> while editing or <kbd>a</kbd> after a run. Press <kbd>Esc</kbd> to stop the command and turn off auto-run.

<div class="component-demo" data-example="runner"></div>

## Work with an agent

### Window Capture

Open Window Capture from an app, terminal or component to save and copy a screenshot of that pane. <kbd>Tab</kbd> switches targets, <kbd>Enter</kbd> captures again and <kbd>a</kbd> captures changes without replacing your clipboard.

<div class="component-demo" data-example="window-capture"></div>

Press <kbd>r</kbd> to crop. Move with the arrows and hold <kbd>Shift</kbd> to resize.

### Prompt Builder

Connect an agent terminal and Window Capture. Type `Explain {{screenshot}}`. Review opens when all inputs are ready. Press <kbd>?</kbd> for examples or <kbd>Ctrl</kbd>+<kbd>T</kbd> for templates.

<div class="component-demo" data-example="prompt-builder"></div>

Check the destination before sending. A connection from Prompt Builder sets the destination. Otherwise, press <kbd>Tab</kbd> to choose one. In review, <kbd>Enter</kbd> pastes a draft.

**<kbd>Ctrl</kbd>+<kbd>P</kbd> submits once when the inputs are ready.** A shell may execute the prompt as a command.

### Voice

Press <kbd>Super</kbd>+<kbd>V</kbd> to start dictating. Press it again to paste into the original pane, even if you switched tabs. Press <kbd>Esc</kbd> to cancel. Dictation never presses Enter.

Open **Voice** to check your setup. Press <kbd>m</kbd> to pick a microphone or <kbd>b</kbd> to switch engines. Both choices apply to quick dictation in this session. Recognition runs locally, even when you dictate into a remote terminal.

| Backend | Live preview | Install separately |
| --- | --- | --- |
| [Whisper](https://github.com/ggml-org/whisper.cpp/tree/master/examples/cli) (default) | Revises short phrases as you speak | `whisper-cli` |
| [Vosk](https://alphacephei.com/vosk/) | Words appear and change as you speak | Python 3 and the `vosk` package |

<details>
<summary>Set up your microphone and model</summary>

1. Install one of the engines above and the PipeWire tools `pw-record` and `pw-dump`.
2. Press <kbd>m</kbd> to list inputs. Use the arrow keys and <kbd>Enter</kbd> to select one. Press <kbd>m</kbd> again in the list to refresh.
3. Press <kbd>d</kbd> to check the model size and location. Press <kbd>Enter</kbd> to download and verify the model, then <kbd>Esc</kbd> to go back.

Setup uses `curl`, `sha256sum` and, for Vosk, `unzip`. It creates the model directory and leaves existing files alone. Each recording stops after 90 seconds.

Whisper's model is multilingual. The included Vosk download is English. For another language, point `vosk_model` at an unpacked [Vosk model](https://alphacephei.com/vosk/models). If you installed Vosk in a virtual environment, set `vosk_python` to its Python executable.

</details>

Press <kbd>Space</kbd> to start and stop recording. Press <kbd>?</kbd> for all shortcuts.

- **Edit** with <kbd>e</kbd> and keep the change with <kbd>Enter</kbd>. Or press <kbd>v</kbd> to open `$EDITOR` inside Voice. Save and quit to return to review.
- **Publish** with <kbd>Enter</kbd> to send the draft to connected components or paste it into a linked terminal or app.
- **Auto-publish** with <kbd>a</kbd> to send each finished recording automatically. Voice never submits a command or pastes a partial transcript. <kbd>Esc</kbd> turns automation off.

<div class="component-demo" data-example="voice"></div>

Connect **Voice → Prompt Builder** and use `{{text}}` in your prompt. Add **Window Capture** to include `{{screenshot}}` too.

For read-aloud, install `espeak-ng` and connect a terminal or component **to Voice**. Press <kbd>Tab</kbd> to pick a source and <kbd>s</kbd> to read its selection, visible text or published value. <kbd>Esc</kbd> stops playback.

<details>
<summary>Languages, history and custom providers</summary>

Set `backend` in `ratspace.toml` to keep your choice after a reload or restart. Whisper starts with the first language. Press <kbd>l</kbd> to cycle languages. History is off by default. Enable it to browse earlier drafts with <kbd>↑</kbd> and <kbd>↓</kbd> while the pane is open.

```toml
[voice]
backend = "whisper" # or "vosk"
device = "" # PipeWire node name, empty for the default input
languages = ["auto", "en", "de", "tr"]
history = 10
partials = true
```

`recorder` writes raw 16 kHz mono signed 16-bit little-endian PCM. For Whisper, `provider` reads WAV from stdin and prints plain text. Its arguments can include `{model}` and `{language}`. `reader` takes text on stdin. Reopen Voice after changing its settings.

For [whisrs](https://github.com/y0sif/whisrs), enable text-to-speech there and set `reader = ["whisrs", "speak", "--text", "-"]` in Ratspace. Check the backend first. Cloud readers send the text to their provider.

Press <kbd>r</kbd> to let connected panes start, stop or cancel recording with the `record`, `stop` and `cancel` signals. This is off by default. Voice exposes `recording` as a boolean and `text` when you publish. Set `partials = false` to disable live previews and the `partial` stream.

</details>

### Notifications

Press <kbd>Enter</kbd> to review a message or [approval](api.md#ask-for-approval). Press <kbd>f</kbd> to filter messages or <kbd>s</kbd> to change [banners and sounds](notifications.md#sound).

<div class="component-demo" data-example="notifications"></div>

### Diff

Review Git changes or compare files, screenshots, command output or published prompts. <kbd>b</kbd> pins a baseline. <kbd>g</kbd> returns to Git.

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

## Clipboard

Press <kbd>Super</kbd>+<kbd>Y</kbd> to search [text you copied](configuration.md#clipboard-history). <kbd>Enter</kbd> copies an entry again and <kbd>Delete</kbd> removes it.

<div class="component-demo" data-example="clipboard"></div>

Type words in any order to filter. Search covers the first 1 KiB of each entry.

Copies marked as sensitive by a password manager stay inside Ratspace and aren't saved.

## Emoji Picker

Press <kbd>Super</kbd>+<kbd>.</kbd> and type to search. Use <kbd>←</kbd> and <kbd>→</kbd> to switch between emoji, kaomoji, Unicode and Nerd Font icons. Press <kbd>Enter</kbd> to insert or <kbd>Ctrl</kbd>+<kbd>Y</kbd> to copy.

<div class="component-demo" data-example="emoji-picker"></div>

Inspired by [latuicon](https://github.com/coko7/latuicon).

## Remotes

Press <kbd>n</kbd> to add a [remote machine](remotes.md) or <kbd>S</kbd> to show SSH aliases. Select a pane and press <kbd>Enter</kbd> to import or focus it.

Select a session, tab or pane and press <kbd>Shift</kbd>+<kbd>N</kbd> to open a new terminal there. Press <kbd>?</kbd> for shortcuts.

<div class="component-demo" data-example="remotes"></div>

## Connect Spacebar

Run a command when your battery level changes.

1. Open [Runner](#runner) and switch to Space.
2. Drag the battery icon from [Spacebar](spacebar.md) onto Runner.
3. Type `echo "Battery at $RATSPACE_PERCENT%"` and press <kbd>Ctrl</kbd>+<kbd>A</kbd> to enable auto-run.

[![Dragging the battery widget onto Runner and printing the new charge level](../demo/recordings/workflow.webp)](../demo/recordings/workflow.mp4)

The command runs when the charge level or charging status changes. Detaching pauses updates.

## Create a component

Use the [CLI](api.md#component-ports) to send data from a script. To build a pane with its own interface, use the [component SDK](component-sdk.md) with [Ratatui](https://ratatui.rs/) and [ratcn](https://ratcn.com/).
