use std::{
    sync::Arc,
    time::{Duration, SystemTime},
};

use macropad_time_tracker_core::{
    EntryId, FocusSession, ProjectId, SessionEvent, SessionState, StateMachine, TrackingEffect,
};
use openaction::{Instance, OpenActionResult};

use crate::{KeyDisplay, KeyStyle, TimerFace, TimerSettings};

#[derive(Default)]
pub(crate) struct TimerKey {
    session: FocusSession,
    display: Option<KeyDisplay>,
    tracking_failed: bool,
    focus_background: Option<String>,
    focus_background_image: Option<String>,
    focus_title: Option<String>,
    focus_image: Option<Arc<str>>,
    shown_focus_image: Option<(u16, Arc<str>)>,
    focus_elapsed: bool,
    alert_muted: bool,
}

impl TimerKey {
    pub(crate) fn configure(&mut self, style: &impl KeyStyle, settings: &TimerSettings) {
        self.focus_title.clone_from(&settings.focus_title);
        self.alert_muted = !settings.alert_sound;
        if self.focus_background != settings.focus_background
            || self.focus_background_image != settings.focus_background_image
        {
            self.focus_image = style
                .focus_image(
                    settings.focus_background.as_deref(),
                    settings.focus_background_image.as_deref(),
                )
                .map(Arc::from);
            self.focus_background.clone_from(&settings.focus_background);
            self.focus_background_image
                .clone_from(&settings.focus_background_image);
        }
    }

    pub(crate) fn invalidate_display(&mut self) {
        self.display = None;
    }

    pub(crate) fn can_discard(&self) -> bool {
        self.display.is_none() && matches!(self.session.state(), SessionState::Idle)
    }

    pub(crate) fn press(
        &mut self,
        now: SystemTime,
        key_id: &str,
        settings: &TimerSettings,
    ) -> Option<TrackingEffect> {
        if let Some(effect) = self.advance(now) {
            return Some(effect);
        }
        let event = match self.session.state() {
            SessionState::Idle => SessionEvent::Start {
                project: ProjectId(
                    settings
                        .tracking_project
                        .as_deref()
                        .unwrap_or(key_id)
                        .into(),
                ),
                focus_duration: settings.focus_duration(),
                alert_duration: settings.alert_duration(),
            },
            SessionState::Running { entry, .. } => SessionEvent::Pause {
                entry: entry.clone(),
            },
            SessionState::Stopping { entry, .. } if self.tracking_failed => {
                self.tracking_failed = false;
                return Some(TrackingEffect::Stop(entry.clone()));
            }
            _ => return None,
        };
        self.tracking_failed = false;
        self.apply(event)
    }

    fn apply(&mut self, event: SessionEvent) -> Option<TrackingEffect> {
        match self.session.transition(event) {
            Ok(effect) => effect,
            Err(error) => {
                eprintln!("Focus timer transition failed: {error}");
                None
            }
        }
    }

    pub(crate) fn confirm_start(&mut self, entry: Option<EntryId>, started_at: SystemTime) {
        self.tracking_failed = entry.is_none();
        self.apply(match entry {
            Some(entry) => SessionEvent::Started { entry, started_at },
            None => SessionEvent::StartRejected,
        });
    }

    pub(crate) fn confirm_stop(&mut self, entry: EntryId, stopped: bool) {
        self.tracking_failed = !stopped;
        if stopped {
            self.apply(SessionEvent::Stopped {
                entry,
                at: SystemTime::now(),
            });
        }
    }

    /// Returns `true` once after the focus time ran out, unless the alert sound is off.
    pub(crate) fn take_alert_sound(&mut self) -> bool {
        std::mem::take(&mut self.focus_elapsed) && !self.alert_muted
    }

    pub(crate) fn advance(&mut self, now: SystemTime) -> Option<TrackingEffect> {
        let event = match self.session.state() {
            SessionState::Running {
                entry,
                started_at,
                focus_duration,
                ..
            } if elapsed(*started_at, now) >= *focus_duration => SessionEvent::TimerElapsed {
                entry: entry.clone(),
                at: now,
            },
            SessionState::Alerting {
                entry,
                started_at,
                duration,
            } if elapsed(*started_at, now) >= *duration => SessionEvent::AlertElapsed {
                entry: entry.clone(),
                at: now,
            },
            _ => return None,
        };
        self.focus_elapsed |= matches!(event, SessionEvent::TimerElapsed { .. });
        self.apply(event)
    }

