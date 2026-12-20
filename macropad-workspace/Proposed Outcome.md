---
title: Proposed Outcome
status: draft
created: 2026-12-20
tags: [idea, focus]
related:
  - "[[Macropad Time Tracker]]"
  - "[[Business Value]]"
---
# Proposed Outcome

Press a project button to start a focus session in [[Macropad Time Tracker]]. When the timer expires, the plugin stops tracking. Take a break for as long as you like, then press the button again to start a new session.

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Focus: Press project button and start tracking
    Focus --> Idle: Timer expires and Toggl Track confirms the stop
    Focus --> StopUnconfirmed: Timer expires and stop is unconfirmed
    StopUnconfirmed --> Idle: Toggl Track confirms the stop
```

If Toggl Track cannot confirm the stop, the focus timer still ends and the button shows that tracking may still be active.
