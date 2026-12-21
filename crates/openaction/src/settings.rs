use std::time::Duration;

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TimerSettings {
    focus_seconds: u32,
    alert_seconds: u32,
    pub(crate) alert_sound: bool,
    pub(crate) focus_background: Option<String>,
    pub(crate) focus_background_image: Option<String>,
    pub(crate) focus_title: Option<String>,
    pub(crate) tracking_project: Option<String>,
}

impl Default for TimerSettings {
    fn default() -> Self {
        Self {
            focus_seconds: 25 * 60,
            alert_seconds: 3,
            alert_sound: true,
            focus_background: Some("#453930".into()),
            focus_background_image: None,
            focus_title: None,
            tracking_project: None,
        }
    }
}

impl TimerSettings {
    pub(crate) fn focus_duration(&self) -> Duration {
        Duration::from_secs(self.focus_seconds.clamp(1, 86_400).into())
    }

    pub(crate) fn alert_duration(&self) -> Duration {
        Duration::from_secs(self.alert_seconds.clamp(1, 60).into())
    }
}
