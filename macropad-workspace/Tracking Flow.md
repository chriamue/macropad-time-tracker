---
title: Tracking Flow
type: design
status: draft
related:
  - "[[Architecture]]"
  - "[[Session State Machine]]"
  - "[[Toggl Focus]]"
---
# Tracking Flow

The optional [[Toggl Focus]] action reads its token from macOS Keychain. Each key stores an organization ID, a workspace ID, a project ID, and focus and alert durations. Workspace and project discovery are pending.

```mermaid
sequenceDiagram
    participant UI as Stream Deck
    participant P as OpenAction adapter
    participant S as Toggl adapter
    participant T as Toggl Focus
    UI->>P: Save organization, workspace, project, and durations
    UI->>P: Press configured key
    P->>S: Request start with project and timestamp
    S->>T: Check for an existing running entry
    alt Current timer exists or lookup fails
        S-->>P: Reject start
        P-->>UI: Show Start failed
    else No entry running
        S->>T: Create running entry
        alt Start confirmed
            T-->>S: Entry ID
            S-->>P: Confirm start
            P-->>UI: Display remaining time
        else Start unconfirmed
            S-->>P: Reject start
            P-->>UI: Show Start failed
        end
    end
    Note over UI,S: After a confirmed start, the deadline expires or the active key is pressed
    P->>S: Request stop for the same entry
    S->>T: Look up current timer
    S->>T: Stop only if current timer matches the saved entry
    alt Stop after focus expiry confirmed
        T-->>S: Stopped entry
        S-->>P: Confirm stop
        P-->>UI: Play alert animation
        Note over P: Local alert duration elapses
        P-->>UI: Display idle title
    else Manual stop confirmed
        T-->>S: Stopped entry
        S-->>P: Confirm stop
        P-->>UI: Display idle title
    else Stop unconfirmed
        S-->>P: Stop unconfirmed
        P-->>UI: Show Retry stop
    end
```

If the stop request fails, the adapter checks whether the saved entry is still current. An unconfirmed stop keeps the key in the stopping state until a press retries the operation. Session recovery after a plugin restart is pending.
