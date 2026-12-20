use std::{num::NonZeroU64, time::Duration};

use chrono::{DateTime, FixedOffset, Local, NaiveDate, TimeZone, Utc};
use reqwest::Method;
use serde::Deserialize;
use serde_json::json;

use crate::{TogglError, TogglTracker};

#[derive(Deserialize)]
#[serde(untagged)]
enum Workspaces {
    List(Vec<Workspace>),
    Wrapped { items: Vec<Workspace> },
}

#[derive(Deserialize)]
struct Workspace {
    id: NonZeroU64,
    organization_id: NonZeroU64,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum TimeEntries {
    List(Vec<LoggedEntry>),
    Wrapped { items: Vec<LoggedEntry> },
}

#[derive(Deserialize)]
struct LoggedEntry {
    start: Option<DateTime<FixedOffset>>,
    duration: Option<u64>,
}

#[derive(Deserialize)]
struct WorkspaceReport {
    data_json_row: Vec<WorkspaceTotal>,
}

#[derive(Deserialize)]
struct WorkspaceTotal {
    #[serde(
        rename = "sum(duration)",
        alias = "sum_duration",
        deserialize_with = "Deserialize::deserialize"
    )]
    seconds: Option<u64>,
}

impl TogglTracker {
    /// Sums the signed-in user's completed entries across their Focus workspaces.
    pub async fn my_time_today(&self) -> Result<Duration, TogglError> {
        let now = Local::now();
        let midnight = now.date_naive().and_time(chrono::NaiveTime::MIN);
        // Some timezones skip midnight when the clocks move forward.
        let from = (0..24 * 60)
            .find_map(|minute| {
                let wall_time = midnight + chrono::TimeDelta::minutes(minute);
                Local.from_local_datetime(&wall_time).earliest()
            })
            .ok_or(TogglError::DayBoundary)?
            .to_utc();
        let until = now.to_utc();
        let token = self.token().await?;
        let workspaces: Workspaces = self
            .request(Method::GET, "/workspaces", &token)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        let (Workspaces::List(workspaces) | Workspaces::Wrapped { items: workspaces }) = workspaces;
        let mut seconds = 0u64;
        for workspace in workspaces {
            let path = format!(
                "/organizations/{}/workspaces/{}/time-entries/stream",
                workspace.organization_id, workspace.id
            );
            let entries: TimeEntries = self
                .request(Method::GET, &path, &token)
                .query(&[
                    ("date_from", from.to_rfc3339()),
                    ("date_to", until.to_rfc3339()),
                    ("tracked_only", "true".into()),
                    ("include_taskless", "true".into()),
                ])
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?;
            let (TimeEntries::List(entries) | TimeEntries::Wrapped { items: entries }) = entries;
            for entry in entries {
                seconds = seconds.saturating_add(entry.seconds_within(from, until));
            }
        }
        Ok(Duration::from_secs(seconds))
    }

    /// Returns the completed time visible to the token holder in a workspace report for today.
    pub async fn workspace_time_today(
        &self,
        workspace: NonZeroU64,
    ) -> Result<Duration, TogglError> {
        let token = self.token().await?;
        let date = Local::now().date_naive();
        let report: WorkspaceReport = self
            .request(
                Method::POST,
                &format!("/reports/workspaces/{workspace}/query"),
                &token,
            )
            .query(&[("response_format", "json_row")])
            .json(&workspace_query(date))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        let seconds = match report.data_json_row.as_slice() {
            [] => 0,
            [total] => total.seconds.unwrap_or_default(),
            _ => return Err(TogglError::TimeTotal),
        };
        Ok(Duration::from_secs(seconds))
    }
}

fn workspace_query(date: NaiveDate) -> serde_json::Value {
    let date = date.to_string();
    json!({
        "period": { "from": date, "to": date },
        "aggregations": [{ "function": "sum", "property": "duration" }]
    })
}

impl LoggedEntry {
    fn seconds_within(&self, from: DateTime<Utc>, until: DateTime<Utc>) -> u64 {
        let Some((start, seconds)) = self.start.zip(self.duration) else {
            return 0;
        };
        let start = start.to_utc();
        let Some(stop) = chrono::TimeDelta::from_std(Duration::from_secs(seconds))
            .ok()
            .and_then(|duration| start.checked_add_signed(duration))
        else {
            return 0;
        };
        stop.min(until)
            .signed_duration_since(start.max(from))
            .num_seconds()
            .max(0) as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn personal_total_counts_only_the_completed_portion_inside_today() {
        let entries: Vec<LoggedEntry> = serde_json::from_str(
            r#"[
                {"start":"2026-12-19T23:30:00+01:00","duration":3600},
                {"start":"2026-12-20T08:30:00+01:00","duration":3600},
                {"start":"2026-12-20T08:50:00+01:00"},
                {"duration":3600}
            ]"#,
        )
        .unwrap();
        let from = "2026-12-19T23:00:00Z".parse().unwrap();
        let until = "2026-12-20T08:00:00Z".parse().unwrap();
        let seconds = entries
            .iter()
            .map(|entry| entry.seconds_within(from, until))
            .sum::<u64>();
        assert_eq!(seconds, 3600);
    }

    #[test]
    fn workspace_report_requires_the_duration_column() {
        let report: WorkspaceReport =
            serde_json::from_str(r#"{"data_json_row":[{"sum(duration)":7200}]}"#).unwrap();
        assert_eq!(report.data_json_row[0].seconds, Some(7200));
        let no_time: WorkspaceReport =
            serde_json::from_str(r#"{"data_json_row":[{"sum(duration)":null}]}"#).unwrap();
        assert_eq!(no_time.data_json_row[0].seconds, None);
        assert!(serde_json::from_str::<WorkspaceReport>(r#"{"data_json_row":[{}]}"#).is_err());
    }
}
