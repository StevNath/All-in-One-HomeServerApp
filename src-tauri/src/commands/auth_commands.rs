//! Auth handlers (ipc.md "Auth").

use serde::{Deserialize, Serialize};

use crate::auth;
use crate::commands::AppState;
use crate::store::AuthConfig;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SessionResponse {
    #[serde(rename = "sessionToken")]
    pub session_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AuthCheckResponse {
    pub valid: bool,
    #[serde(rename = "needsSetup")]
    pub needs_setup: bool,
}

fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn core_auth_setup(state: &AppState, password: &str) -> Result<SessionResponse, String> {
    let mut cfg = state.config.lock().map_err(|_| "Config lock poisoned".to_string())?;
    if cfg.auth.is_some() {
        return Err("Setup already completed".to_string());
    }
    let password_hash = auth::setup(password)?;
    let token = auth::generate_session_token()?;
    cfg.auth = Some(AuthConfig {
        password_hash,
        session_token: Some(token.clone()),
        session_expires_at: Some(auth::format_timestamp(auth::session_expires_at(now_unix()))),
    });
    state.store.save(&cfg)?;
    Ok(SessionResponse { session_token: token })
}

pub fn core_auth_login(state: &AppState, password: &str) -> Result<SessionResponse, String> {
    let mut cfg = state.config.lock().map_err(|_| "Config lock poisoned".to_string())?;
    let Some(auth_cfg) = cfg.auth.as_ref() else {
        return Err("Incorrect password".to_string());
    };
    if !auth::verify_password(password, &auth_cfg.password_hash) {
        return Err("Incorrect password".to_string());
    }
    let token = auth::generate_session_token()?;
    let expires = auth::format_timestamp(auth::session_expires_at(now_unix()));
    if let Some(auth_cfg) = cfg.auth.as_mut() {
        auth_cfg.session_token = Some(token.clone());
        auth_cfg.session_expires_at = Some(expires);
    }
    state.store.save(&cfg)?;
    Ok(SessionResponse { session_token: token })
}

pub fn core_auth_check(state: &AppState, token: &str) -> Result<AuthCheckResponse, String> {
    let cfg = state.config.lock().map_err(|_| "Config lock poisoned".to_string())?;
    let needs_setup = cfg.auth.is_none();
    let auth_cfg = cfg.auth.as_ref();
    let stored = auth_cfg.and_then(|a| a.session_token.as_deref());
    let expires = auth_cfg
        .and_then(|a| a.session_expires_at.as_deref())
        .and_then(auth::parse_timestamp);
    let valid = !needs_setup && auth::is_session_valid(token, stored, expires, now_unix());
    Ok(AuthCheckResponse { valid, needs_setup })
}
