//! App CRUD + reorder handlers (ipc.md "App CRUD").
//! DTO serialization lives here; persistence rules in `Store`.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::commands::AppState;
use crate::store::App;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppDto {
    pub id: String,
    pub name: String,
    pub url: String,
    pub container: Option<String>,
    #[serde(rename = "openExternal")]
    pub open_external: bool,
    pub order: i32,
    pub status: String,
    #[serde(rename = "lastCheckedAt")]
    pub last_checked_at: Option<String>,
    pub metrics: Option<MetricsDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MetricsDto {
    #[serde(rename = "cpuPercent")]
    pub cpu_percent: Option<f64>,
    #[serde(rename = "memoryBytes")]
    pub memory_bytes: Option<u64>,
    #[serde(rename = "sampledAt")]
    pub sampled_at: String,
}

impl From<&App> for AppDto {
    fn from(a: &App) -> Self {
        Self {
            id: a.id.to_string(),
            name: a.name.clone(),
            url: a.url.clone(),
            container: a.container.clone(),
            open_external: a.open_external,
            order: a.order,
            status: a.status.clone(),
            last_checked_at: a.last_checked_at.clone(),
            metrics: a.metrics.as_ref().map(|m| MetricsDto {
                cpu_percent: m.cpu_percent,
                memory_bytes: m.memory_bytes,
                sampled_at: m.sampled_at.clone(),
            }),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppResponse {
    pub app: AppDto,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppListResponse {
    pub apps: Vec<AppDto>,
}

fn sorted_dtos(apps: &[App]) -> Vec<AppDto> {
    let mut dtos: Vec<AppDto> = apps.iter().map(AppDto::from).collect();
    dtos.sort_by_key(|a| a.order);
    dtos
}

pub fn core_app_list(state: &AppState) -> Result<AppListResponse, String> {
    let cfg = state.config.lock().map_err(|_| "Config lock poisoned".to_string())?;
    Ok(AppListResponse { apps: sorted_dtos(&cfg.apps) })
}

pub fn core_app_add(
    state: &AppState,
    name: &str,
    url: &str,
    open_external: bool,
    container: Option<String>,
) -> Result<AppResponse, String> {
    let mut cfg = state.config.lock().map_err(|_| "Config lock poisoned".to_string())?;
    let app = state.store.add_app(&mut cfg, name, url, container, open_external)?;
    Ok(AppResponse { app: AppDto::from(&app) })
}

pub fn core_app_update(
    state: &AppState,
    id: &str,
    name: Option<String>,
    url: Option<String>,
    open_external: Option<bool>,
    container: Option<String>,
) -> Result<AppResponse, String> {
    let id = parse_id(id)?;
    let mut cfg = state.config.lock().map_err(|_| "Config lock poisoned".to_string())?;
    // JSON null and omitted both arrive as None; an empty container string clears it.
    let app = state
        .store
        .update_app(&mut cfg, id, name, url, open_external, container.map(Some))?;
    Ok(AppResponse { app: AppDto::from(&app) })
}

pub fn core_app_delete(state: &AppState, id: &str) -> Result<(), String> {
    let id = parse_id(id)?;
    let mut cfg = state.config.lock().map_err(|_| "Config lock poisoned".to_string())?;
    state.store.delete_app(&mut cfg, id)
}

pub fn core_app_reorder(
    state: &AppState,
    ordered_ids: &[String],
) -> Result<AppListResponse, String> {
    let ids: Vec<Uuid> = ordered_ids
        .iter()
        .map(|s| parse_id(s))
        .collect::<Result<Vec<_>, _>>()?;
    let mut cfg = state.config.lock().map_err(|_| "Config lock poisoned".to_string())?;
    state.store.reorder(&mut cfg, &ids)?;
    Ok(AppListResponse { apps: sorted_dtos(&cfg.apps) })
}

fn parse_id(id: &str) -> Result<Uuid, String> {
    Uuid::parse_str(id).map_err(|_| "App not found".to_string())
}
