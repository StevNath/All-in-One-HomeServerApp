//! Settings handlers (ipc.md "External" settings_get/settings_set).

use serde::{Deserialize, Serialize};

use crate::commands::AppState;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SettingsResponse {
    #[serde(rename = "dockerHost")]
    pub docker_host: Option<String>,
    #[serde(rename = "beszelUrl", skip_serializing_if = "Option::is_none")]
    pub beszel_url: Option<String>,
}

pub fn core_settings_get(state: &AppState) -> Result<SettingsResponse, String> {
    let cfg = state.config.lock().map_err(|_| "Config lock poisoned".to_string())?;
    Ok(SettingsResponse { docker_host: cfg.docker_host.clone(), beszel_url: cfg.beszel_url.clone() })
}

pub fn core_settings_set(
    state: &AppState,
    docker_host: Option<String>,
    beszel_url: Option<String>,
    beszel_identity: Option<String>,
    beszel_password: Option<String>,
) -> Result<(), String> {
    let mut cfg = state.config.lock().map_err(|_| "Config lock poisoned".to_string())?;
    state.store.set_settings(&mut cfg, docker_host, beszel_url, beszel_identity, beszel_password)
}
