#![allow(clippy::future_not_send)]

use worker::{
    console_error, durable_object, Date, DurableObject, EmailMessage, Env, Request, Response,
    Result, State, Storage,
};

use crate::{
    format_alert_notification, format_recovery_notification, plan_watchdog_alarm,
    plan_watchdog_ensure, plan_watchdog_reset, should_latch_alert, WatchdogNotification,
    WatchdogTransition, WATCHDOG_ALERTED_KEY, WATCHDOG_ARMED_AT_KEY, WATCHDOG_ENSURE_PATH,
    WATCHDOG_LAST_SEEN_KEY, WATCHDOG_OBJECT_NAME, WATCHDOG_RESET_PATH, WATCHDOG_TIMEOUT_MS,
};

const ALERT_FROM: &str = "thameslink-ticker@mzworthington.co.uk";
const ALERT_TO: &str = "matt@siliconpanda.com";

#[allow(missing_debug_implementations)]
#[durable_object]
pub struct PicoWatchdog {
    state: State,
    env: Env,
}

impl DurableObject for PicoWatchdog {
    fn new(state: State, env: Env) -> Self {
        Self { state, env }
    }

    async fn fetch(&self, req: Request) -> Result<Response> {
        let path = req.path();
        match path.as_str() {
            WATCHDOG_RESET_PATH => handle_reset(&self.state, &self.env).await,
            WATCHDOG_ENSURE_PATH => handle_ensure(&self.state, &self.env).await,
            _ => Response::error("not found", 404),
        }
    }

    async fn alarm(&self) -> Result<Response> {
        let now_ms = Date::now().as_millis();
        let storage = self.state.storage();
        let already_alerted = storage
            .get::<bool>(WATCHDOG_ALERTED_KEY)
            .await?
            .unwrap_or(false);
        let last_seen_ms = storage.get::<u64>(WATCHDOG_LAST_SEEN_KEY).await?;

        if let WatchdogTransition::Alert { last_seen_ms } =
            plan_watchdog_alarm(now_ms, last_seen_ms, already_alerted)
        {
            apply_alert(&storage, &self.env, last_seen_ms).await?;
        }

        Response::ok("alarm handled")
    }
}

async fn handle_reset(state: &State, env: &Env) -> Result<Response> {
    let now_ms = Date::now().as_millis();
    let storage = state.storage();
    let already_alerted = storage
        .get::<bool>(WATCHDOG_ALERTED_KEY)
        .await?
        .unwrap_or(false);

    if let WatchdogTransition::Reset {
        next_alarm_ms,
        recovered,
    } = plan_watchdog_reset(now_ms, already_alerted)
    {
        storage.put(WATCHDOG_LAST_SEEN_KEY, now_ms).await?;
        storage.put(WATCHDOG_ALERTED_KEY, false).await?;
        storage.delete(WATCHDOG_ARMED_AT_KEY).await?;
        set_alarm_in(&storage, now_ms, next_alarm_ms).await?;

        if recovered {
            let notification = format_recovery_notification(now_ms);
            send_alert_email(env, &notification).await?;
        }
    }

    Response::ok("ok")
}

async fn handle_ensure(state: &State, env: &Env) -> Result<Response> {
    let now_ms = Date::now().as_millis();
    let storage = state.storage();
    let already_alerted = storage
        .get::<bool>(WATCHDOG_ALERTED_KEY)
        .await?
        .unwrap_or(false);
    let last_seen_ms = storage.get::<u64>(WATCHDOG_LAST_SEEN_KEY).await?;
    let armed_at_ms = storage.get::<u64>(WATCHDOG_ARMED_AT_KEY).await?;
    let alarm_pending = storage.get_alarm().await?.is_some();

    match plan_watchdog_ensure(
        now_ms,
        last_seen_ms,
        already_alerted,
        alarm_pending,
        armed_at_ms,
    ) {
        WatchdogTransition::Arm {
            next_alarm_ms,
            record_armed_at,
        } => {
            if record_armed_at {
                storage.put(WATCHDOG_ARMED_AT_KEY, now_ms).await?;
            }
            set_alarm_in(&storage, now_ms, next_alarm_ms).await?;
        }
        WatchdogTransition::Alert { last_seen_ms } => {
            apply_alert(&storage, env, last_seen_ms).await?;
        }
        WatchdogTransition::Reset { .. } | WatchdogTransition::Noop => {}
    }

    Response::ok("ensure ok")
}

