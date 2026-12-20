use std::time::{Duration, SystemTime};

use macropad_time_tracker_core::{
    EntryId, FocusSession, ProjectId, SessionEvent, SessionState, StateMachine, TrackingEffect,
};
use openaction::{Instance, OpenActionResult};

use crate::{KeyDisplay, KeyStyle, TimerFace, TimerSettings};

#[derive(Default)]
pub(crate) struct TimerKey {
    session: FocusSession,
    display: Option<KeyDisplay>,
}

impl TimerKey {
    pub(crate) fn invalidate_display(&mut self) {
        self.display = None;
    }

    pub(crate) fn can_discard(&self) -> bool {
        self.display.is_none() && matches!(self.session.state(), SessionState::Idle)
    }

    pub(crate) fn press(&mut self, now: SystemTime, key_id: &str, settings: &TimerSettings) {
        self.advance(now, key_id);
        let event = match self.session.state() {
            SessionState::Idle => SessionEvent::Start {
                project: ProjectId(key_id.to_owned()),
                focus_duration: settings.focus_duration(),
                alert_duration: settings.alert_duration(),
            },
            SessionState::Running { entry, .. } => SessionEvent::Pause {
                entry: entry.clone(),
            },
            _ => return,
        };
        self.apply(event, now, key_id);
    }

    fn apply(&mut self, event: SessionEvent, now: SystemTime, key_id: &str) {
        let result = self.session.transition(event).and_then(|effect| {
            // This prototype acknowledges tracking locally. No provider entry is created.
            let confirmation = match effect {
                Some(TrackingEffect::Start(_)) => SessionEvent::Started {
                    entry: EntryId(key_id.to_owned()),
                    started_at: now,
                },
                Some(TrackingEffect::Stop(entry)) => SessionEvent::Stopped { entry, at: now },
                None => return Ok(()),
            };
            self.session.transition(confirmation).map(|_| ())
        });
        if let Err(error) = result {
            eprintln!("Focus timer transition failed: {error}");
        }
    }

    pub(crate) fn advance(&mut self, now: SystemTime, key_id: &str) {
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
            _ => return,
        };
        self.apply(event, now, key_id);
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
            _ => TimerFace::Idle,
        };
        let display = style.display(face);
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
