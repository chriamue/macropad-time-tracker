use std::time::{Duration, SystemTime};

use thiserror::Error;

use crate::tracking::{EntryId, ProjectId, TrackingEffect};

mod lifecycle;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionState {
    Idle,
    Starting {
        focus_duration: Duration,
        alert_duration: Duration,
    },
    Running {
        entry: EntryId,
        started_at: SystemTime,
        focus_duration: Duration,
        alert_duration: Duration,
    },
    Stopping {
        entry: EntryId,
        alert_duration: Option<Duration>,
    },
    Alerting {
        entry: EntryId,
        started_at: SystemTime,
        duration: Duration,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum SessionEvent {
    Start {
        project: ProjectId,
        focus_duration: Duration,
        alert_duration: Duration,
    },
    Started {
        entry: EntryId,
        started_at: SystemTime,
    },
    StartRejected,
    Pause {
        entry: EntryId,
    },
    TimerElapsed {
        entry: EntryId,
        at: SystemTime,
    },
    Stopped {
        entry: EntryId,
        at: SystemTime,
    },
    AlertElapsed {
        entry: EntryId,
        at: SystemTime,
    },
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TransitionError {
    #[error("event is invalid for the current focus session")]
    InvalidTransition,
    #[error("focus duration must be greater than zero")]
    ZeroFocusDuration,
    #[error("alert duration must be greater than zero")]
    ZeroAlertDuration,
}

pub trait StateMachine {
    fn state(&self) -> &SessionState;

    fn transition(
        &mut self,
        event: SessionEvent,
    ) -> Result<Option<TrackingEffect>, TransitionError>;
}

pub struct FocusSession {
    lifecycle: lifecycle::DynamicSession<()>,
    state: SessionState,
}

impl Default for FocusSession {
    fn default() -> Self {
        Self {
            lifecycle: lifecycle::DynamicSession::new(()),
            state: SessionState::Idle,
        }
    }
}

impl StateMachine for FocusSession {
    fn state(&self) -> &SessionState {
        &self.state
    }

    fn transition(
        &mut self,
        event: SessionEvent,
    ) -> Result<Option<TrackingEffect>, TransitionError> {
        use SessionEvent as Event;
        use SessionState as State;
        use lifecycle::SessionEvent as Transition;

        let (transition, state, effect) = match event {
            Event::Start {
                project,
                focus_duration,
                alert_duration,
            } => {
                if matches!(self.state, State::Idle) {
                    if focus_duration.is_zero() {
                        return Err(TransitionError::ZeroFocusDuration);
                    }
                    if alert_duration.is_zero() {
                        return Err(TransitionError::ZeroAlertDuration);
                    }
                }
                (
                    Transition::Start,
                    State::Starting {
                        focus_duration,
                        alert_duration,
                    },
                    Some(TrackingEffect::Start(project)),
                )
            }
            Event::Started { entry, started_at } => {
                let State::Starting {
                    focus_duration,
                    alert_duration,
                } = self.state
                else {
                    return Err(TransitionError::InvalidTransition);
                };
                (
                    Transition::Started,
                    State::Running {
                        entry,
                        started_at,
                        focus_duration,
                        alert_duration,
                    },
                    None,
                )
            }
            Event::StartRejected => (Transition::StartRejected, State::Idle, None),
            Event::Pause { ref entry } | Event::TimerElapsed { ref entry, .. } => {
                let State::Running {
                    entry: ref active_entry,
                    started_at,
                    focus_duration,
                    alert_duration,
                } = self.state
                else {
                    return Err(TransitionError::InvalidTransition);
                };
                if active_entry != entry {
                    return Err(TransitionError::InvalidTransition);
                }
                let alert_duration = if let Event::TimerElapsed { at, .. } = event {
                    if !has_elapsed(started_at, focus_duration, at) {
                        return Err(TransitionError::InvalidTransition);
                    }
                    Some(alert_duration)
                } else {
                    None
                };
                (
                    Transition::Stop,
                    State::Stopping {
                        entry: entry.clone(),
                        alert_duration,
                    },
                    Some(TrackingEffect::Stop(entry.clone())),
                )
            }
            Event::Stopped { entry, at } => match &self.state {
                State::Stopping {
                    entry: pending,
                    alert_duration,
                } if *pending == entry => match alert_duration {
                    Some(duration) => (
                        Transition::StoppedAfterExpiry,
                        State::Alerting {
                            entry,
                            started_at: at,
                            duration: *duration,
                        },
                        None,
                    ),
                    None => (Transition::Stopped, State::Idle, None),
                },
                _ => return Err(TransitionError::InvalidTransition),
            },
            Event::AlertElapsed { entry, at }
                if matches!(
                    &self.state,
                    State::Alerting { entry: active, started_at, duration }
                        if *active == entry && has_elapsed(*started_at, *duration, at)
                ) =>
            {
                (Transition::AlertElapsed, State::Idle, None)
            }
            Event::AlertElapsed { .. } => return Err(TransitionError::InvalidTransition),
        };

        let from = self.lifecycle.current_state();
        self.lifecycle
            .handle(transition)
            .map_err(|_| TransitionError::InvalidTransition)?;
        self.state = state;
        tracing::debug!(?from, to = ?self.lifecycle.current_state(), "focus session transitioned");
        Ok(effect)
    }
}

fn has_elapsed(started_at: SystemTime, duration: Duration, at: SystemTime) -> bool {
    at.duration_since(started_at)
        .is_ok_and(|elapsed| elapsed >= duration)
}
