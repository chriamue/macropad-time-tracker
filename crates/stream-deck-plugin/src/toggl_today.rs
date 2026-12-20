use std::{collections::HashMap, num::NonZeroU64, sync::Arc, time::Duration};

use macropad_time_tracker_toggl::{TogglError, TogglTracker};
use openaction::{Action, Instance, OpenActionResult, async_trait, get_instance};
use serde::{Deserialize, Serialize};
use tokio::{
    sync::{Mutex, watch},
    task::JoinHandle,
    time,
};

const DEFAULT_REFRESH_MINUTES: u32 = 15;

#[derive(Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
enum Scope {
    #[default]
    Personal,
    Workspace,
}

#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct TodaySettings {
    scope: Scope,
    workspace_id: String,
    refresh_minutes: u32,
}

impl Default for TodaySettings {
    fn default() -> Self {
        Self {
            scope: Scope::default(),
            workspace_id: String::new(),
            refresh_minutes: DEFAULT_REFRESH_MINUTES,
        }
    }
}

impl TodaySettings {
    fn refresh_interval(&self) -> Duration {
        Duration::from_secs(u64::from(self.refresh_minutes.max(1)) * 60)
    }
}

pub(crate) struct TogglToday {
    provider: Arc<TogglTracker>,
    keys: Mutex<HashMap<String, Refresh>>,
    activity: watch::Sender<()>,
}

struct Refresh {
    settings: TodaySettings,
    task: JoinHandle<()>,
}

impl Drop for Refresh {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl TogglToday {
    pub(crate) fn new(provider: TogglTracker, activity: watch::Sender<()>) -> Self {
        Self {
            provider: Arc::new(provider),
            keys: Mutex::default(),
            activity,
        }
    }

    async fn ensure_polling(&self, id: &str, settings: &TodaySettings) {
        let mut keys = self.keys.lock().await;
        if let Some(key) = keys.get(id)
            && key.settings == *settings
            && !key.task.is_finished()
        {
            return;
        }
        let id = id.to_owned();
        let task = tokio::spawn(poll(
            id.clone(),
            settings.clone(),
            Arc::clone(&self.provider),
            self.activity.subscribe(),
        ));
        keys.insert(
            id,
            Refresh {
                settings: settings.clone(),
                task,
            },
        );
    }
}

#[async_trait]
impl Action for TogglToday {
    const UUID: &'static str = "io.github.chriamue.macropad-time-tracker.toggl-today";
    type Settings = TodaySettings;

    async fn will_appear(
        &self,
        instance: &Instance,
        settings: &TodaySettings,
    ) -> OpenActionResult<()> {
        self.ensure_polling(&instance.instance_id, settings).await;
        Ok(())
    }

    async fn did_receive_settings(
        &self,
        instance: &Instance,
        settings: &TodaySettings,
    ) -> OpenActionResult<()> {
        if self.keys.lock().await.contains_key(&instance.instance_id) {
            self.ensure_polling(&instance.instance_id, settings).await;
        }
        Ok(())
    }

    async fn key_down(
        &self,
        instance: &Instance,
        settings: &TodaySettings,
    ) -> OpenActionResult<()> {
        self.ensure_polling(&instance.instance_id, settings).await;
        self.activity.send_replace(());
        if settings.scope == Scope::Personal {
            openaction::open_url("https://app.toggl.com/".into()).await?;
        }
        Ok(())
    }

    async fn will_disappear(&self, instance: &Instance, _: &TodaySettings) -> OpenActionResult<()> {
        self.keys.lock().await.remove(&instance.instance_id);
        Ok(())
    }
}

async fn poll(
    id: String,
    settings: TodaySettings,
    provider: Arc<TogglTracker>,
    mut activity: watch::Receiver<()>,
) {
    let Some(instance) = get_instance(id).await else {
        return;
    };
    let period = settings.refresh_interval();
    let mut interval = time::interval_at(time::Instant::now() + period, period);
    interval.set_missed_tick_behavior(time::MissedTickBehavior::Skip);
    loop {
        activity.borrow_and_update();
        let title = title(&settings, &provider).await;
        if let Err(error) = instance.set_title(Some(title), None).await {
            eprintln!("Could not display Toggl time total: {error}");
            return;
        }
        tokio::select! {
            _ = interval.tick() => {}
            result = activity.changed() => {
                if result.is_err() {
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_settings_default_to_fifteen_minutes_and_saved_intervals_override_it() {
        let old: TodaySettings =
            serde_json::from_str(r#"{"scope":"workspace","workspaceId":"456"}"#).unwrap();
        let updated: TodaySettings = serde_json::from_str(r#"{"refreshMinutes":30}"#).unwrap();
        assert_eq!(old.refresh_interval(), Duration::from_secs(900));
        assert_eq!(updated.refresh_interval(), Duration::from_secs(1800));
    }
}

async fn title(settings: &TodaySettings, provider: &TogglTracker) -> String {
    let (label, total) = match settings.scope {
        Scope::Personal => ("My time", provider.my_time_today().await),
        Scope::Workspace => {
            let Ok(workspace) = settings.workspace_id.parse::<NonZeroU64>() else {
                return "Set workspace".into();
            };
            ("Workspace", provider.workspace_time_today(workspace).await)
        }
    };
    match total {
        Ok(total) => {
            let minutes = total.as_secs() / 60;
            format!("{label}\n{}:{:02}", minutes / 60, minutes % 60)
        }
        Err(error) => {
            eprintln!("Could not load Toggl time total: {error}");
            match error {
                TogglError::Token => "Check token",
                TogglError::Request(ref error) => {
                    match error.status().map(|status| status.as_u16()) {
                        Some(401) => "Check token",
                        Some(403) => "No access",
                        Some(402 | 429) => "API limit",
                        _ => "Refresh failed",
                    }
                }
                _ => "Refresh failed",
            }
            .into()
        }
    }
}
