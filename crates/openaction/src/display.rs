use std::time::Duration;

/// Connects the reusable timer action to a host plugin's manifest and key images.
pub trait KeyStyle: Send + Sync + 'static {
    const UUID: &'static str;

    fn display(&self, face: TimerFace) -> KeyDisplay;

    /// Optional image data for the idle and running key when a background color is configured.
    fn focus_image(&self, _background: &str) -> Option<String> {
        None
    }
}

pub enum TimerFace {
    Idle,
    Running { remaining: Duration },
    Alerting { elapsed: Duration },
}

#[derive(PartialEq, Eq)]
pub struct KeyDisplay {
    pub title: String,
    /// State index in the host plugin's action manifest.
    pub state: u16,
}
