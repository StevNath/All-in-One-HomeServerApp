//! Config store: load/save `<config>.json` with atomic write + corruption recovery.
//! Canonical shapes per specs/001-app-dashboard/data-model.md.

use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppConfig {
    pub version: u32,
    #[serde(rename = "dockerHost")]
    pub docker_host: Option<String>,
    #[serde(
        rename = "beszelUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub beszel_url: Option<String>,
    #[serde(rename = "beszelIdentity", default, skip_serializing_if = "Option::is_none")]
    pub beszel_identity: Option<String>,
    #[serde(rename = "beszelPassword", default, skip_serializing_if = "Option::is_none")]
    pub beszel_password: Option<String>,
    #[serde(default)]
    pub apps: Vec<App>,
    pub auth: Option<AuthConfig>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self { version: 1, docker_host: None, beszel_url: None, beszel_identity: None, beszel_password: None, apps: Vec::new(), auth: None }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct App {
    pub id: Uuid,
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub container: Option<String>,
    #[serde(default)]
    pub open_external: bool,
    #[serde(default)]
    pub order: i32,
    #[serde(default = "default_status")]
    pub status: String,
    #[serde(default)]
    pub last_checked_at: Option<String>,
    #[serde(default)]
    pub metrics: Option<Metrics>,
}

fn default_status() -> String {
    "unknown".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Metrics {
    #[serde(rename = "cpuPercent")]
    pub cpu_percent: Option<f64>,
    #[serde(rename = "memoryBytes")]
    pub memory_bytes: Option<u64>,
    pub sampled_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AuthConfig {
    #[serde(rename = "passwordHash")]
    pub password_hash: String,
    #[serde(rename = "sessionToken", default)]
    pub session_token: Option<String>,
    /// RFC3339 UTC; needed by `auth::is_session_valid` (ipc.md session model).
    #[serde(
        rename = "sessionExpiresAt",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub session_expires_at: Option<String>,
}

/// Manages one config file path. Path injection point: caller (lib.rs) resolves app-data dir.
pub struct Store {
    pub path: PathBuf,
}

impl Store {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Missing file -> fresh default doc. Corrupt file -> backup `<stem>.corrupt-<unix-ms>.json`
    /// + fresh doc (data-model.md persistence rules). Higher `version` -> hard error (config-schema.md).
    pub fn load(&self) -> Result<AppConfig, String> {
        let raw = match fs::read_to_string(&self.path) {
            Ok(r) => r,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(AppConfig::default()),
            Err(e) => return Err(format!("Failed to read config file: {e}")),
        };
        let value: serde_json::Value = match serde_json::from_str(&raw) {
            Ok(v) => v,
            Err(e) => {
                self.backup_corrupt();
                eprintln!("store: config corrupt ({e}), backed up and started fresh");
                return Ok(AppConfig::default());
            }
        };
        let version = value.get("version").and_then(|v| v.as_u64()).unwrap_or(0);
        if version != 1 {
            return Err(format!("Unsupported config version {version}; this app supports version 1"));
        }
        // Per-app recovery: one invalid app is dropped, the rest survive (never panic on user data).
        let raw_apps = value.get("apps").and_then(|v| v.as_array()).cloned().unwrap_or_default();
        let mut apps: Vec<App> = Vec::new();
        let mut seen_ids: Vec<Uuid> = Vec::new();
        let mut seen_names: Vec<String> = Vec::new();
        for raw in raw_apps {
            let Ok(app) = serde_json::from_value::<App>(raw) else {
                eprintln!("store: dropped an app entry with invalid shape");
                continue;
            };
            if app.name.trim().is_empty() || app.name.len() > 64 {
                eprintln!("store: dropped app {:?}: invalid name", app.name);
                continue;
            }
            if normalize_url(&app.url).is_err() {
                eprintln!("store: dropped app {:?}: invalid url {:?}", app.name, app.url);
                continue;
            }
            if seen_ids.contains(&app.id) {
                eprintln!("store: dropped app {:?}: duplicate id", app.name);
                continue;
            }
            let lower = app.name.to_lowercase();
            if seen_names.contains(&lower) {
                eprintln!("store: dropped app {:?}: duplicate name", app.name);
                continue;
            }
            seen_ids.push(app.id);
            seen_names.push(lower);
            apps.push(app);
        }
        apps.sort_by(|a, b| a.order.cmp(&b.order).then(a.id.cmp(&b.id)));
        normalize_orders(&mut apps);

        // Invalid dockerHost at load: warn + disable metrics (config-schema.md), keep config running.
        let docker_host = value
            .get("dockerHost")
            .and_then(|v| if v.is_null() { None } else { v.as_str() })
            .map(str::to_string);
        let docker_host = match docker_host {
            Some(h) if normalize_url(&h).is_ok() => Some(h),
            Some(h) => {
                eprintln!("store: invalid dockerHost {h:?}, metrics disabled");
                None
            }
            None => None,
        };

        // Same policy as dockerHost: invalid beszelUrl at load warns + disables stats.
        let beszel_url = value
            .get("beszelUrl")
            .and_then(|v| if v.is_null() { None } else { v.as_str() })
            .map(str::to_string);
        let beszel_url = match beszel_url {
            Some(u) if normalize_url(&u).is_ok() => Some(u),
            Some(u) => {
                eprintln!("store: invalid beszelUrl {u:?}, server stats disabled");
                None
            }
            None => None,
        };
        // Beszel hub (PocketBase) rejects unauthenticated reads with an EMPTY list
        // (not 401), so credentials live here and never leave the Rust process.
        let beszel_identity = value
            .get("beszelIdentity")
            .and_then(|v| if v.is_null() { None } else { v.as_str() })
            .map(str::to_string);
        let beszel_password = value
            .get("beszelPassword")
            .and_then(|v| if v.is_null() { None } else { v.as_str() })
            .map(str::to_string);

        let auth = match value.get("auth") {
            Some(v) if !v.is_null() => match serde_json::from_value::<AuthConfig>(v.clone()) {
                Ok(a) => Some(a),
                Err(_) => {
                    eprintln!("store: invalid auth entry, treated as not set up");
                    None
                }
            },
            _ => None,
        };

        Ok(AppConfig { version: 1, docker_host, beszel_url, beszel_identity, beszel_password, apps, auth })
    }

    /// Atomic write: temp file in same dir + rename over target.
    pub fn save(&self, cfg: &AppConfig) -> Result<(), String> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("Failed to create config directory: {e}"))?;
        }
        let mut out = cfg.clone();
        out.apps.sort_by_key(|a| a.order);
        let data = serde_json::to_string_pretty(&out)
            .map_err(|e| format!("Failed to serialize config: {e}"))?;
        let tmp = self.path.with_extension("json.tmp");
        fs::write(&tmp, data).map_err(|e| format!("Failed to write config: {e}"))?;
        fs::rename(&tmp, &self.path).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            format!("Failed to replace config file: {e}")
        })?;
        Ok(())
    }

    fn backup_corrupt(&self) {
        let ms = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        let stem = self.path.file_stem().and_then(|s| s.to_str()).unwrap_or("config");
        let backup = self.path.with_file_name(format!("{stem}.corrupt-{ms}.json"));
        let _ = fs::copy(&self.path, &backup);
    }

    pub fn add_app(
        &self,
        cfg: &mut AppConfig,
        name: &str,
        url: &str,
        container: Option<String>,
        open_external: bool,
    ) -> Result<App, String> {
        let name = validate_name(name)?;
        if cfg.apps.iter().any(|a| a.name.eq_ignore_ascii_case(&name)) {
            return Err(format!("An app named \"{name}\" already exists"));
        }
        let url = normalize_url(url)?;
        let app = App {
            id: Uuid::new_v4(),
            name,
            url,
            container: container
                .map(|c| c.trim().to_string())
                .filter(|c| !c.is_empty()),
            open_external,
            order: cfg.apps.len() as i32,
            status: default_status(),
            last_checked_at: None,
            metrics: None,
        };
        cfg.apps.push(app.clone());
        self.save(cfg)?;
        Ok(app)
    }

    /// Partial update; `container: None` = keep, `Some(None)` = clear.
    /// URL change resets status to unknown + clears metrics (data-model.md state transitions).
    #[allow(clippy::type_complexity)]
    pub fn update_app(
        &self,
        cfg: &mut AppConfig,
        id: Uuid,
        name: Option<String>,
        url: Option<String>,
        open_external: Option<bool>,
        container: Option<Option<String>>,
    ) -> Result<App, String> {
        let idx = cfg
            .apps
            .iter()
            .position(|a| a.id == id)
            .ok_or_else(|| "App not found".to_string())?;
        if let Some(n) = &name {
            let n = validate_name(n)?;
            if cfg.apps.iter().any(|a| a.id != id && a.name.eq_ignore_ascii_case(&n)) {
                return Err(format!("An app named \"{n}\" already exists"));
            }
        }
        let new_url = match &url {
            Some(u) => Some(normalize_url(u)?),
            None => None,
        };
        let app = &mut cfg.apps[idx];
        if let Some(n) = name {
            app.name = n;
        }
        if let Some(u) = new_url {
            if u != app.url {
                app.status = default_status();
                app.last_checked_at = None;
                app.metrics = None;
            }
            app.url = u;
        }
        if let Some(o) = open_external {
            app.open_external = o;
        }
        if let Some(c) = container {
            app.container = c
                .map(|c| c.trim().to_string())
                .filter(|c| !c.is_empty());
        }
        let app = app.clone();
        self.save(cfg)?;
        Ok(app)
    }

    pub fn delete_app(&self, cfg: &mut AppConfig, id: Uuid) -> Result<(), String> {
        let idx = cfg
            .apps
            .iter()
            .position(|a| a.id == id)
            .ok_or_else(|| "App not found".to_string())?;
        cfg.apps.remove(idx);
        normalize_orders(&mut cfg.apps);
        self.save(cfg)?;
        Ok(())
    }

    /// `ordered_ids` must contain exactly the current app ids (ipc.md app_reorder).
    pub fn reorder(&self, cfg: &mut AppConfig, ordered_ids: &[Uuid]) -> Result<(), String> {
        let mut current: Vec<Uuid> = cfg.apps.iter().map(|a| a.id).collect();
        let mut given = ordered_ids.to_vec();
        current.sort();
        given.sort();
        if current != given {
            return Err("Ordered IDs do not match the current app list".to_string());
        }
        for (i, id) in ordered_ids.iter().enumerate() {
            if let Some(a) = cfg.apps.iter_mut().find(|a| a.id == *id) {
                a.order = i as i32;
            }
        }
        cfg.apps.sort_by_key(|a| a.order);
        self.save(cfg)?;
        Ok(())
    }

    pub fn set_settings(
        &self,
        cfg: &mut AppConfig,
        docker_host: Option<String>,
        beszel_url: Option<String>,
        beszel_identity: Option<String>,
        beszel_password: Option<String>,
    ) -> Result<(), String> {
        let host = match docker_host {
            Some(h) if h.trim().is_empty() => None,
            Some(h) => Some(normalize_url(&h)?),
            None => None,
        };
        let beszel = match beszel_url {
            Some(u) if u.trim().is_empty() => None,
            Some(u) => Some(normalize_url(&u)?),
            None => None,
        };
        cfg.docker_host = host;
        cfg.beszel_url = beszel;
        // Credentials: empty string clears; Some stores verbatim (never logged).
        cfg.beszel_identity = beszel_identity.filter(|v| !v.trim().is_empty());
        cfg.beszel_password = beszel_password.filter(|v| !v.trim().is_empty());
        self.save(cfg)?;
        Ok(())
    }
}

/// Single source: `probe::normalize_url` (T007).
pub fn normalize_url(input: &str) -> Result<String, String> {
    crate::probe::normalize_url(input)
}

fn validate_name(name: &str) -> Result<String, String> {
    let n = name.trim();
    if n.is_empty() || n.len() > 64 {
        return Err("Name must be 1-64 characters".to_string());
    }
    Ok(n.to_string())
}

fn normalize_orders(apps: &mut [App]) {
    for (i, a) in apps.iter_mut().enumerate() {
        a.order = i as i32;
    }
}
