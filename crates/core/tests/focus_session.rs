use std::time::{Duration, UNIX_EPOCH};

use macropad_time_tracker_core::{
    EntryId, FocusSession, ProjectId, SessionEvent, SessionState, StateMachine, TrackingEffect,
    TransitionError,
};

#[test]
fn timer_expiry_shows_a_timed_alert_and_manual_pause_goes_idle() {
    let mut session = FocusSession::default();
    let project = ProjectId("project".into());
    let focus_duration = Duration::from_secs(60);
    let alert_duration = Duration::from_secs(3);

    for (entry, automatic) in [
        (EntryId("first".into()), true),
        (EntryId("second".into()), false),
    ] {
        assert_eq!(
            session.transition(SessionEvent::Start {
                project: project.clone(),
                focus_duration,
                alert_duration,
            }),
            Ok(Some(TrackingEffect::Start(project.clone())))
        );
        assert_eq!(
            session.transition(SessionEvent::Started {
                entry: entry.clone(),
                started_at: UNIX_EPOCH,
            }),
            Ok(None)
        );
        assert_eq!(
            session.transition(SessionEvent::TimerElapsed {
                entry: entry.clone(),
                at: UNIX_EPOCH + Duration::from_secs(59),
            }),
            Err(TransitionError::InvalidTransition)
        );

        let stop_event = if automatic {
            SessionEvent::TimerElapsed {
                entry: entry.clone(),
                at: UNIX_EPOCH + focus_duration,
            }
        } else {
            SessionEvent::Pause {
                entry: entry.clone(),
            }
        };
        assert_eq!(
            session.transition(stop_event),
            Ok(Some(TrackingEffect::Stop(entry.clone())))
        );
        assert_eq!(
            session.state(),
            &SessionState::Stopping {
                entry: entry.clone(),
                alert_duration: automatic.then_some(alert_duration),
            }
        );
        assert_eq!(
            session.transition(SessionEvent::Pause {
                entry: entry.clone(),
            }),
            Err(TransitionError::InvalidTransition)
        );
        let stopped_at = UNIX_EPOCH + Duration::from_secs(if automatic { 61 } else { 30 });
        assert_eq!(
            session.transition(SessionEvent::Stopped {
                entry: entry.clone(),
                at: stopped_at
            }),
            Ok(None)
        );
        if automatic {
            assert_eq!(
                session.state(),
                &SessionState::Alerting {
                    entry: entry.clone(),
                    started_at: stopped_at,
                    duration: alert_duration,
                }
            );
            assert_eq!(
                session.transition(SessionEvent::Start {
                    project: project.clone(),
                    focus_duration,
                    alert_duration,
                }),
                Err(TransitionError::InvalidTransition)
            );
            assert_eq!(
                session.transition(SessionEvent::AlertElapsed {
                    entry: entry.clone(),
                    at: stopped_at + Duration::from_secs(2),
                }),
                Err(TransitionError::InvalidTransition)
            );
            assert_eq!(
                session.transition(SessionEvent::AlertElapsed {
                    entry,
                    at: stopped_at + alert_duration,
                }),
                Ok(None)
            );
        }
        assert_eq!(session.state(), &SessionState::Idle);
    }
}