    pub(crate) async fn render(
        &mut self,
        instance: &Instance,
        style: &impl KeyStyle,
        now: SystemTime,
    ) -> OpenActionResult<()> {
        let face = match self.session.state() {
            SessionState::Running {
                started_at,
                focus_duration,
                ..
            } => TimerFace::Running {
                remaining: focus_duration.saturating_sub(elapsed(*started_at, now)),
            },
            SessionState::Alerting { started_at, .. } => TimerFace::Alerting {
                elapsed: elapsed(*started_at, now),
            },
            SessionState::Idle if self.tracking_failed => TimerFace::StartFailed,
            SessionState::Idle => TimerFace::Idle,
            SessionState::Starting { .. } => TimerFace::Starting,
            SessionState::Stopping { .. } if self.tracking_failed => TimerFace::StopFailed,
            SessionState::Stopping { .. } => TimerFace::Stopping,
        };
        let idle = matches!(&face, TimerFace::Idle);
        let show_focus_background = !matches!(&face, TimerFace::Alerting { .. });
        let mut display = style.display(face);
        if idle
            && let Some(title) = self
                .focus_title
                .as_deref()
                .map(str::trim)
                .filter(|title| !title.is_empty())
        {
            display.title = title.into();
        }
        let focus_image = self.focus_image.as_ref().filter(|_| show_focus_background);
        let image_changed = match (&self.shown_focus_image, focus_image) {
            (Some((state, shown)), Some(image)) => *state != display.state || shown != image,
            (None, None) => false,
            _ => true,
        };
        if image_changed || (self.display.is_none() && focus_image.is_some()) {
            if let Some((state, _)) = &self.shown_focus_image
                && (focus_image.is_none() || *state != display.state)
            {
                instance.set_image(None::<&str>, Some(*state)).await?;
            }
            if let Some(image) = focus_image {
                instance
                    .set_image(Some(image.as_ref()), Some(display.state))
                    .await?;
            }
            self.shown_focus_image = focus_image.map(|image| (display.state, Arc::clone(image)));
        }
        if self.display.as_ref() != Some(&display) {
            instance
                .set_title(Some(display.title.as_str()), Some(display.state))
                .await?;
        }
        if self
            .display
            .as_ref()
            .is_none_or(|previous| previous.state != display.state)
        {
            instance.set_state(display.state).await?;
        }
        self.display = Some(display);
        Ok(())
    }
}

fn elapsed(started_at: SystemTime, now: SystemTime) -> Duration {
    now.duration_since(started_at).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_expiry_stop_stays_bound_to_the_same_entry_until_retry() {
        let mut key = TimerKey::default();
        let settings = TimerSettings::default();
        let started_at = SystemTime::UNIX_EPOCH;
        let expiry = started_at + settings.focus_duration();
        let entry = EntryId("123/456".into());

        assert!(matches!(
            key.press(started_at, "key", &settings),
            Some(TrackingEffect::Start(_))
        ));
        key.confirm_start(Some(entry.clone()), started_at);
        assert_eq!(
            key.advance(expiry),
            Some(TrackingEffect::Stop(entry.clone()))
        );
        assert!(key.take_alert_sound());
        assert!(!key.take_alert_sound());
        assert_eq!(key.press(expiry, "key", &settings), None);

        key.confirm_stop(entry.clone(), false);
        assert_eq!(key.advance(expiry), None);
        assert_eq!(
            key.press(expiry, "key", &settings),
            Some(TrackingEffect::Stop(entry.clone()))
        );
        key.confirm_stop(entry, true);

        assert!(matches!(key.session.state(), SessionState::Alerting { .. }));
    }

    #[test]
    fn disabled_alert_sound_stays_silent_when_time_runs_out() {
        let mut key = TimerKey::default();
        let settings: TimerSettings = serde_json::from_str(r#"{"alertSound":false}"#).unwrap();
        let started_at = SystemTime::UNIX_EPOCH;
        key.configure(&NoStyle, &settings);

        key.press(started_at, "key", &settings);
        key.confirm_start(Some(EntryId("entry".into())), started_at);
        assert!(
            key.advance(started_at + settings.focus_duration())
                .is_some()
        );
        assert!(!key.take_alert_sound());
    }

    #[test]
    fn alert_sound_is_on_by_default() {
        let settings: TimerSettings = serde_json::from_str("{}").unwrap();
        assert!(settings.alert_sound);
    }

    struct NoStyle;

    impl KeyStyle for NoStyle {
        const UUID: &'static str = "test.timer";

        fn display(&self, _: TimerFace) -> KeyDisplay {
            unreachable!("this test does not render a key")
        }
    }
}
