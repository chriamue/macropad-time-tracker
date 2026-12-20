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

## What we would use

- **One key action.** Add a copy to each project key. Use the property inspector to set its workspace, project, and focus duration.
- **Key events.** Handle `keyDown` to request a session and `willAppear` to show the current status when a key becomes visible.
- **Key display.** Use `setTitle` for the label, countdown, and unconfirmed stop status. Configure the action so the plugin controls its title.

The plugin passes key events to the tracker and displays the result. The tracker owns the timer and the rules for starting and stopping sessions.
