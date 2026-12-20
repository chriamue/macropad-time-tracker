use thiserror::Error;

#[derive(Debug, Error)]
pub enum TogglError {
    #[error("Toggl Focus requires organization/workspace/project IDs")]
    Project,
    #[error("invalid Toggl entry ID")]
    Entry,
    #[error("Toggl Focus API token is unavailable")]
    Token,
    #[error("Toggl already has a running time entry")]
    AlreadyRunning,
    #[error("Toggl returned a response that did not confirm the requested operation")]
    Unconfirmed,
    #[error("Toggl request failed: {0}")]
    Request(#[from] reqwest::Error),
}
