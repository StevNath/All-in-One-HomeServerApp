//! Beszel server stats (host uptime/CPU/RAM/temp).
//! Auth happens Rust-side: PocketBase rejects unauthenticated reads with an
//! EMPTY list (not 401), so a JWT is fetched first; credentials never leave
//! this process.

use serde::{Deserialize, Serialize};

use crate::commands::AppState;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BeszelStatsResponse {
    pub uptime_seconds: Option<f64>,
    pub cpu_percent: Option<f64>,
    /// RAM used as percentage (Beszel mp field = % used, verified live)
    pub memory_used_percent: Option<f64>,
    pub temp_celsius: Option<f64>,
    pub disk_percent: Option<f64>,
}

/// Per-container metrics from Beszel (verified endpoint: /api/collections/containers/records)
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BeszelContainer {
    pub name: String,
    pub cpu_percent: Option<f64>,
    /// Memory in MB as reported by Beszel
    pub memory_mb: Option<f64>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BeszelContainersResponse {
    pub containers: Vec<BeszelContainer>,
}

#[derive(Deserialize)]
struct PbAuthResponse {
    token: String,
}

#[derive(Deserialize)]
struct PbListResponse {
    items: Vec<PbSystem>,
}

#[derive(Deserialize)]
struct PbContainerListResponse {
    items: Vec<PbContainer>,
}

#[derive(Deserialize)]
struct PbContainer {
    name: String,
    #[serde(default)]
    cpu: Option<f64>,
    #[serde(default)]
    memory: Option<f64>, // MB as reported by Beszel
    #[serde(default)]
    status: Option<String>,
}

#[derive(Deserialize)]
struct PbSystem {
    #[serde(default)]
    info: PbInfo,
}

#[derive(Deserialize, Default, Debug)]
pub struct PbInfo {
    // Beszel v0.21 uses short field names (verified live 2026-12-24):
    #[serde(default, rename = "u")]
    uptime: Option<f64>, // uptime in seconds
    #[serde(default)]
    cpu: Option<f64>, // CPU percent
    #[serde(default, rename = "mp")]
    mem_percent: Option<f64>, // RAM used percent
    #[serde(default, rename = "dt")]
    temp_c: Option<f64>, // temperature Celsius
    #[serde(default, rename = "dp")]
    disk_percent: Option<f64>, // disk used percent
}

/// Pure helper: pick the first system's info fields into the response shape.
pub fn stats_from_system(info: &PbInfo) -> BeszelStatsResponse {
    BeszelStatsResponse {
        uptime_seconds: info.uptime,
        cpu_percent: info.cpu,
        memory_used_percent: info.mem_percent,
        temp_celsius: info.temp_c,
        disk_percent: info.disk_percent,
    }
}

async fn beszel_token(
    client: &reqwest::Client,
    base: &str,
    identity: &str,
    password: &str,
) -> Result<String, String> {
    // Try users endpoint first; on ANY auth failure, fall back to _superusers.
    // Beszel admin accounts live in _superusers and users endpoint rejects them with 400.
    let body = serde_json::json!({ "identity": identity, "password": password });
    let users_url = format!("{base}/api/collections/users/auth-with-password");
    if let Ok(res) = client
        .post(&users_url)
        .json(&body)
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
    {
        if res.status().is_success() {
            let auth: PbAuthResponse = res.json().await.map_err(|e| e.to_string())?;
            return Ok(auth.token);
        }
    }
    // Fallback: _superusers collection
    let super_url = format!("{base}/api/collections/_superusers/auth-with-password");
    let res = client
        .post(&super_url)
        .json(&body)
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
        .map_err(|e| format!("Beszel unreachable: {e}"))?;
    if !res.status().is_success() {
        return Err("Beszel auth failed (users and _superusers both rejected)".to_string());
    }
    let auth: PbAuthResponse = res.json().await.map_err(|e| e.to_string())?;
    Ok(auth.token)
}

pub async fn core_beszel_stats(state: &AppState) -> Result<BeszelStatsResponse, String> {
    let (base, identity, password) = {
        let cfg = state.config.lock().map_err(|_| "Config lock poisoned".to_string())?;
        match (&cfg.beszel_url, &cfg.beszel_identity, &cfg.beszel_password) {
            (Some(u), Some(i), Some(p)) => (u.clone(), i.clone(), p.clone()),
            (Some(_), _, _) => return Err("Beszel credentials not set".to_string()),
            _ => return Err("Beszel URL not set".to_string()),
        }
    };
    eprintln!("[beszel] stats requested: base={base} identity={identity}");
    let client = reqwest::Client::new();
    let token = match beszel_token(&client, &base, &identity, &password).await {
        Ok(t) => t,
        Err(e) => {
            eprintln!("[beszel] auth failed: {e}");
            return Err(e);
        }
    };
    eprintln!("[beszel] auth OK, fetching systems...");
    let res = client
        .get(format!("{base}/api/collections/systems/records"))
        .header("Authorization", format!("Bearer {token}"))
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
        .map_err(|e| format!("Beszel unreachable: {e}"))?;
    if !res.status().is_success() {
        let status = res.status();
        eprintln!("[beszel] systems fetch failed: {status}");
        return Err(format!("Beszel systems fetch failed: {status}"));
    }
    let list: PbListResponse = res.json().await.map_err(|e| e.to_string())?;
    eprintln!("[beszel] systems count: {}", list.items.len());
    if let Some(sys) = list.items.first() {
        eprintln!("[beszel] info: {:?}", sys.info);
    }
    let sys = list.items.first().ok_or_else(|| "No systems registered in Beszel".to_string())?;
    Ok(stats_from_system(&sys.info))
}

#[tauri::command]
pub async fn beszel_stats(
    state: State<'_, crate::commands::AppState>,
    session_token: String,
) -> Result<BeszelStatsResponse, String> {
    crate::commands::require_session(&state, &session_token)?;
    core_beszel_stats(&state).await
}

/// Fetch per-container metrics from Beszel (cpu%, memory MB, status).
/// Used to populate app card metrics without Docker API.
#[tauri::command]
pub async fn beszel_containers(
    state: State<'_, crate::commands::AppState>,
    session_token: String,
) -> Result<BeszelContainersResponse, String> {
    crate::commands::require_session(&state, &session_token)?;
    let (base, identity, password) = {
        let cfg = state.config.lock().map_err(|_| "Config lock poisoned".to_string())?;
        match (&cfg.beszel_url, &cfg.beszel_identity, &cfg.beszel_password) {
            (Some(u), Some(i), Some(p)) => (u.clone(), i.clone(), p.clone()),
            _ => return Err("Beszel not configured".to_string()),
        }
    };
    let client = reqwest::Client::new();
    let token = beszel_token(&client, &base, &identity, &password).await?;
    let res = client
        .get(format!("{base}/api/collections/containers/records"))
        .header("Authorization", format!("Bearer {token}"))
        .query(&[
            ("page", "0"),
            ("perPage", "2000"),
            ("fields", "id,name,cpu,memory,status"),
        ])
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
        .map_err(|e| format!("Beszel unreachable: {e}"))?;
    if !res.status().is_success() {
        return Err(format!("Beszel containers fetch failed: {}", res.status()));
    }
    let list: PbContainerListResponse = res.json().await.map_err(|e| e.to_string())?;
    let containers = list
        .items
        .into_iter()
        .map(|c| BeszelContainer {
            name: c.name,
            cpu_percent: c.cpu,
            memory_mb: c.memory,
            status: c.status,
        })
        .collect();
    Ok(BeszelContainersResponse { containers })
}

use tauri::State;
