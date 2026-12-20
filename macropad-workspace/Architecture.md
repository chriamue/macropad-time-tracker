---
title: Architecture
type: architecture
status: draft
related:
  - "[[Session State Machine]]"
  - "[[Stream Deck Plugins]]"
  - "[[Tracking Flow]]"
---
# Architecture

> [!summary]
> The Stream Deck app launches a local Rust process. The OpenAction adapter drives one in-memory session per key. The core controls transitions, and the Stream Deck crate controls the key display and bundle.

## Runtime and crate boundaries

```mermaid
flowchart LR
    SD["Stream Deck app and property inspector"]
    subgraph Process["Local Rust plugin process"]
        Plugin["Stream Deck crate<br/>main and KeyStyle"]
        Adapter["OpenAction crate<br/>TimerAction and per-key sessions"]
        Core["Core crate<br/>StateMachine and FocusSession"]
        Toggl["Optional Toggl crate<br/>TrackingProvider adapter"]
        Plugin -->|Registers action and supplies key style| Adapter
        Adapter -->|Session events with timestamps| Core
        Core -->|State and start or stop effects| Adapter
        Adapter -->|Executes tracking effects| Toggl
    end
    Toggl <-->|Focus API| API["Toggl Focus"]
    SD -->|Launches executable| Plugin
    SD <-->|OpenAction WebSocket| Adapter
```

| Crate | Responsibility |
|---|---|
| `macropad-time-tracker-core` | Validates session transitions and returns tracking effects. Receives time as input and performs no device or network I/O. |
| `macropad-time-tracker-openaction` | Reads key events and settings, stores sessions by action instance ID, and executes tracking effects through the core port. |
| `macropad-stream-deck-plugin` | Provides the countdown text, colored key artwork, alert animation, executable, manifest, and property inspector. |
| `macropad-time-tracker-toggl` | Starts and stops entries through the Focus API when the plugin enables the `toggl` feature. |

## Timing and state

- The executable runs the OpenAction socket loop and a timer loop on Tokio. The adapter checks sessions every 100 ms and sends title, image, and state updates when a visible key changes.
- Stream Deck stores the settings for each action instance. The adapter keeps live session state in memory, including while a profile hides a key. Restarting the process clears live sessions.
- The default action acknowledges `Start` and `Stop` locally. **Toggl Focus Timer** waits for provider confirmation. Failed stops keep the original entry ID for a retry.

## Deployment

`just bundle` builds the executable and assets into a `.sdPlugin` directory. `just install` copies it into Stream Deck’s macOS plugin folder. [[Stream Deck Plugins]] describes installation and settings.

[[Session State Machine]] defines the current transition rules.
