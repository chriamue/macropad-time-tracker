---
title: Session State Machine
type: design
status: draft
related:
  - "[[Architecture]]"
  - "[[Tracking Flow]]"
---
# Session State Machine

The tracker owns one state machine for the connected account. A start request carries the project, focus duration, and alert duration configured on the key.

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Starting: Press configured project key
    Starting --> Running: Toggl confirms new entry
    Starting --> Idle: Toggl rejects start
    Starting --> StartUnconfirmed: Start result is unknown
    StartUnconfirmed --> Running: Match the new entry
    StartUnconfirmed --> Idle: Confirm no entry was created
    Running --> Stopping: Deadline or press active key
    Stopping --> Idle: Manual stop confirmed
    Stopping --> Alerting: Stop after timer expiry confirmed
    Alerting --> Idle: Alert duration elapsed
    Stopping --> StopUnconfirmed: Stop is unconfirmed
    StopUnconfirmed --> Idle: Check confirms manual stop
    StopUnconfirmed --> Alerting: Check confirms stop after expiry
    StopUnconfirmed --> Stopping: Check finds entry running and retry is due
```

- In `Running`, the tracker retains the entry ID and the deadline derived from the entry’s start time and configured duration. The countdown reads the deadline locally.
- Only `Idle` accepts a new start. A different project key leaves the active session in place. If a press and the deadline both request a stop, the first transition to `Stopping` owns that request.
- If a start response is lost, the tracker checks the current entry before allowing another start. It adopts the entry only when it can match it to the request. Resolution of ambiguous starts and session recovery after a plugin restart remain open.
- A confirmed manual stop returns the key to idle. A confirmed stop after focus expiry starts the alert interval. The Stream Deck adapter renders the animation while the tracker is in `Alerting`.
- Both durations must be positive. When the alert interval elapses, the key returns to idle. The next session requires a new key press.
