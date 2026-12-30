# Screen lock (spacelock)

Ratspace includes its own screen locker, [Spacelock](https://github.com/orhun/ratspace/tree/main/crates/spacelock). You can also run it standalone on Wayland compositors that support `ext-session-lock-v1`.

Press <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>L</kbd> to lock. Type your local account password and press <kbd>Enter</kbd> to unlock.

[![Spacelock showing Saturn, a spiral galaxy and an eclipse](../demo/recordings/spacelock.webp)](../demo/recordings/spacelock.mp4)

## Settings

Preview effects in `ratspace config` under **Desktop → Screen lock** or edit `ratspace.toml`.

```toml
[spacelock]
idle_seconds = 300   # 0 disables automatic locking
animation = "random" # background, e.g. "saturn" or ["galaxy", "eclipse"]
shader = "random"    # lettering, e.g. "moonlight", "stardust" or "solar"
position = "center"  # center, top, bottom or a corner such as bottom-left
```

A single effect stays fixed. Lists rotate every 15 seconds.

> Spacelock locks the local display only. In windowed mode it covers just the Ratspace window. Other connected devices keep their access.
