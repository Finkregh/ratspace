# spacelock

Animated Wayland screen locker for Linux. Requires `ext-session-lock-v1`, a keyboard and a password-based PAM configuration. Install the PAM development headers and libxkbcommon before building.

```sh
cargo install --path crates/spacelock
spacelock --animation aurora
```

Choose `random` (default), `aurora`, `warp` or `rain`. To lock after five minutes on Sway, run `swayidle -w timeout 300 'spacelock'`.

Type your local account password and press Enter. Escape clears the prompt. Spacelock uses `/etc/pam.d/spacelock` when present and the system `login` service otherwise. It accepts a single hidden password prompt. Check the PAM policy before use on systems that require multiple authentication steps. Run as your regular user.

Ratspace embeds the same renderer and authentication in its local display process. The standalone command is for compositors that advertise the Wayland lock protocol.
