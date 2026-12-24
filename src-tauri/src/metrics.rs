//! Container metrics via Docker Engine API (research.md R4): one-shot stats poll, best-effort.
//! shortcut: stats fetched through reqwest (bollard's `stats` returns a futures stream and
//! `futures-util` is not a direct dep) — switch to bollard stream if futures-util is ever added.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use bollard::container::{ListContainersOptions, Stats as DockerStats};
use bollard::{Docker, API_DEFAULT_VERSION};
use reqwest::Url;
use uuid::Uuid;

use crate::store::{AppConfig, Metrics};

const METRICS_TIMEOUT_SECS: u64 = 5;

#[derive(Debug, Clone, PartialEq)]
pub struct MetricsResult {
    pub id: Uuid,
    pub metrics: Option<Metrics>,
}

/// Best-effort per-app metrics. Never fails the batch: unavailable → `metrics: None`.
pub async fn metrics_all(config: &AppConfig) -> Vec<MetricsResult> {
    let none_all = || {
        config
            .apps
            .iter()
            .map(|a| MetricsResult { id: a.id, metrics: None })
            .collect::<Vec<_>>()
    };
    let Some(host) = config.docker_host.as_deref() else {
        return none_all();
    };
    let Ok(docker) = Docker::connect_with_http(host, METRICS_TIMEOUT_SECS, API_DEFAULT_VERSION) else {
        return none_all();
    };
    let options = Some(ListContainersOptions::<String> { all: true, ..Default::default() });
    let Ok(containers) = docker.list_containers(options).await else {
        return none_all();
    };
    let Ok(client) = reqwest::Client::builder()
        .timeout(Duration::from_secs(METRICS_TIMEOUT_SECS))
        .build()
    else {
        return none_all();
    };

    let mut results = Vec::with_capacity(config.apps.len());
    for app in &config.apps {
        let url_port = parse_port(&app.url);
        let matched = containers.iter().find(|c| {
            let names = c.names.as_deref().unwrap_or(&[]);
            let ports: Vec<u16> = c
                .ports
                .as_ref()
                .map(|ps| ps.iter().filter_map(|p| p.public_port).collect())
                .unwrap_or_default();
            container_matches(app.container.as_deref(), url_port, names, &ports)
        });
        let metrics = match matched {
            Some(c) => {
                let id = c
                    .id
                    .as_deref()
                    .or_else(|| c.names.as_deref().and_then(|n| n.first()).map(String::as_str))
                    .map(|s| s.trim_start_matches('/'))
                    .unwrap_or("");
                if id.is_empty() {
                    None
                } else {
                    fetch_stats(&client, host, id).await
                }
            }
            None => None,
        };
        results.push(MetricsResult { id: app.id, metrics });
    }
    results
}

/// Docker `GET /containers/{id}/stats?stream=false` one-shot.
async fn fetch_stats(client: &reqwest::Client, host: &str, id: &str) -> Option<Metrics> {
    let url = format!("{}/containers/{id}/stats?stream=false", host.trim_end_matches('/'));
    let stats: DockerStats = client
        .get(url)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .await
        .ok()?;
    let (cpu_percent, memory_bytes) = metrics_from_stats(&stats);
    Some(Metrics {
        cpu_percent,
        memory_bytes,
        sampled_at: crate::auth::format_timestamp(now_unix()),
    })
}

/// (cpuPercent 0-100 one decimal, memoryBytes) from a raw Docker stats sample.
pub fn metrics_from_stats(stats: &DockerStats) -> (Option<f64>, Option<u64>) {
    let cpu = compute_cpu_percent(
        stats.cpu_stats.cpu_usage.total_usage as f64,
        stats.precpu_stats.cpu_usage.total_usage as f64,
        stats.cpu_stats.system_cpu_usage.unwrap_or(0) as f64,
        stats.precpu_stats.system_cpu_usage.unwrap_or(0) as f64,
    )
    .map(|pct| {
        let cpus = stats
            .cpu_stats
            .online_cpus
            .or_else(|| stats.cpu_stats.cpu_usage.percpu_usage.as_ref().map(|c| c.len() as u64))
            .unwrap_or(1)
            .max(1) as f64;
        let pct = (pct * cpus).clamp(0.0, 100.0);
        (pct * 10.0).round() / 10.0
    });
    (cpu, stats.memory_stats.usage)
}

/// Standard Docker CPU% formula for one core; caller scales by online CPUs.
/// None when the system delta is zero/negative (first sample) or counters went backwards.
pub fn compute_cpu_percent(cpu: f64, precpu: f64, system: f64, presystem: f64) -> Option<f64> {
    let cpu_delta = cpu - precpu;
    let system_delta = system - presystem;
    if system_delta <= 0.0 || cpu_delta < 0.0 {
        return None;
    }
    Some(cpu_delta / system_delta * 100.0)
}

/// Published port from an app URL (network address in the URL, not the container port).
pub fn parse_port(url: &str) -> Option<u16> {
    let normalized = crate::probe::normalize_url(url).ok()?;
    let u = Url::parse(&normalized).ok()?;
    u.port_or_known_default()
}

/// Explicit `container` name is authoritative (exact match, leading `/` trimmed).
/// Only without a name does the published-port fallback apply.
pub fn container_matches(
    app_container: Option<&str>,
    app_url_port: Option<u16>,
    container_names: &[String],
    container_ports: &[u16],
) -> bool {
    if let Some(name) = app_container.map(str::trim).filter(|n| !n.is_empty()) {
        let name = name.trim_start_matches('/');
        return container_names.iter().any(|n| n.trim_start_matches('/') == name);
    }
    match app_url_port {
        Some(p) => container_ports.contains(&p),
        None => false,
    }
}

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
