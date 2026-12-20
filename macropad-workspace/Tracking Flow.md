---
title: Tracking Flow
type: design
status: draft
related:
  - "[[Architecture]]"
  - "[[Session State Machine]]"
  - "[[Toggl Track]]"
---
# Tracking Flow

This sequence is proposed for [[Toggl Track]]. The current prototype handles start and stop locally. Account setup, project selection, and API requests are pending.

The proposed property inspector accepts a personal Toggl Track API token during setup. Each key would have its own workspace and project alongside its focus and alert durations.

```mermaid
sequenceDiagram
    participant UI as Stream Deck
    participant P as Plugin adapter
    participant S as Tracker
    participant T as Toggl Track
    UI->>P: Submit token in property inspector
    P->>T: Verify token via Toggl adapter
    T-->>P: Token accepted
    Note over P: Save token in credential store
    P->>T: List workspaces and projects via Toggl adapter
    T-->>P: Available choices
    P-->>UI: Populate selectors
    UI->>P: Save workspace, project, focus duration, and alert duration
    UI->>P: Press configured key
    P->>S: Request start with project and both durations
    S->>T: Create running entry via Toggl adapter
    T-->>S: Entry ID and start time
    S-->>P: Running with local deadline
    P-->>UI: Display remaining time
    Note over UI,S: Local deadline expires or active key is pressed
    S->>T: Stop the same entry via Toggl adapter
    alt Stop after focus expiry confirmed
        T-->>S: Stopped entry
        S-->>P: Alerting for configured duration
        P-->>UI: Play alert animation
        Note over S: Local alert duration elapses
        S-->>P: Idle
        P-->>UI: Display project label
    else Manual stop confirmed
        T-->>S: Stopped entry
        S-->>P: Idle
        P-->>UI: Display project label
    else Stop unconfirmed
        S-->>P: Stop unconfirmed
        P-->>UI: Show tracking may still be active
    end
```

If token verification fails, the property inspector displays the setup error and the new token remains unsaved. If a stop is unconfirmed, the tracker checks the same entry by ID before retrying. The countdown runs locally.
