---
title: Session State Machine
type: design
status: draft
related:
  - "[[Architecture]]"
  - "[[Tracking Flow]]"
---
# Session State Machine

The OpenAction adapter owns one state machine per key. A start request includes the focus and alert durations. The local provider uses the key ID and confirms start and stop in-process. The [[Toggl Focus]] provider confirms operations through the Focus API.

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Starting: Key press requests start
    Starting --> Running: Start confirmed
    Starting --> Idle: Start rejected
    Running --> Stopping: Focus duration elapsed or key pressed
    Stopping --> Idle: Manual stop confirmed
    Stopping --> Alerting: Stop after timer expiry confirmed
    Alerting --> Idle: Alert duration elapsed
```

- Both durations must be positive. The countdown uses the elapsed time since the recorded start. An early timer event or a confirmation for a different entry is invalid.
- Only `Idle` accepts a new start. A confirmed manual stop goes directly to idle. Expiry enters `Alerting` after the stop is confirmed, and the next session requires a new key press after the alert ends.
- A rejected start returns the session to idle and displays **Start failed**. An unconfirmed stop leaves the session in `Stopping` and displays **Retry stop**. A press retries the same entry through the provider. [[Tracking Flow]] describes the API calls and restart behavior.
