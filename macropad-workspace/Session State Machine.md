---
title: Session State Machine
type: design
status: draft
related:
  - "[[Architecture]]"
  - "[[Tracking Flow]]"
---
# Session State Machine

The OpenAction adapter owns one state machine per key. A start request includes the focus and alert durations. The local adapter uses the key ID for its tracking identifiers and acknowledges start and stop effects in-process.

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
- The core supports an explicit start rejection. Unconfirmed remote operations and restart recovery belong to the planned [[Tracking Flow]].
