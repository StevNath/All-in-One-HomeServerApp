//! Embedded view commands (spec clarify 2026-12-23: embed is ALWAYS in-page iframe
//! with a host-rendered top bar — no child windows. Apps refusing iframes fall back
//! to the external browser via the blocked panel).

use serde::{Deserialize, Serialize};

use crate::commands::AppState;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EmbedOpenResponse {
    pub url: String,
    /// Always "iframe" since the in-page redesign; kept in the payload so the
    /// frontend contract stays stable.
    pub strategy: String,
}

#[derive(Debug, Clone)]
pub struct EmbedTarget {
    pub app_id: String,
    pub name: String,
    pub url: String,
}

/// Validates app existence, openExternal preference, and probe embedBlocked.
/// embedBlocked now applies on ALL platforms (iframe everywhere).
pub fn core_prepare_embed(state: &AppState, app_id: &str) -> Result<EmbedTarget, String> {
    let app = {
        let cfg = state.config.lock().map_err(|_| "Config lock poisoned".to_string())?;
        cfg.apps.iter().find(|a| a.id.to_string() == app_id).cloned()
    };
    let app = app.ok_or_else(|| "App not found".to_string())?;
    if app.open_external {
        return Err("App configured to open in external browser".to_string());
    }
    let blocked = state
        .embed_blocked
        .lock()
        .map(|s| s.contains(app_id))
        .unwrap_or(false);
    if blocked {
        return Err("Embed blocked".to_string());
    }
    Ok(EmbedTarget {
        app_id: app.id.to_string(),
        name: app.name,
        url: app.url,
    })
}

#[tauri::command]
pub fn embed_open(
    state: tauri::State<'_, AppState>,
    session_token: String,
    app_id: String,
) -> Result<EmbedOpenResponse, String> {
    crate::commands::require_session(&state, &session_token)?;
    let target = core_prepare_embed(&state, &app_id)?;
    Ok(EmbedOpenResponse {
        url: target.url,
        strategy: "iframe".to_string(),
    })
}

/// Kept for contract compatibility; with in-page embeds there is no native window
/// to close — the frontend just clears its embed state.
#[tauri::command]
pub fn embed_close(
    state: tauri::State<'_, AppState>,
    session_token: String,
    _app_id: String,
) -> Result<(), String> {
    crate::commands::require_session(&state, &session_token)?;
    Ok(())
}
