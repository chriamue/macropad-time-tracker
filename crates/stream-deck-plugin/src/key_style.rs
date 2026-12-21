use macropad_time_tracker_openaction::{KeyDisplay, KeyStyle, TimerFace};

#[derive(Clone, Copy)]
pub(crate) struct StreamDeckKey;

impl KeyStyle for StreamDeckKey {
    const UUID: &'static str = "io.github.chriamue.macropad-time-tracker.timer";

    fn focus_image(&self, color: Option<&str>, image: Option<&str>) -> Option<String> {
        crate::key_image::focus_image(color, image)
    }

    fn choose_focus_background() -> Result<Option<String>, &'static str> {
        crate::image_picker::choose_background()
    }

    fn play_alert_sound(&self) {
        crate::alert_sound::play();
    }

    fn display(&self, face: TimerFace) -> KeyDisplay {
        let (title, state) = match face {
            TimerFace::Idle => ("Focus".into(), 0),
            TimerFace::Starting => ("Starting…".into(), 0),
            TimerFace::StartFailed => ("Start failed".into(), 0),
            TimerFace::Running { remaining } => {
                let seconds = remaining.as_secs() + u64::from(remaining.subsec_nanos() != 0);
                (format!("{:02}:{:02}", seconds / 60, seconds % 60), 0)
            }
            TimerFace::Stopping => ("Stopping…".into(), 0),
            TimerFace::StopFailed => ("Retry stop".into(), 0),
            TimerFace::Alerting { elapsed } => {
                let bright = (elapsed.as_millis() / 500).is_multiple_of(2);
                ("Done".into(), u16::from(bright))
            }
        };
        KeyDisplay { title, state }
    }
}

#[cfg(feature = "toggl")]
#[derive(Clone, Copy)]
pub(crate) struct TogglKey;

#[cfg(feature = "toggl")]
impl KeyStyle for TogglKey {
    const UUID: &'static str = "io.github.chriamue.macropad-time-tracker.toggl-timer";

    /// Uses a custom icon only when one is chosen, so the default Toggl artwork stays otherwise.
    fn focus_image(&self, _color: Option<&str>, image: Option<&str>) -> Option<String> {
        crate::key_image::focus_image(None, Some(image?))
    }

    fn choose_focus_background() -> Result<Option<String>, &'static str> {
        crate::image_picker::choose_background()
    }

    fn play_alert_sound(&self) {
        crate::alert_sound::play();
    }

    fn display(&self, face: TimerFace) -> KeyDisplay {
        if matches!(face, TimerFace::Idle) {
            return KeyDisplay {
                title: "Toggl".into(),
                state: 0,
            };
        }
        StreamDeckKey.display(face)
    }
}
