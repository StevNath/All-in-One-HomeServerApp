//! IPC command handlers per specs/001-app-dashboard/contracts/ipc.md.
//! Commands are thin wrappers; unit-testable core logic lives in `core` fns.

pub mod apps;
pub mod beszel;
pub mod auth_commands;
pub mod embed;
pub mod misc;
pub mod settings;

use std::collections::HashSet;
use std::sync::Mutex;

use tauri::State;

use crate::store::AppConfig;

/// Shared app state: `Store` (file path only) + in-memory `AppConfig` document.
pub struct AppState {
    pub store: crate::store::Store,
    pub config: Mutex<AppConfig>,
    /// App ids whose last probe reported embedBlocked (in-memory, not persisted).
    pub embed_blocked: Mutex<HashSet<String>>,
}

impl AppState {
    pub fn new(store: crate::store::Store, config: AppConfig) -> Self {
        Self {
            store,
            config: Mutex::new(config),
            embed_blocked: Mutex::new(HashSet::new()),
        }
    }
}

/// Session check shared by every command except `auth_*` and `open_external`.
pub fn require_session(state: &AppState, token: &str) -> Result<(), String> {
    let cfg = state.config.lock().map_err(|_| "Config lock poisoned".to_string())?;
    let auth = cfg.auth.as_ref();
    let stored = auth.and_then(|a| a.session_token.as_deref());
    let expires = auth
        .and_then(|a| a.session_expires_at.as_deref())
        .and_then(crate::auth::parse_timestamp);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    if crate::auth::is_session_valid(token, stored, expires, now) {
        Ok(())
    } else {
        Err("Session expired".to_string())
    }
}

#[tauri::command]
pub fn auth_setup(
    state: State<'_, AppState>,
    password: String,
) -> Result<auth_commands::SessionResponse, String> {
    auth_commands::core_auth_setup(&state, &password)
}

#[tauri::command]
pub fn auth_login(
    state: State<'_, AppState>,
    password: String,
) -> Result<auth_commands::SessionResponse, String> {
    auth_commands::core_auth_login(&state, &password)
}

#[tauri::command]
pub fn auth_check(
    state: State<'_, AppState>,
    session_token: String,
) -> Result<auth_commands::AuthCheckResponse, String> {
    auth_commands::core_auth_check(&state, &session_token)
}

#[tauri::command]
pub fn app_list(
    state: State<'_, AppState>,
    session_token: String,
) -> Result<apps::AppListResponse, String> {
    require_session(&state, &session_token)?;
    apps::core_app_list(&state)
}

#[tauri::command]
pub fn app_add(
    state: State<'_, AppState>,
    session_token: String,
    name: String,
    url: String,
    open_external: Option<bool>,
    container: Option<String>,
) -> Result<apps::AppResponse, String> {
    require_session(&state, &session_token)?;
    apps::core_app_add(&state, &name, &url, open_external.unwrap_or(false), container)
}

#[tauri::command]
pub fn app_update(
    state: State<'_, AppState>,
    session_token: String,
    id: String,
    name: Option<String>,
    url: Option<String>,
    open_external: Option<bool>,
    container: Option<String>,
) -> Result<apps::AppResponse, String> {
    require_session(&state, &session_token)?;
    apps::core_app_update(&state, &id, name, url, open_external, container)
}

#[tauri::command]
pub fn app_delete(
    state: State<'_, AppState>,
    session_token: String,
    id: String,
) -> Result<serde_json::Value, String> {
    require_session(&state, &session_token)?;
    apps::core_app_delete(&state, &id)?;
    Ok(serde_json::json!({}))
}

#[tauri::command]
pub fn app_reorder(
    state: State<'_, AppState>,
    session_token: String,
    ordered_ids: Vec<String>,
) -> Result<apps::AppListResponse, String> {
    require_session(&state, &session_token)?;
    apps::core_app_reorder(&state, &ordered_ids)
}

#[tauri::command]
pub fn settings_get(
    state: State<'_, AppState>,
    session_token: String,
) -> Result<settings::SettingsResponse, String> {
    require_session(&state, &session_token)?;
    settings::core_settings_get(&state)
}

#[tauri::command]
pub fn settings_set(
    state: State<'_, AppState>,
    session_token: String,
    docker_host: Option<String>,
    beszel_url: Option<String>,
    beszel_identity: Option<String>,
    beszel_password: Option<String>,
) -> Result<serde_json::Value, String> {
    require_session(&state, &session_token)?;
    settings::core_settings_set(&state, docker_host, beszel_url, beszel_identity, beszel_password)?;
    Ok(serde_json::json!({}))
}

#[tauri::command]
pub async fn probe_now(
    state: State<'_, AppState>,
    session_token: String,
) -> Result<misc::ProbeResponse, String> {
    require_session(&state, &session_token)?;
    misc::core_probe_now(&state).await
}

#[tauri::command]
pub async fn metrics_now(
    state: State<'_, AppState>,
    session_token: String,
) -> Result<misc::MetricsResponse, String> {
    require_session(&state, &session_token)?;
    misc::core_metrics_now(&state).await
}

#[tauri::command]
pub fn open_external(url: String) -> Result<serde_json::Value, String> {
    misc::core_open_external(&url)?;
    Ok(serde_json::json!({}))
}
