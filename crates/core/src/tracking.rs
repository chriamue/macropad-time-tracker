#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectId(pub String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryId(pub String);

#[derive(Debug, PartialEq, Eq)]
pub enum TrackingEffect {
    Start(ProjectId),
    Stop(EntryId),
}
