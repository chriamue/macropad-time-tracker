---
title: Toggl Track
type: reference
status: draft
tags: [integration, time-tracking]
related:
  - "[[Proposed Outcome]]"
---
# Toggl Track

> [!summary]
> Toggl Track is the planned provider for workspaces, projects, and time entries. The current plugin runs a local focus timer. The provider integration would stop the associated time entry when the timer expires.

## API capabilities

The Track API v9 lists workspaces and projects, starts and stops live entries, and can look up the current entry or a specific entry by ID. It also supports manual entries, history, and edits. [Workspace and project access](https://engineering.toggl.com/docs/track/api/me/) · [Time entries](https://engineering.toggl.com/docs/track/api/time_entries/)

## Proposed API usage

| Purpose | Proposed API call |
|---|---|
| Token verification via HTTP Basic Auth, with the token as username and `api_token` as password. | `GET /me/logged` |
| Workspace and project selection. The button stores both IDs. | `GET /me/workspaces`, then `GET /workspaces/{workspace_id}/projects` |
| Entry creation on a button press. The request includes the project ID, and the tracker retains the returned entry ID. | `POST /workspaces/{workspace_id}/time_entries` with `duration: -1` |
| Stop request for the same entry when the local countdown expires. | `PATCH /workspaces/{workspace_id}/time_entries/{time_entry_id}/stop` |
| Entry status check after a lost stop response. | `GET /me/time_entries/{time_entry_id}` |

[Authentication](https://engineering.toggl.com/docs/authentication/) · [Projects](https://engineering.toggl.com/docs/track/api/projects/) · [Tracking](https://engineering.toggl.com/docs/tracking/)

Under the proposed integration, project choices refresh during setup or on demand. The countdown runs locally. If Toggl Track cannot confirm the stop, the key displays the status described in [[Proposed Outcome]]. A delayed stop may record time past the focus deadline. [API limits](https://engineering.toggl.com/docs/)