async fn apply_alert(storage: &Storage, env: &Env, last_seen_ms: u64) -> Result<()> {
    // Latch alerted before awaiting external I/O (which opens the DO input gate) so
    // concurrent /ensure calls do not double-send and an interleaved /reset is not overwritten.
    storage.put(WATCHDOG_ALERTED_KEY, true).await?;

    let notification = format_alert_notification(last_seen_ms);
    if let Err(err) = send_alert_email(env, &notification).await {
        // Roll back the latch so transient email failures keep retrying, unless /reset landed.
        match storage.get::<u64>(WATCHDOG_LAST_SEEN_KEY).await {
            Ok(current_last_seen) if should_latch_alert(last_seen_ms, current_last_seen, false) => {
                if let Err(rollback_err) = storage.put(WATCHDOG_ALERTED_KEY, false).await {
                    console_error!(
                        "failed to clear watchdog alerted latch after send error: {rollback_err:?}"
                    );
                }
            }
            Ok(_) => {}
            Err(read_err) => {
                console_error!("failed to re-read watchdog state after send error: {read_err:?}");
            }
        }
        return Err(err);
    }

    Ok(())
}

async fn set_alarm_in(storage: &Storage, now_ms: u64, next_alarm_ms: u64) -> Result<()> {
    storage
        .set_alarm(std::time::Duration::from_millis(
            next_alarm_ms.saturating_sub(now_ms).max(1),
        ))
        .await
}

pub async fn reset_watchdog_from_env(env: &Env) {
    stub_fetch(env, WATCHDOG_RESET_PATH).await;
}

pub async fn ensure_watchdog_from_env(env: &Env) {
    stub_fetch(env, WATCHDOG_ENSURE_PATH).await;
}

async fn stub_fetch(env: &Env, path: &str) {
    let Ok(namespace) = env.durable_object("WATCHDOG") else {
        return;
    };
    let Ok(stub) = namespace.get_by_name(WATCHDOG_OBJECT_NAME) else {
        console_error!("watchdog DO lookup failed for {WATCHDOG_OBJECT_NAME}");
        return;
    };
    let url = format!("https://watchdog.internal{path}");
    if let Err(err) = stub.fetch_with_str(&url).await {
        console_error!("watchdog {path} failed: {err:?}");
    }
}

async fn send_alert_email(env: &Env, notification: &WatchdogNotification) -> Result<()> {
    let email = env.send_email("ALERT_EMAIL").map_err(|err| {
        console_error!(
            "ALERT_EMAIL binding not configured; watchdog event={}: {err:?}",
            notification.event
        );
        err
    })?;

    let subject = format!("[thameslink-ticker] Pico {}", notification.event);
    let body = format!(
        "{}\n\nEvent: {}\nSource: {}\nLast seen (epoch ms): {}\nTimeout (ms): {}\n",
        notification.message,
        notification.event,
        notification.source,
        notification.last_seen_ms,
        WATCHDOG_TIMEOUT_MS
    );
    let raw = format!(
        "From: {ALERT_FROM}\r\nTo: {ALERT_TO}\r\nSubject: {subject}\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{body}"
    );

    let message = EmailMessage::new(ALERT_FROM, ALERT_TO, &raw).map_err(|err| {
        console_error!("failed to construct watchdog EmailMessage: {err:?}");
        err
    })?;
    email.send(&message).await.map(|_| ()).map_err(|err| {
        console_error!(
            "watchdog email send failed (event={}): {err:?}",
            notification.event
        );
        worker::Error::from(err)
    })
}
