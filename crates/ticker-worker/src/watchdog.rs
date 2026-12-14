use serde::Serialize;

/// 3 missed 60s polls (180s) plus a 30s jitter buffer before alerting.
pub const WATCHDOG_TIMEOUT_MS: u64 = 210_000;
pub const WATCHDOG_OBJECT_NAME: &str = "hhe-lbg";
pub const WATCHDOG_RESET_PATH: &str = "/reset";
pub const WATCHDOG_ENSURE_PATH: &str = "/ensure";
pub const WATCHDOG_ALERTED_KEY: &str = "alerted";
pub const WATCHDOG_LAST_SEEN_KEY: &str = "last_seen_ms";
/// Wall clock when the deadman was first armed without a Pico poll.
pub const WATCHDOG_ARMED_AT_KEY: &str = "armed_at_ms";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchdogTransition {
    Reset {
        next_alarm_ms: u64,
        recovered: bool,
    },
    /// Arm the deadman without claiming a Pico poll (cron / cold start).
    Arm {
        next_alarm_ms: u64,
        /// Persist `armed_at` when first arming a never-seen device.
        record_armed_at: bool,
    },
    Alert {
        last_seen_ms: u64,
    },
    Noop,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WatchdogNotification {
    pub event: &'static str,
    pub source: &'static str,
    pub message: String,
    pub last_seen_ms: u64,
    pub timeout_ms: u64,
}

#[must_use]
pub const fn plan_watchdog_reset(now_ms: u64, already_alerted: bool) -> WatchdogTransition {
    WatchdogTransition::Reset {
        next_alarm_ms: now_ms.saturating_add(WATCHDOG_TIMEOUT_MS),
        recovered: already_alerted,
    }
}

#[must_use]
pub const fn plan_watchdog_alarm(
    now_ms: u64,
    last_seen_ms: Option<u64>,
    already_alerted: bool,
) -> WatchdogTransition {
    if already_alerted {
        return WatchdogTransition::Noop;
    }

    if let Some(last) = last_seen_ms {
        if now_ms.saturating_sub(last) < WATCHDOG_TIMEOUT_MS {
            return WatchdogTransition::Noop;
        }
    }

    WatchdogTransition::Alert {
        last_seen_ms: match last_seen_ms {
            Some(last) => last,
            None => 0,
        },
    }
}

/// Cron / ensure path: alert if already overdue, otherwise arm an alarm when none is pending.
///
/// `armed_at_ms` is the first ensure/arm time for a never-seen Pico. After a failed alarm send
/// exhausts retries, the next cron uses it to alert immediately instead of restarting the timeout.
#[must_use]
pub const fn plan_watchdog_ensure(
    now_ms: u64,
    last_seen_ms: Option<u64>,
    already_alerted: bool,
    alarm_pending: bool,
    armed_at_ms: Option<u64>,
) -> WatchdogTransition {
    if already_alerted {
        return WatchdogTransition::Noop;
    }

    let baseline = match last_seen_ms {
        Some(last) => Some(last),
        None => armed_at_ms,
    };

    if let Some(base) = baseline {
        if now_ms.saturating_sub(base) >= WATCHDOG_TIMEOUT_MS {
            return WatchdogTransition::Alert {
                last_seen_ms: match last_seen_ms {
                    Some(last) => last,
                    None => 0,
                },
            };
        }
    }

    if alarm_pending {
        return WatchdogTransition::Noop;
    }

    let next_alarm_ms = match baseline {
        Some(base) => {
            let due = base.saturating_add(WATCHDOG_TIMEOUT_MS);
            if due > now_ms {
                due
            } else {
                now_ms.saturating_add(1)
            }
        }
        None => now_ms.saturating_add(WATCHDOG_TIMEOUT_MS),
    };

    WatchdogTransition::Arm {
        next_alarm_ms,
        record_armed_at: last_seen_ms.is_none() && armed_at_ms.is_none(),
    }
}

/// After an alert email send, only latch `alerted` if recovery did not land during the await.
#[must_use]
pub const fn should_latch_alert(
    expected_last_seen_ms: u64,
    current_last_seen_ms: Option<u64>,
    already_alerted: bool,
) -> bool {
    if already_alerted {
        return false;
    }

    match (expected_last_seen_ms, current_last_seen_ms) {
        (0, None) => true,
        (expected, Some(current)) => current == expected,
        (_, None) => false,
    }
}

#[must_use]
pub fn format_alert_notification(last_seen_ms: u64) -> WatchdogNotification {
    let message = if last_seen_ms == 0 {
        "Pico has not polled since the watchdog armed (no hit in 210s)".to_owned()
    } else {
        "Pico missed 3 consecutive polls (no hit in 210s)".to_owned()
    };
    WatchdogNotification {
        event: "down",
        source: "thameslink-ticker",
        message,
        last_seen_ms,
        timeout_ms: WATCHDOG_TIMEOUT_MS,
    }
}

#[must_use]
pub fn format_recovery_notification(now_ms: u64) -> WatchdogNotification {
    WatchdogNotification {
        event: "recovered",
        source: "thameslink-ticker",
        message: "Pico polling resumed".to_owned(),
        last_seen_ms: now_ms,
        timeout_ms: WATCHDOG_TIMEOUT_MS,
    }
}
