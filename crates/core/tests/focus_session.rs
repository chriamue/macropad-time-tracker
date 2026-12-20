use std::time::{Duration, UNIX_EPOCH};

use macropad_time_tracker_core::{
    EntryId, FocusSession, ProjectId, SessionEvent, SessionState, StateMachine, TrackingEffect,
    TransitionError,
};

#[test]
fn tracking_returns_to_idle_after_a_manual_pause_or_timer_expiry_is_confirmed() {
    let mut session = FocusSession::default();
    let project = ProjectId("project".into());
    let focus_duration = Duration::from_secs(60);

    for (entry, automatic) in [
        (EntryId("first".into()), true),
        (EntryId("second".into()), false),
    ] {
        assert_eq!(
            session.transition(SessionEvent::Start {
                project: project.clone(),
                focus_duration,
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
                entry: entry.clone()
            }
        );
        assert_eq!(
            session.transition(SessionEvent::Pause {
                entry: entry.clone(),
            }),
            Err(TransitionError::InvalidTransition)
        );
        assert_eq!(
            session.transition(SessionEvent::Stopped { entry }),
            Ok(None)
        );
        assert_eq!(session.state(), &SessionState::Idle);
    }
}
