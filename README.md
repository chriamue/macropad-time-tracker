# macropad-time-tracker

[![Build and test](https://github.com/chriamue/macropad-time-tracker/actions/workflows/ci.yml/badge.svg)](https://github.com/chriamue/macropad-time-tracker/actions/workflows/ci.yml)

A local focus timer for Stream Deck, written in Rust. Each key can start and stop its own countdown and play a brief animation at expiry. Tracking time against Toggl Track projects is planned.

![Two Focus Timer keys using the bundled folder-and-clock artwork. The idle key shows “My task” and the running key shows 24:50.](macropad-workspace/images/focus-timer-preview.png)

## Project status

The [core crate](crates/core) implements the session state machine. The [OpenAction adapter](crates/openaction) connects it to key events, settings, and timer updates. The [Stream Deck plugin](crates/stream-deck-plugin) supplies the key appearance, executable, and macOS bundle. Another OpenAction host can reuse the timer action with its own key appearance and package.

The prototype acknowledges start and stop events locally. Account setup, project selection, remote time entries, and recovery after a plugin restart are pending.

## Stream Deck prototype

The plugin adds one **Focus Timer** action. The **Focus title** setting labels the idle key and defaults to **Focus**. The **Focus duration** field accepts entries like `25m`, `1h 30m`, or `45s`. Alert duration is entered in seconds. The defaults are 25 minutes and 3 seconds. The **Focus background** color picker changes the background behind the title and countdown. A press starts the countdown, a second press stops it early, and expiry animates the key before it returns to idle. Duration changes apply to the next session.

The development bundle targets macOS 13 or later with Stream Deck 7.1 or later. `just bundle` builds the plugin directory under `target/streamdeck`. `just install` builds and copies the files into the [Stream Deck plugins folder](https://help.elgato.com/hc/en-us/articles/11434818801293-Elgato-Stream-Deck-How-to-Uninstall-Stream-Deck-Plugins). Restart Stream Deck after installation or an update, then add **Focus Timer** to a key.

Use **Choose image…** in the action settings to select a PNG or JPEG in the macOS file picker. The image is cropped to fill the key, with a small clock in the upper-right corner. **Remove image** restores the folder-and-clock artwork on the configured color.

## Development

Development requires stable Rust. The [justfile](justfile) defines the build and test commands as recipes.

On macOS, install `just` with `brew install just`. Other platforms are covered in the [Just installation guide](https://just.systems/man/en/packages.html).

Run these commands from the repository root.

```sh
just --list  # List available recipes
just build   # Build the workspace
just test    # Run the workspace tests
```

The workspace can also be built and tested directly with Cargo.

```sh
cargo build --workspace --locked
cargo test --workspace --locked
```

## Documentation

The design notes are an Obsidian vault. Open the `macropad-workspace` folder as a vault and start with the [documentation index](macropad-workspace/README.md).

| Note | Contents |
|---|---|
| [Project concept](macropad-workspace/Macropad%20Time%20Tracker.md) | Scope and quality goals |
| [Proposed outcome](macropad-workspace/Proposed%20Outcome.md) | Behavior from a key press through timer expiry |
| [Architecture](macropad-workspace/Architecture.md) | Current crate boundaries and how the local timer runs |
| [Session state machine](macropad-workspace/Session%20State%20Machine.md) | Session states and transition rules |
| [Stream Deck plugin](macropad-workspace/Stream%20Deck%20Plugins.md) | Bundle, key settings, and supported events |
| [Toggl Track](macropad-workspace/Toggl%20Track.md) and [Tracking flow](macropad-workspace/Tracking%20Flow.md) | Planned account setup, project selection, and time entry operations |

## License

[MIT](LICENSE)
