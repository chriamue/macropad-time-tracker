use std::num::NonZeroU64;

use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub(super) struct StartEntry<'a> {
    pub(super) project_id: NonZeroU64,
    pub(super) description: &'a str,
    pub(super) start: String,
    #[serde(rename = "type")]
    pub(super) kind: &'static str,
}

#[derive(Serialize)]
pub(super) struct StopEntry {
    pub(super) end: String,
}

#[derive(Deserialize)]
pub(super) struct TimeEntry {
    pub(super) id: NonZeroU64,
    pub(super) workspace_id: NonZeroU64,
    pub(super) duration: Option<u64>,
}
