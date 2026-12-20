---
title: Stream Deck Plugins
type: reference
status: draft
related:
  - "[[Stream Deck]]"
  - "[[Toggl Track]]"
---
# Stream Deck Plugins

The Stream Deck app loads a plugin that declares its actions in a manifest and uses a WebSocket connection to exchange events and commands. [Manifest](https://docs.elgato.com/streamdeck/sdk/references/manifest/) · [Plugin protocol](https://docs.elgato.com/streamdeck/sdk/references/websocket/plugin/)

## Current plugin

The development bundle targets macOS 13 or later with Stream Deck 7.1 or later. `just bundle` builds the bundle. `just install` copies it to the macOS plugins folder and fails before building on other platforms. A restart reloads the copied files.

| Property inspector setting | Behavior |
|---|---|
| Focus title | Labels the idle key. Blank defaults to **Focus**. |
| Focus duration | Accepts values such as `25m`, `1h 30m`, and `45s`. Defaults to 25 minutes. |
| Alert duration | Takes seconds and defaults to 3 seconds. |
| Focus background | Applies a color behind the title and countdown. |

The plugin declares one **Focus Timer** action with a separate session for each key instance. OpenAction handles key presses, visibility changes, and setting updates. The adapter sends title, image, and state updates to Stream Deck. Duration changes apply to the next session.

The prototype runs locally. Project selection and remote tracking are proposed in [[Tracking Flow]].
