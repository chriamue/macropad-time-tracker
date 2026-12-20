---
title: Stream Deck Plugins
type: reference
status: draft
related:
  - "[[Stream Deck]]"
  - "[[Toggl Focus]]"
---
# Stream Deck Plugins

The Stream Deck app loads a plugin that declares its actions in a manifest and uses a WebSocket connection to exchange events and commands. [Manifest](https://docs.elgato.com/streamdeck/sdk/references/manifest/) · [Plugin protocol](https://docs.elgato.com/streamdeck/sdk/references/websocket/plugin/)

## Current plugin

The development bundle targets macOS 13 or later with Stream Deck 7.1 or later. `just bundle` builds the bundle. `just install` copies it to the macOS plugins folder and fails before building on other platforms. A restart reloads the copied files.

| Property inspector setting | Behavior |
|---|---|
| Focus title | Labels the idle key. The defaults are **Focus** and **Toggl** for the two actions. |
| Focus duration | Accepts values such as `25m`, `1h 30m`, and `45s`. Defaults to 25 minutes. |
| Alert duration | Takes seconds and defaults to 3 seconds. |
| Focus background | Applies a color behind the local timer's title and countdown. |
| Background image | Optional PNG or JPEG for the local timer, with a small clock in the upper-right corner during idle and countdown. |
| Toggl project | Configures a remote project as `organization/workspace/project`, with no spaces. |

The default bundle declares **Focus Timer** with a separate session for each key instance. OpenAction handles key presses, visibility changes, and setting updates. The adapter sends title, image, and state updates to Stream Deck. Duration changes apply to the next session.

`just install` enables **Toggl Focus Timer** by default. The action uses the title and duration settings and accepts numeric IDs in `organization/workspace/project` format. [[Toggl Focus]] describes authentication and time entry operations.

The same build adds **Toggl Today**. **My time** sums completed entries across the signed-in user's Focus workspaces. **Workspace time** uses the numeric workspace ID and includes entries visible to that account in Focus reports. **Refresh interval (minutes)** sets the update cadence for each visible key and defaults to 15. The key also refreshes on appearance and on presses of any Macropad Time Tracker key. A timer key signals the refresh after its tracking request completes. Pressing **My time** also opens the Toggl web app.
