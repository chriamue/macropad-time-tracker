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

### 1. Get a Toggl Focus API key

1. Sign in at `app.toggl.com`. Open **Settings**, select **Toggl account**, and scroll down to **API token**. [Toggl web app](https://app.toggl.com/)
2. Select an **Expiry date** and generate a token. If the screen shows **Refresh**, use it only to replace your current token. This revokes the previous token.
3. Copy the full token as soon as it appears, including the `toggl_sk_` prefix. Toggl displays it once. [Toggl API key documentation](https://engineering.toggl.com/docs/focus/start/authentication/)

### 2. Add the key to macOS Keychain

1. Open **Keychain Access** using Spotlight.
2. Select the **login** keychain in the sidebar and press **⌘N** to create a password item. If the item already exists, update its password instead. [Keychain Access shortcuts](https://support.apple.com/en-us/guide/keychain-access/kyca699a9058/mac)
3. Enter the following values and save.

   - **Keychain Item Name** — `io.github.chriamue.macropad-time-tracker.toggl`
   - **Account Name** — `api-token`
   - **Password** — the full Toggl Focus API key

All Toggl Focus Timer buttons share this item. macOS may prompt for permission when the plugin first reads it. Changes to the password take effect on the next tracking request.

### 3. Find the organization, workspace, and project IDs

In the Toggl web app, switch to the workspace that contains the project. Open **Projects**, select the project by name, and read the numbers in the browser's address bar. [Toggl Projects overview](https://docs.toggl.com/overview-of-the-projects-page) · [Project URL example from Toggl Support](https://community.toggl.com/t/toggl-2-0-faqs-when-switching-from-toggl-plan/3242?page=2)

The table shows how to read `https://app.toggl.com/123/workspaces/456/projects/789`.

| Number | ID |
|---|---|
| `123`, before `/workspaces/` | Organization |
| `456`, after `/workspaces/` | Workspace |
| `789`, after `/projects/` | Project |

### 4. Configure the Stream Deck button

With the plugin installed, open Stream Deck and add **Toggl Focus Timer** to a key. In **Toggl project**, enter the three IDs as `organization/workspace/project`, with both slashes and no spaces. For the example URL above, enter `123/456/789`. Set the focus duration and press the key to start a session.

## Tracking

| Operation | Endpoint under `/organizations/{organization_id}/workspaces/{workspace_id}` |
|---|---|
| Get the user's current timer | `GET /tracking/current` |
| Start an activity for the configured project | `POST /tracking/start` |
| Stop the user's current timer | `POST /tracking/stop` |

The provider checks the current timer before starting or stopping. At stop it compares the entry and workspace IDs to the IDs saved at start. The Focus stop endpoint acts on the current timer and has no entry ID parameter. An external client can change the timer between the check and the stop request. [Focus tracking API](https://engineering.toggl.com/docs/focus/api/tracking/)
