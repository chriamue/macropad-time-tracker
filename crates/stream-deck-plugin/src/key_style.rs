use macropad_time_tracker_openaction::{KeyDisplay, KeyStyle, TimerFace};

#[derive(Clone, Copy)]
pub(crate) struct StreamDeckKey;

impl KeyStyle for StreamDeckKey {
    const UUID: &'static str = "io.github.chriamue.macropad-time-tracker.timer";

    fn focus_image(&self, background: &str) -> Option<String> {
        crate::key_image::focus_image(background)
    }

    fn display(&self, face: TimerFace) -> KeyDisplay {
        let (title, state) = match face {
            TimerFace::Idle => ("Focus".into(), 0),
            TimerFace::Running { remaining } => {
                let seconds = remaining.as_secs() + u64::from(remaining.subsec_nanos() != 0);
                (format!("{:02}:{:02}", seconds / 60, seconds % 60), 0)
            }
            TimerFace::Alerting { elapsed } => {
                let bright = (elapsed.as_millis() / 500).is_multiple_of(2);
                ("Done".into(), u16::from(bright))
            }
        };
        KeyDisplay { title, state }
    }
}
