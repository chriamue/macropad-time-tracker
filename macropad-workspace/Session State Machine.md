---
title: Session State Machine
type: design
status: draft
related:
  - "[[Architecture]]"
  - "[[Tracking Flow]]"
---
# Session State Machine

The tracker owns one state machine for the connected account. A start request carries the project and duration selected on the key.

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
    Stopping --> Idle: Confirm entry stopped
    Stopping --> StopUnconfirmed: Stop is unconfirmed
    StopUnconfirmed --> Idle: Check confirms entry stopped
    StopUnconfirmed --> Stopping: Check finds entry running and retry is due
```

- In `Running`, the tracker retains the entry ID and the deadline derived from the entry’s start time and configured duration. The countdown reads the deadline locally.
- Only `Idle` accepts a new start. A different project key leaves the active session in place. If a press and the deadline both request a stop, the first transition to `Stopping` owns that request.
- If a start response is lost, the tracker checks the current entry before allowing another start. It adopts the entry only when it can match it to the request. Resolution of ambiguous starts and session recovery after a plugin restart remain open.
- After a stop is confirmed, the next session requires a new key press. The time between sessions is up to the user.
