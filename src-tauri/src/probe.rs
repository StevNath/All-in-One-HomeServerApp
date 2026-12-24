//! Probe helpers: URL normalization, anti-embed header parsing, HTTP probe.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::Url;
use serde::{Deserialize, Serialize};

use crate::auth::format_timestamp;
use crate::store::AppConfig;

const PROBE_TIMEOUT: Duration = Duration::from_secs(3);
/// Tauri webview origin on Windows (probe_test DASH constant).
pub const DASHBOARD_ORIGIN: &str = "http://tauri.localhost";

/// Origin the dashboard page is served from, per platform (Android uses tauri://localhost).
pub fn dashboard_origin() -> &'static str {
    if cfg!(target_os = "android") {
        "tauri://localhost"
    } else {
        DASHBOARD_ORIGIN
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProbeResult {
    pub id: String,
    pub status: String,
    #[serde(rename = "lastCheckedAt")]
    pub last_checked_at: String,
    #[serde(rename = "embedBlocked", skip_serializing_if = "Option::is_none")]
    pub embed_blocked: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeStatus {
    Up,
    Down,
}

impl ProbeStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            ProbeStatus::Up => "up",
            ProbeStatus::Down => "down",
        }
    }
}

/// 2xx/3xx → Up. 4xx/5xx → Down: host answered but app itself errored; UI only models up/down/unknown.
/// None (timeout, refused, DNS) → Down.
pub fn classify_probe_response(status: Option<u16>, err: Option<&str>) -> ProbeStatus {
    if err.is_some() {
        return ProbeStatus::Down;
    }
    match status {
        Some(s) if (200..400).contains(&s) => ProbeStatus::Up,
        _ => ProbeStatus::Down,
    }
}

/// True when the app refuses to be framed by `request_origin` (dashboard origin).
pub fn decide_embed(xfo: Option<&str>, csp: Option<&str>, request_origin: &str) -> bool {
    parse_embed_headers(xfo, csp, request_origin)
}

/// Probe every app in parallel (GET, 3s timeout) and return one result per app.
pub async fn probe_all(config: &AppConfig) -> Vec<ProbeResult> {
    let client = match reqwest::Client::builder().timeout(PROBE_TIMEOUT).build() {
        Ok(c) => c,
        Err(_) => {
            let now = format_timestamp(now_unix());
            return config
                .apps
                .iter()
                .map(|a| ProbeResult {
                    id: a.id.to_string(),
                    status: ProbeStatus::Down.as_str().to_string(),
                    last_checked_at: now.clone(),
                    embed_blocked: None,
                })
                .collect();
        }
    };
    let handles: Vec<_> = config
        .apps
        .iter()
        .map(|a| {
            let client = client.clone();
            let url = a.url.clone();
            let handle = tauri::async_runtime::spawn(async move { probe_one(&client, &url).await });
            (a.id.to_string(), handle)
        })
        .collect();
    let mut results = Vec::with_capacity(handles.len());
    for (id, handle) in handles {
        let (status, embed_blocked) = handle.await.ok().unwrap_or((ProbeStatus::Down, None));
        results.push(ProbeResult {
            id,
            status: status.as_str().to_string(),
            last_checked_at: format_timestamp(now_unix()),
            embed_blocked,
        });
    }
    results
}

async fn probe_one(client: &reqwest::Client, url: &str) -> (ProbeStatus, Option<bool>) {
    match client.get(url).send().await {
        Ok(resp) => {
            let status = classify_probe_response(Some(resp.status().as_u16()), None);
            let embed_blocked = match status {
                ProbeStatus::Up => {
                    let xfo = resp
                        .headers()
                        .get("x-frame-options")
                        .and_then(|v| v.to_str().ok());
                    let csp = resp
                        .headers()
                        .get("content-security-policy")
                        .and_then(|v| v.to_str().ok());
                    Some(decide_embed(xfo, csp, dashboard_origin()))
                }
                ProbeStatus::Down => None,
            };
            (status, embed_blocked)
        }
        Err(e) => (classify_probe_response(None, Some(&e.to_string())), None),
    }
}

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Normalize a user-entered address: bare host:port gets `http://`, scheme must
/// be http/https, host required, trailing `/` stripped only when no path present.
pub fn normalize_url(input: &str) -> Result<String, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Invalid URL".to_string());
    }
    let candidate = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("http://{trimmed}")
    };
    let url = Url::parse(&candidate).map_err(|_| "Invalid URL".to_string())?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().map_or(true, |h| h.is_empty())
    {
        return Err("Invalid URL".to_string());
    }
    let mut s = url.to_string();
    // Url always serializes a "/" path for bare hosts; drop it unless a path exists.
    if url.path() == "/" && url.query().is_none() && url.fragment().is_none() {
        s.pop();
    }
    Ok(s)
}

/// Returns true if response headers block framing by the dashboard.
/// X-Frame-Options DENY|SAMEORIGIN → blocked; CSP frame-ancestors `'none'` or
/// not listing `dashboard_origin` → blocked; no relevant headers → not blocked.
pub fn parse_embed_headers(
    xfo: Option<&str>,
    csp: Option<&str>,
    dashboard_origin: &str,
) -> bool {
    if let Some(v) = xfo {
        let v = v.trim();
        if v.eq_ignore_ascii_case("deny") || v.eq_ignore_ascii_case("sameorigin") {
            return true;
        }
    }
    if let Some(csp) = csp {
        for directive in csp.split(';') {
            let mut parts = directive.split_whitespace();
            if parts
                .next()
                .is_some_and(|d| d.eq_ignore_ascii_case("frame-ancestors"))
            {
                let sources: Vec<&str> = parts.collect();
                if sources.iter().any(|s| s.eq_ignore_ascii_case("'none'")) {
                    return true;
                }
                let origin = normalize_origin(dashboard_origin);
                let allowed = sources.iter().any(|s| normalize_origin(s) == origin);
                return !allowed;
            }
        }
    }
    false
}

fn normalize_origin(s: &str) -> String {
    s.trim().trim_end_matches('/').to_ascii_lowercase()
}
