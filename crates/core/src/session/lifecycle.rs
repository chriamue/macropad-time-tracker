use state_machines::state_machine;

state_machine! {
    name: Session,
    dynamic: true,
    initial: Idle,
        states: [Idle, Starting, Running, Stopping, Alerting],
    events {
        start { transition: { from: Idle, to: Starting } }
        started { transition: { from: Starting, to: Running } }
        start_rejected { transition: { from: Starting, to: Idle } }
        stop { transition: { from: Running, to: Stopping } }
        stopped { transition: { from: Stopping, to: Idle } }
            stopped_after_expiry { transition: { from: Stopping, to: Alerting } }
            alert_elapsed { transition: { from: Alerting, to: Idle } }
    }
}
