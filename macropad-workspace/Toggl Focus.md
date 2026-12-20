---
title: Toggl Focus
type: reference
status: draft
tags: [integration, time-tracking]
related:
  - "[[Tracking Flow]]"
---
# Toggl Focus

The optional **Toggl Focus Timer** action tracks a project in Toggl 2.0. Stream Deck stores the organization, workspace, and project IDs per key. The plugin reads the Focus API key from macOS Keychain and sends it as a bearer token. [Focus authentication](https://engineering.toggl.com/docs/focus/start/authentication/)

## Configuration

The login keychain password item is named `io.github.chriamue.macropad-time-tracker.toggl`, with account name `api-token` and a Focus token (`toggl_sk_…`) as its password. All Toggl keys share this item. Enter each key's IDs as `organization/workspace/project`, for example `123/456/789`. [Workspaces](https://engineering.toggl.com/docs/focus/api/organization/#get-list-workspaces) · [Projects](https://engineering.toggl.com/docs/focus/api/projects/)

## Tracking

| Operation | Endpoint under `/organizations/{organization_id}/workspaces/{workspace_id}` |
|---|---|
| Get the user's current timer | `GET /tracking/current` |
| Start an activity for the configured project | `POST /tracking/start` |
| Stop the user's current timer | `POST /tracking/stop` |

The provider checks the current timer before starting or stopping. At stop it compares the entry and workspace IDs to the IDs saved at start. The Focus stop endpoint acts on the current timer and has no entry ID parameter. An external client can change the timer between the check and the stop request. [Focus tracking API](https://engineering.toggl.com/docs/focus/api/tracking/)
