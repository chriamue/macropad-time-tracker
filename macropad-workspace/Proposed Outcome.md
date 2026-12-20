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

This note describes the behavior planned for the Toggl Track integration. The current [[Stream Deck]] key runs a local timer and confirms start and stop events without a provider.

A project button press starts a focus session in [[Macropad Time Tracker]]. A second press stops tracking early and returns the key to idle once the stop is confirmed. At timer expiry, the key plays an alert animation for the configured duration after the stop is confirmed. A new session can start with another press once the key is idle.

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Focus: Press project button and start tracking
    Focus --> Idle: Manual stop confirmed
    Focus --> Alerting: Stop after timer expiry confirmed
    Alerting --> Idle: Alert duration elapsed
    Focus --> StopUnconfirmed: Stop requested but unconfirmed
    StopUnconfirmed --> Idle: Manual stop confirmed
    StopUnconfirmed --> Alerting: Stop after expiry confirmed
```

An unconfirmed stop leaves the key showing that tracking may still be active. The alert marks the end of focus time. Break length is independent of the alert.
