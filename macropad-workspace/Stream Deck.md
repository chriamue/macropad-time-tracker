---
title: Stream Deck
type: reference
status: draft
related:
  - "[[Proposed Outcome]]"
  - "[[Stream Deck Plugins]]"
---
# Stream Deck

The local **Focus Timer** action uses the Stream Deck key as both the start control and the status display. [Elgato key guide](https://docs.elgato.com/streamdeck/sdk/guides/keys/)

- **Idle.** The key shows the configured title, which defaults to **Focus**. A press starts a session.
- **Running.** The key shows the countdown. A press stops the session early and returns the key to idle.
- **Alerting.** At expiry, the key shows **Done** and pulses for the configured alert duration before returning to idle.

The selected background color applies behind the title and countdown. The next session starts with another press once the key is idle.
