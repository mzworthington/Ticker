#![allow(clippy::future_not_send)]

use std::cell::RefCell;
use std::collections::HashMap;

use serde::Serialize;
use sky_protocol::SkyPayload;
use worker::{
    console_error, event, Date, Env, Fetch, Headers, Method, Request, RequestInit, Response, Result,
};

use crate::{
    adsb_fi_radius_url, adsb_lol_radius_url, adsbdb_lookup_url, build_live_snapshot,
    home_from_vars, lookup_cached_route, match_docs_route, payload_after_upstream_failure,
    plan_edge_get, snapshot_cache_is_fresh, AdsbSource, EdgePlan, FetchError, ADSB_USER_AGENT,
};

struct CachedSnapshot {
    payload: SkyPayload,
    stored_at_ms: u64,
}

struct CachedRoute {
    body: String,
    stored_at_ms: u64,
}

thread_local! {
    static SNAPSHOT: RefCell<Option<CachedSnapshot>> = const { RefCell::new(None) };
    static ROUTES: RefCell<HashMap<String, CachedRoute>> = RefCell::new(HashMap::new());
}

struct WorkerSource {
    fi: Result<String, FetchError>,
    lol: Result<String, FetchError>,
    routes: HashMap<String, Result<String, FetchError>>,
}

impl AdsbSource for WorkerSource {
    fn fetch_adsb_fi(&self) -> Result<String, FetchError> {
        self.fi.clone()
    }

    fn fetch_adsb_lol(&self) -> Result<String, FetchError> {
        self.lol.clone()
    }

    fn fetch_route(&self, hex: &str, callsign: &str) -> Result<String, FetchError> {
        self.routes
            .get(&route_key(hex, callsign))
            .cloned()
            .unwrap_or(Err(FetchError::Transport))
    }
}

#[event(fetch)]
pub async fn fetch(req: Request, env: Env, _ctx: worker::Context) -> Result<Response> {
    if req.method() == Method::Get {
        if let Some(docs) = match_docs_route(&req.path()) {
            let mut resp = Response::ok(docs.body)?;
            resp.headers_mut().set("Content-Type", docs.content_type)?;
            return Ok(resp);
        }
    }

    let expected_key = env.secret("SKY_TICKER_API_KEY")?.to_string();
    let authorization = req.headers().get("Authorization")?;
    let home = home_from_vars(
        env.var("HOME_LAT")
            .ok()
            .map(|value| value.to_string())
            .as_deref(),
        env.var("HOME_LON")
            .ok()
            .map(|value| value.to_string())
            .as_deref(),
        env.var("NEARBY_RADIUS_NM")
            .ok()
            .map(|value| value.to_string())
            .as_deref(),
    );

    match plan_edge_get(
        authorization.as_deref(),
        &expected_key,
        SkyPayload::empty_sky,
    ) {
        EdgePlan::Unauthorized { www_authenticate } => {
            let mut resp = Response::error("Unauthorized", 401)?;
            if www_authenticate {
                resp.headers_mut().set("WWW-Authenticate", "Bearer")?;
            }
            Ok(resp)
        }
        EdgePlan::Ok { cache_max_age, .. } => {
            let payload = live_or_cached(&env, home.lat, home.lon, home.radius_nm).await;
            json_cached(&payload, cache_max_age)
        }
    }
}

async fn live_or_cached(env: &Env, lat: f64, lon: f64, radius_nm: f32) -> SkyPayload {
    let now_ms = Date::now().as_millis();
    if let Some(cached) = SNAPSHOT.with(|slot| {
        slot.borrow().as_ref().and_then(|cached| {
            let age = now_ms.saturating_sub(cached.stored_at_ms) / 1000;
            snapshot_cache_is_fresh(age).then(|| cached.payload.clone())
        })
    }) {
        return cached;
    }

    let source = prefetch(env, lat, lon, radius_nm).await;
    let payload = build_live_snapshot(&source, lat, lon, radius_nm);
    if payload.feed_ok {
        SNAPSHOT.with(|slot| {
            *slot.borrow_mut() = Some(CachedSnapshot {
                payload: payload.clone(),
                stored_at_ms: now_ms,
            });
        });
        return payload;
    }

    SNAPSHOT.with(|slot| {
        slot.borrow()
            .as_ref()
            .map_or_else(SkyPayload::feed_error, |cached| {
                let age = now_ms.saturating_sub(cached.stored_at_ms) / 1000;
                payload_after_upstream_failure(Some((&cached.payload, age)))
            })
    })
}

