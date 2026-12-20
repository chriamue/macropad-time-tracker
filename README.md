# macropad-time-tracker

[![Build and test](https://github.com/chriamue/macropad-time-tracker/actions/workflows/ci.yml/badge.svg)](https://github.com/chriamue/macropad-time-tracker/actions/workflows/ci.yml)

A Rust project for tracking Toggl Track projects from a Stream Deck. The planned plugin assigns a project and focus duration to each key. A press starts tracking, the key displays the remaining time, and the plugin requests a stop when the timer expires. Breaks are self-paced. A new session starts with another press.

## Project status

The workspace currently contains the [core crate](crates/core). Its session state machine handles start confirmation, manual pauses, timer expiry, and stop confirmation. The Toggl Track adapter, Stream Deck adapter, and installable plugin are planned.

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
| [Session state machine](macropad-workspace/Session%20State%20Machine.md) | Session states and transition rules |
| [Tracking flow](macropad-workspace/Tracking%20Flow.md) | Token setup, project selection, and start and stop requests |
| [Toggl Track](macropad-workspace/Toggl%20Track.md) and [Stream Deck plugins](macropad-workspace/Stream%20Deck%20Plugins.md) | Proposed use of the provider API and plugin SDK |

## License

[MIT](LICENSE)
