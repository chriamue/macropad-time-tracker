use std::{
    num::NonZeroU64,
    sync::Arc,
    time::{Duration, SystemTime},
};

use chrono::{DateTime, Utc};
use macropad_time_tracker_core::{EntryId, ProjectId, TrackingProvider};
use reqwest::{Client, Method, RequestBuilder, StatusCode, redirect::Policy};
use tokio::sync::Mutex;

use crate::{
    error::TogglError,
    payload::{StartEntry, StopEntry, TimeEntry},
};

const API: &str = "https://focus.toggl.com/api";

pub struct TogglTracker {
    client: Client,
    read_token: Arc<dyn Fn() -> Option<String> + Send + Sync>,
    tracking: Mutex<()>,
}

impl TogglTracker {
    pub fn new(
        read_token: impl Fn() -> Option<String> + Send + Sync + 'static,
    ) -> Result<Self, TogglError> {
        Ok(Self {
            client: Client::builder()
                .https_only(true)
                .redirect(Policy::none())
                .retry(reqwest::retry::never())
                .timeout(Duration::from_secs(8))
                .build()?,
            read_token: Arc::new(read_token),
            tracking: Mutex::new(()),
        })
    }

    pub(super) async fn token(&self) -> Result<String, TogglError> {
        let read_token = Arc::clone(&self.read_token);
        tokio::task::spawn_blocking(move || read_token())
            .await
            .ok()
            .flatten()
            .filter(|token| !token.is_empty())
            .ok_or(TogglError::Token)
    }

    pub(super) fn request(&self, method: Method, path: &str, token: &str) -> RequestBuilder {
        self.client
            .request(method, format!("{API}{path}"))
            .bearer_auth(token)
    }

    async fn current(&self, path: &str, token: &str) -> Result<Option<TimeEntry>, TogglError> {
        let response = self
            .request(Method::GET, &format!("{path}/current"), token)
            .send()
            .await?
            .error_for_status()?;
        match response.status() {
            StatusCode::NO_CONTENT => Ok(None),
            StatusCode::OK => Ok(response.json().await?),
            _ => Err(TogglError::Unconfirmed),
        }
    }
}

impl TrackingProvider for TogglTracker {
    type Error = TogglError;

    async fn start(
        &self,
        project: ProjectId,
        description: String,
        started_at: SystemTime,
    ) -> Result<EntryId, TogglError> {
        let (organization, workspace, project_id) = ids(&project.0).ok_or(TogglError::Project)?;
        let path = tracking_path(organization, workspace);
        let _tracking = self.tracking.lock().await;
        let token = self.token().await?;
        if self.current(&path, &token).await?.is_some() {
            return Err(TogglError::AlreadyRunning);
        }

        let entry: TimeEntry = self
            .request(Method::POST, &format!("{path}/start"), &token)
            .json(&StartEntry {
                project_id,
                description: &description,
                start: DateTime::<Utc>::from(started_at).to_rfc3339(),
                kind: "activity",
            })
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        if entry.workspace_id != workspace || entry.duration.is_some() {
            return Err(TogglError::Unconfirmed);
        }
        Ok(EntryId(format!("{organization}/{workspace}/{}", entry.id)))
    }

    async fn stop(&self, entry: &EntryId) -> Result<(), TogglError> {
        let (organization, workspace, id) = ids(&entry.0).ok_or(TogglError::Entry)?;
        let path = tracking_path(organization, workspace);
        let _tracking = self.tracking.lock().await;
        let token = self.token().await?;
        let is_ours = |current: &TimeEntry| current.id == id && current.workspace_id == workspace;

        // Focus stops the user's current timer across workspaces. Check ownership first.
        if !self
            .current(&path, &token)
            .await?
            .as_ref()
            .is_some_and(is_ours)
        {
            return Ok(());
        }

        let result = async {
            let entry: TimeEntry = self
                .request(Method::POST, &format!("{path}/stop"), &token)
                .json(&StopEntry {
                    end: DateTime::<Utc>::from(SystemTime::now()).to_rfc3339(),
                })
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?;
            if is_ours(&entry) && entry.duration.is_some() {
                Ok(())
            } else {
                Err(TogglError::Unconfirmed)
            }
        }
        .await;

        // A lost response can leave the original entry already stopped.
        if result.is_err()
            && matches!(self.current(&path, &token).await, Ok(current) if !current.as_ref().is_some_and(is_ours))
        {
            return Ok(());
        }
        result
    }
}

fn tracking_path(organization: NonZeroU64, workspace: NonZeroU64) -> String {
    format!("/organizations/{organization}/workspaces/{workspace}/tracking")
}

fn ids(value: &str) -> Option<(NonZeroU64, NonZeroU64, NonZeroU64)> {
    let (organization, value) = value.split_once('/')?;
    let (workspace, entity) = value.split_once('/')?;
    Some((
        organization.parse().ok()?,
        workspace.parse().ok()?,
        entity.parse().ok()?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_requests_use_scoped_paths_and_bearer_auth() {
        let tracker = TogglTracker::new(|| None).unwrap();
        let (organization, workspace, project) = ids("123/456/789").unwrap();
        let path = tracking_path(organization, workspace);
        let request = tracker
            .request(Method::POST, &format!("{path}/start"), "test-token")
            .json(&StartEntry {
                project_id: project,
                description: "Focus",
                start: "2026-12-20T12:00:00Z".into(),
                kind: "activity",
            })
            .build()
            .unwrap();

        assert_eq!(
            request.url().as_str(),
            "https://focus.toggl.com/api/organizations/123/workspaces/456/tracking/start"
        );
        assert_eq!(request.headers()["authorization"], "Bearer test-token");
        assert!(request.headers()["authorization"].is_sensitive());
        assert_eq!(
            request.body().unwrap().as_bytes().unwrap(),
            br#"{"project_id":789,"description":"Focus","start":"2026-12-20T12:00:00Z","type":"activity"}"#
        );
        assert!(ids("456/789").is_none());
    }
}
