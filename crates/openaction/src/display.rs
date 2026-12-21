use std::time::Duration;

/// Connects the reusable timer action to a host plugin's manifest and key images.
pub trait KeyStyle: Send + Sync + 'static {
    const UUID: &'static str;

    fn display(&self, face: TimerFace) -> KeyDisplay;

    /// Optional image data for the idle and running key.
    fn focus_image(&self, _color: Option<&str>, _image: Option<&str>) -> Option<String> {
        None
    }

    /// Plays a short sound when the focus time is over. Must not block.
    fn play_alert_sound(&self) {}

    /// Opens the host file picker and returns a prepared background, or `None` on cancellation.
    fn choose_focus_background() -> Result<Option<String>, &'static str> {
        Err("Image selection is unavailable on this host.")
    }
}

pub enum TimerFace {
    Idle,
    Starting,
    StartFailed,
    Running { remaining: Duration },
    Stopping,
    StopFailed,
    Alerting { elapsed: Duration },
}

#[derive(PartialEq, Eq)]
pub struct KeyDisplay {
    pub title: String,
    /// State index in the host plugin's action manifest.
    pub state: u16,
}