async fn prefetch(env: &Env, lat: f64, lon: f64, radius_nm: f32) -> WorkerSource {
    let fi = fetch_text(&adsb_fi_radius_url(lat, lon, radius_nm), None).await;
    let lol = if fi.is_ok() {
        Err(FetchError::Transport)
    } else {
        let key = env
            .secret("ADSBLOL_API_KEY")
            .ok()
            .map(|secret| secret.to_string());
        fetch_text(&adsb_lol_radius_url(lat, lon, radius_nm), key.as_deref()).await
    };
    let body = fi.as_ref().ok().or_else(|| lol.as_ref().ok()).cloned();
    let routes = match body {
        Some(body) => enrich_routes(&body, radius_nm).await,
        None => HashMap::new(),
    };
    WorkerSource { fi, lol, routes }
}

async fn enrich_routes(body: &str, radius_nm: f32) -> HashMap<String, Result<String, FetchError>> {
    let mut routes = HashMap::new();
    let Ok(aircraft) = crate::parse_adsb_aircraft(body) else {
        return routes;
    };
    let raw: Vec<sky_protocol::RawSighting<'_>> = aircraft
        .iter()
        .map(|row| sky_protocol::RawSighting {
            hex: row.hex.as_str(),
            on_ground: row.on_ground,
            seen_pos_s: row.seen_pos_s,
            distance_nm: row.distance_nm,
        })
        .collect();
    let nearby = sky_protocol::select_nearby(&raw, radius_nm);
    for sighting in nearby.iter().take(crate::ENRICH_NEAREST) {
        let Some(row) = aircraft
            .iter()
            .find(|candidate| candidate.hex == sighting.hex)
        else {
            continue;
        };
        if row.callsign.is_empty() {
            continue;
        }
        let key = route_key(&row.hex, &row.callsign);
        routes.insert(key, cached_or_fetch_route(&row.hex, &row.callsign).await);
    }
    routes
}

async fn cached_or_fetch_route(hex: &str, callsign: &str) -> Result<String, FetchError> {
    let key = route_key(hex, callsign);
    let cached = ROUTES.with(|slot| {
        slot.borrow().get(&key).and_then(|cached| {
            let age = Date::now().as_millis().saturating_sub(cached.stored_at_ms) / 1000;
            lookup_cached_route(Some((cached.body.as_str(), age)))
        })
    });
    if let Some(body) = cached {
        return Ok(body);
    }
    let result = fetch_text(&adsbdb_lookup_url(hex, callsign), None).await;
    if let Ok(body) = &result {
        ROUTES.with(|slot| {
            slot.borrow_mut().insert(
                key,
                CachedRoute {
                    body: body.clone(),
                    stored_at_ms: Date::now().as_millis(),
                },
            );
        });
    }
    result
}

fn route_key(hex: &str, callsign: &str) -> String {
    format!("{hex}:{callsign}")
}

async fn fetch_text(url: &str, api_key: Option<&str>) -> Result<String, FetchError> {
    let headers = Headers::new();
    headers
        .set("Accept", "application/json")
        .map_err(|_| FetchError::Transport)?;
    headers
        .set("User-Agent", ADSB_USER_AGENT)
        .map_err(|_| FetchError::Transport)?;
    if let Some(key) = api_key {
        headers
            .set("x-api-key", key)
            .map_err(|_| FetchError::Transport)?;
    }
    let mut init = RequestInit::new();
    init.with_method(Method::Get).with_headers(headers);
    let request = Request::new_with_init(url, &init).map_err(|_| FetchError::Transport)?;
    let mut response = Fetch::Request(request).send().await.map_err(|err| {
        console_error!("sky upstream transport error: {err:?}");
        FetchError::Transport
    })?;
    if response.status_code() != 200 {
        return Err(FetchError::Transport);
    }
    response.text().await.map_err(|_| FetchError::Transport)
}

fn json_cached<T: Serialize>(payload: &T, max_age: u32) -> Result<Response> {
    let mut resp = Response::from_json(payload)?;
    resp.headers_mut()
        .set("Cache-Control", &format!("public, max-age={max_age}"))?;
    Ok(resp)
}
