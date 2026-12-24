pub mod auth;
pub mod commands;
pub mod metrics;
pub mod probe;
pub mod store;

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::Duration;

use tauri::{Emitter, Manager};

use commands::AppState;
use store::Store;

/// Probe + metrics tick interval (ipc.md Scheduling: fixed 30s, not configurable).
pub const PROBE_INTERVAL_SECS: u64 = 30;

/// Shared probe/metrics logic used by both IPC commands and the background loop.
pub async fn probe_payload(state: &AppState) -> Result<commands::misc::ProbeResponse, String> {
    commands::misc::core_probe_now(state).await
}

pub async fn metrics_payload(state: &AppState) -> Result<commands::misc::MetricsResponse, String> {
    commands::misc::core_metrics_now(state).await
}

fn spawn_background_loop(app: tauri::AppHandle) {
    let busy = Arc::new(AtomicBool::new(false));
    tauri::async_runtime::spawn_blocking(move || loop {
        std::thread::sleep(Duration::from_secs(PROBE_INTERVAL_SECS));
        // Skip tick if previous cycle still running (overlap guard).
        if busy.swap(true, Ordering::SeqCst) {
            continue;
        }
        let state = app.state::<AppState>();
        if let Ok(payload) = tauri::async_runtime::block_on(probe_payload(&state)) {
            let _ = app.emit("probe-update", &payload);
        }
        if let Ok(payload) = tauri::async_runtime::block_on(metrics_payload(&state)) {
            let _ = app.emit("metrics-update", &payload);
        }
        busy.store(false, Ordering::SeqCst);
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            let store = Store::new(dir.join("config.json"));
            let config = store
                .load()
                .map_err(|e| std::io::Error::other(e))?;
            app.manage(AppState::new(store, config));
            spawn_background_loop(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::auth_setup,
            commands::auth_login,
            commands::auth_check,
            commands::app_list,
            commands::app_add,
            commands::app_update,
            commands::app_delete,
            commands::app_reorder,
            commands::settings_get,
            commands::settings_set,
            commands::probe_now,
            commands::metrics_now,
            commands::open_external,
            commands::embed::embed_open,
            commands::embed::embed_close,
            commands::beszel::beszel_stats,
            commands::beszel::beszel_containers,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
