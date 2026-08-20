# zellij-session-switch

[![CI](../../actions/workflows/ci.yml/badge.svg)](../../actions/workflows/ci.yml)
[![license: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A tiny [Zellij](https://zellij.dev) plugin that switches sessions from a keybinding —
either to the **Nth session** in the session list, or to a **fixed name**.

- `Alt 1` → 1st session, `Alt 2` → 2nd session, … (your keybinds, your pick)
- or `Alt 1` → `my-project` always — and if that session does not exist yet, it is created

## Why

- Zellij **≤ 0.43** has no `SwitchSession` keybind action at all — session switching is
  only possible through the session-manager UI or a plugin.
- Zellij **≥ 0.44** added `SwitchSession { name … }`, but it takes a fixed name only.
  Switching to *the Nth session* — tmux-style positional jumping — is not expressible.

This plugin covers both: `position N` (Nth session) and `target "name"` (fixed, auto-create).

## Compatibility

Developed and live-verified against **zellij 0.43.1** (`zellij-tile 0.43.1`). Other
zellij versions are untested.

## Install

Download `session-switch.wasm` from the [releases](../../releases) page into your plugin
directory (default `~/.config/zellij/plugins/`):

```bash
mkdir -p ~/.config/zellij/plugins
curl -L -o ~/.config/zellij/plugins/session-switch.wasm \
  https://github.com/jiangyun-fun/zellij-session-switch/releases/latest/download/session-switch.wasm
```

Or build from source (Rust with the WASI target):

```bash
rustup target add wasm32-wasip1
cargo build --release --target wasm32-wasip1
cp target/wasm32-wasip1/release/session-switch.wasm ~/.config/zellij/plugins/
```

## Configure

Add one alias per key you want to bind — same wasm, different configuration. The config
block **must be multiline** (inline `{ target "x" }` fails Zellij's KDL parsing):

```kdl
plugins {
    // positional: Nth session in the SessionUpdate list (alphabetical order)
    sw-1 location="file:/home/you/.config/zellij/plugins/session-switch.wasm" {
        position 1
    }
    sw-2 location="file:/home/you/.config/zellij/plugins/session-switch.wasm" {
        position 2
    }
    // named: fixed target, created on first switch if missing
    proj location="file:/home/you/.config/zellij/plugins/session-switch.wasm" {
        target "my-project"
    }
}
```

Then bind keys (example for the `normal` mode block of `config.kdl`):

```kdl
keybinds {
    normal {
        bind "Alt 1" { LaunchOrFocusPlugin "sw-1" { floating true; move_to_focused_tab true; }; }
        bind "Alt 2" { LaunchOrFocusPlugin "sw-2" { floating true; move_to_focused_tab true; }; }
        bind "Alt p" { LaunchOrFocusPlugin "proj" { floating true; move_to_focused_tab true; }; }
    }
}
```

Plugin aliases and keybinds load at session start — restart existing sessions to pick
them up.

### Permissions

On first use Zellij asks to grant the plugin `ChangeApplicationState` and
`ReadApplicationState`. Grant once; the choice is cached in Zellij's `permissions.kdl`
and no prompt appears afterwards.

## Behavior notes

- `position N` counts sessions in the order Zellij reports them, which is alphabetical
  by session name. A position beyond the list length is a clean no-op (the plugin pane
  opens and closes without switching).
- `target` mode switches to the named session, creating it (empty, default layout) when
  it does not exist.
- The plugin pane closes itself immediately after issuing the switch.

## License

[MIT](LICENSE)
