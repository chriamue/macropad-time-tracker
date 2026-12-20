#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectId(pub String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryId(pub String);

#[derive(Debug, PartialEq, Eq)]
pub enum TrackingEffect {
    Start(ProjectId),
    Stop(EntryId),
}
use std::{fmt::Display, future::Future, time::SystemTime};

/// Executes tracking effects outside the focus session state machine.
pub trait TrackingProvider: Send + Sync + 'static {
    type Error: Display + Send;

    fn start(
        &self,
        project: ProjectId,
        description: String,
        started_at: SystemTime,
    ) -> impl Future<Output = Result<EntryId, Self::Error>> + Send;

    fn stop(&self, entry: &EntryId) -> impl Future<Output = Result<(), Self::Error>> + Send;
}
