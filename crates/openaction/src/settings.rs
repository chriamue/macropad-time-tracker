use std::time::Duration;

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TimerSettings {
    focus_seconds: u32,
    alert_seconds: u32,
}

impl Default for TimerSettings {
    fn default() -> Self {
        Self {
            focus_seconds: 25 * 60,
            alert_seconds: 3,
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
