use std::time::Duration;

/// Connects the reusable timer action to a host plugin's manifest and key images.
pub trait KeyStyle: Send + Sync + 'static {
    const UUID: &'static str;

    fn display(&self, face: TimerFace) -> KeyDisplay;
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
