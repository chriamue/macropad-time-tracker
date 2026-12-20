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
> Toggl Track holds workspaces, projects, and time entries. The plugin runs the focus countdown locally and asks Toggl Track to stop the entry when it expires.

## What it supports

The Track API v9 lists workspaces and projects, starts and stops live entries, and can look up the current entry or a specific entry by ID. It also supports manual entries, history, and edits. [Workspace and project access](https://engineering.toggl.com/docs/track/api/me/) · [Time entries](https://engineering.toggl.com/docs/track/api/time_entries/)

## What we would use

| Purpose | Proposed API call |
|---|---|
| Verify the personal API token using HTTP Basic Auth with the token as username and `api_token` as password. | `GET /me/logged` |
| Pick an existing project and save its workspace and project IDs with the button. | `GET /me/workspaces`, then `GET /workspaces/{workspace_id}/projects` |
| Start tracking on a button press. Send the project ID and retain the returned entry ID. | `POST /workspaces/{workspace_id}/time_entries` with `duration: -1` |
| Stop the same entry when the local countdown expires. | `PATCH /workspaces/{workspace_id}/time_entries/{time_entry_id}/stop` |
| Check whether that entry stopped if the response was lost. | `GET /me/time_entries/{time_entry_id}` |

[Authentication](https://engineering.toggl.com/docs/authentication/) · [Projects](https://engineering.toggl.com/docs/track/api/projects/) · [Tracking](https://engineering.toggl.com/docs/tracking/)

Refresh project choices during setup or on demand. The local countdown needs no API calls. If the stop cannot be confirmed, show the uncertainty described in [[Proposed Outcome]]. A delayed stop may record time past the focus deadline. [API limits](https://engineering.toggl.com/docs/)
