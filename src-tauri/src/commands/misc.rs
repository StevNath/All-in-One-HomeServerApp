//! Probe/metrics commands + open_external (ipc.md "Probe & Metrics" / "External").
//! Real metrics in T034.

use serde::{Deserialize, Serialize};

use crate::commands::apps::MetricsDto;
use crate::commands::AppState;

pub use crate::probe::ProbeResult;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProbeResponse {
    pub results: Vec<ProbeResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MetricsResult {
    pub id: String,
    pub metrics: Option<MetricsDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MetricsResponse {
    pub results: Vec<MetricsResult>,
}

/// Real probe: GET every app (3s timeout, concurrent), update in-memory statuses.
pub async fn core_probe_now(state: &AppState) -> Result<ProbeResponse, String> {
    let snapshot = {
        let cfg = state.config.lock().map_err(|_| "Config lock poisoned".to_string())?;
        cfg.clone()
    };
    let results = crate::probe::probe_all(&snapshot).await;
    {
        let mut cfg = state.config.lock().map_err(|_| "Config lock poisoned".to_string())?;
        for r in &results {
            if let Some(app) = cfg.apps.iter_mut().find(|a| a.id.to_string() == r.id) {
                app.status = r.status.clone();
                app.last_checked_at = Some(r.last_checked_at.clone());
            }
        }
    }
    if let Ok(mut blocked) = state.embed_blocked.lock() {
        for r in &results {
            match r.embed_blocked {
                Some(true) => {
                    blocked.insert(r.id.clone());
                }
                Some(false) => {
                    blocked.remove(&r.id);
                }
                None => {}
            }
        }
    }
    Ok(ProbeResponse { results })
}

/// Real metrics: Docker Engine API best-effort per app, update in-memory cache.
pub async fn core_metrics_now(state: &AppState) -> Result<MetricsResponse, String> {
    let snapshot = {
        let cfg = state.config.lock().map_err(|_| "Config lock poisoned".to_string())?;
        cfg.clone()
    };
    let raw = crate::metrics::metrics_all(&snapshot).await;
    let results: Vec<MetricsResult> = raw
        .iter()
        .map(|r| MetricsResult {
            id: r.id.to_string(),
            metrics: r.metrics.as_ref().map(|m| MetricsDto {
                cpu_percent: m.cpu_percent,
                memory_bytes: m.memory_bytes,
                sampled_at: m.sampled_at.clone(),
            }),
        })
        .collect();
    if let Ok(mut cfg) = state.config.lock() {
        for r in &raw {
            if let Some(app) = cfg.apps.iter_mut().find(|a| a.id == r.id) {
                app.metrics = r.metrics.clone();
            }
        }
    }
    Ok(MetricsResponse { results })
}

pub fn core_open_external(url: &str) -> Result<(), String> {
    let url = crate::store::normalize_url(url)?;
    tauri_plugin_opener::open_url(url, None::<&str>).map_err(|e| format!("Failed to open URL: {e}"))
}
