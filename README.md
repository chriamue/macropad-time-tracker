# macropad-time-tracker

[![Build and test](https://github.com/chriamue/macropad-time-tracker/actions/workflows/ci.yml/badge.svg)](https://github.com/chriamue/macropad-time-tracker/actions/workflows/ci.yml)

A focus timer for Stream Deck, written in Rust. Each key can start and stop its own countdown and play a brief animation at expiry. The optional Toggl action also tracks time against a Toggl Focus project.

![Two Focus Timer keys using the bundled folder-and-clock artwork. The idle key shows “My task” and the running key shows 24:50.](macropad-workspace/images/focus-timer-preview.png)

## Project status

The [core crate](crates/core) implements the session state machine. The [OpenAction adapter](crates/openaction) connects it to key events, settings, and timer updates. The [Stream Deck plugin](crates/stream-deck-plugin) supplies the key appearance, executable, and macOS bundle. Another OpenAction host can reuse the timer action with its own key appearance and package.

The [Toggl adapter](crates/toggl) starts and stops remote entries through the core tracking port. Organization, workspace, and project IDs are configured per key. Project discovery and recovery after a plugin restart are pending.

## Use it in Stream Deck

The plugin requires macOS 13 or later and Stream Deck 7.1 or later.

1. Run `just install`, then quit and reopen Stream Deck.
2. Drag **Focus Timer** onto a key for a local countdown, or choose **Toggl Focus Timer** to log time to a project.
3. Select the key and set **Focus duration** (for example, `25m`) and **Alert duration** in seconds. The defaults are 25 minutes and 3 seconds. **Focus title** labels the idle key.
4. Press the key to start. Press it again to stop early. At expiry, the key plays an alert animation before returning to idle.

For the local timer, use **Focus background** or **Choose image…** to customize the key.

### Toggl Focus Timer

Save your Focus API token in macOS Keychain and enter the project's `organization/workspace/project` IDs in **Toggl project**, for example `123/456/789`. [Toggl Focus setup guide](macropad-workspace/Toggl%20Focus.md#configuration)

Pressing the key starts a Toggl entry. A second press or countdown expiry stops it. If the key shows **Retry stop**, press it again.

### Toggl Today

Add **Toggl Today** to a key. Choose **My time** to show today's completed time across your Focus workspaces, or choose **Workspace time** and enter its numeric **Workspace ID** (for example, `456`). Workspace totals include the entries your account can see in reports. Both modes use the same Keychain token as **Toggl Focus Timer**. [Find the workspace ID](macropad-workspace/Toggl%20Focus.md#3-find-the-organization-workspace-and-project-ids) · [Focus reports](https://engineering.toggl.com/docs/focus/api/reports/)

The key displays hours and minutes. Set **Refresh interval (minutes)** to change how often it updates while visible. The default is 15 minutes. Pressing any **Macropad Time Tracker** key refreshes the total, including after a Toggl stop completes. Pressing **My time** also opens the Toggl web app.

## Development

Development requires stable Rust. The [justfile](justfile) defines the build and test commands as recipes.

`just bundle toggl` builds the Toggl-enabled bundle under `target/streamdeck`. `just install ""` installs the local-only plugin.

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
cargo test --workspace --all-features --locked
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
| [Toggl Focus](macropad-workspace/Toggl%20Focus.md) and [Tracking flow](macropad-workspace/Tracking%20Flow.md) | Authentication, project IDs, and time entry operations |

## License

[MIT](LICENSE)
