use ticker_worker::{
    format_alert_notification, format_recovery_notification, plan_watchdog_alarm,
    plan_watchdog_ensure, plan_watchdog_reset, should_latch_alert, WatchdogTransition,
    WATCHDOG_TIMEOUT_MS,
};

#[test]
fn reset_schedules_alarm_ahead_by_timeout_without_recovery_when_healthy() {
    let transition = plan_watchdog_reset(1_000_000, false);
    assert_eq!(
        transition,
        WatchdogTransition::Reset {
            next_alarm_ms: 1_000_000 + WATCHDOG_TIMEOUT_MS,
            recovered: false,
        }
    );
}

#[test]
fn reset_marks_recovered_when_previously_alerted() {
    let transition = plan_watchdog_reset(2_000_000, true);
    assert_eq!(
        transition,
        WatchdogTransition::Reset {
            next_alarm_ms: 2_000_000 + WATCHDOG_TIMEOUT_MS,
            recovered: true,
        }
    );
}

#[test]
fn alarm_alerts_once_timeout_elapses_and_not_yet_alerted() {
    let last_seen = 1_000_000;
    let transition = plan_watchdog_alarm(last_seen + WATCHDOG_TIMEOUT_MS, Some(last_seen), false);
    assert_eq!(
        transition,
        WatchdogTransition::Alert {
            last_seen_ms: last_seen
        }
    );
}

#[test]
fn alarm_noops_when_already_alerted() {
    let last_seen = 1_000_000;
    let transition =
        plan_watchdog_alarm(last_seen + WATCHDOG_TIMEOUT_MS * 2, Some(last_seen), true);
    assert_eq!(transition, WatchdogTransition::Noop);
}

#[test]
fn alarm_noops_when_last_seen_is_still_within_timeout() {
    let last_seen = 1_000_000;
    let transition =
        plan_watchdog_alarm(last_seen + WATCHDOG_TIMEOUT_MS - 1, Some(last_seen), false);
    assert_eq!(transition, WatchdogTransition::Noop);
}

#[test]
fn alarm_alerts_if_last_seen_is_missing() {
    assert_eq!(
        plan_watchdog_alarm(1_000_000, None, false),
        WatchdogTransition::Alert { last_seen_ms: 0 }
    );
}

#[test]
fn ensure_arms_when_never_seen_and_no_alarm_pending() {
    let now = 5_000_000;
    assert_eq!(
        plan_watchdog_ensure(now, None, false, false, None),
        WatchdogTransition::Arm {
            next_alarm_ms: now + WATCHDOG_TIMEOUT_MS,
            record_armed_at: true,
        }
    );
}

#[test]
fn ensure_noops_when_alarm_already_pending_and_never_seen() {
    assert_eq!(
        plan_watchdog_ensure(5_000_000, None, false, true, Some(4_900_000)),
        WatchdogTransition::Noop
    );
}

#[test]
fn ensure_alerts_when_last_seen_is_already_overdue() {
    let last_seen = 1_000_000;
    let now = last_seen + WATCHDOG_TIMEOUT_MS;
    assert_eq!(
        plan_watchdog_ensure(now, Some(last_seen), false, false, None),
        WatchdogTransition::Alert {
            last_seen_ms: last_seen
        }
    );
}

#[test]
fn ensure_alerts_when_armed_at_is_overdue_after_failed_never_seen_alarm() {
    let armed_at = 1_000_000;
    let now = armed_at + WATCHDOG_TIMEOUT_MS;
    assert_eq!(
        plan_watchdog_ensure(now, None, false, false, Some(armed_at)),
        WatchdogTransition::Alert { last_seen_ms: 0 }
    );
}

#[test]
fn ensure_repairs_missing_alarm_while_still_within_timeout() {
    let last_seen = 1_000_000;
    let now = last_seen + 60_000;
    assert_eq!(
        plan_watchdog_ensure(now, Some(last_seen), false, false, None),
        WatchdogTransition::Arm {
            next_alarm_ms: last_seen + WATCHDOG_TIMEOUT_MS,
            record_armed_at: false,
        }
    );
}

#[test]
fn ensure_repairs_alarm_using_armed_at_without_rewriting_it() {
    let armed_at = 1_000_000;
    let now = armed_at + 60_000;
    assert_eq!(
        plan_watchdog_ensure(now, None, false, false, Some(armed_at)),
        WatchdogTransition::Arm {
            next_alarm_ms: armed_at + WATCHDOG_TIMEOUT_MS,
            record_armed_at: false,
        }
    );
}

#[test]
fn ensure_noops_when_already_alerted() {
    assert_eq!(
        plan_watchdog_ensure(9_000_000, None, true, false, None),
        WatchdogTransition::Noop
    );
}

#[test]
fn latch_alert_skips_when_recovery_poll_landed_during_send() {
    assert!(!should_latch_alert(0, Some(9_000_000), false));
    assert!(!should_latch_alert(1_000_000, Some(9_000_000), false));
    assert!(!should_latch_alert(1_000_000, Some(1_000_000), true));
}

#[test]
fn latch_alert_keeps_down_state_when_still_overdue() {
    assert!(should_latch_alert(0, None, false));
    assert!(should_latch_alert(1_000_000, Some(1_000_000), false));
}

#[test]
fn notifications_carry_expected_event_and_source() {
    let down = format_alert_notification(123_456);
    assert_eq!(down.event, "down");
    assert_eq!(down.source, "thameslink-ticker");
    assert_eq!(down.last_seen_ms, 123_456);
    assert!(down.message.contains("3 consecutive polls"));

    let never_seen = format_alert_notification(0);
    assert!(never_seen.message.contains("has not polled"));

    let up = format_recovery_notification(234_567);
    assert_eq!(up.event, "recovered");
    assert_eq!(up.source, "thameslink-ticker");
    assert_eq!(up.last_seen_ms, 234_567);
}
