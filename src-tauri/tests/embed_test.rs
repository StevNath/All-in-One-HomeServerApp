use std::fs;

use homeserver_app_lib::commands::{self, AppState};
use homeserver_app_lib::store::Store;
use uuid::Uuid;

fn temp_state(tag: &str) -> (std::path::PathBuf, AppState) {
    let dir = std::env::temp_dir().join(format!("embed_test_{}_{}", tag, Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let store = Store::new(dir.join("config.json"));
    let cfg = store.load().unwrap();
    (dir, AppState::new(store, cfg))
}

#[test]
fn prepare_embed_errors_and_blocking() {
    let (dir, state) = temp_state("prepare");
    let added = commands::apps::core_app_add(&state, "Jellyfin", "http://x:8096", false, None).unwrap();
    let id = added.app.id.clone();

    let missing = commands::embed::core_prepare_embed(&state, "nope").unwrap_err();
    assert_eq!(missing, "App not found");

    commands::apps::core_app_update(&state, &id, None, None, Some(true), None).unwrap();
    let err = commands::embed::core_prepare_embed(&state, &id).unwrap_err();
    assert_eq!(err, "App configured to open in external browser");
    commands::apps::core_app_update(&state, &id, None, None, Some(false), None).unwrap();

    // embedBlocked applies on ALL platforms now (iframe everywhere)
    state.embed_blocked.lock().unwrap().insert(id.clone());
    let blocked = commands::embed::core_prepare_embed(&state, &id).unwrap_err();
    assert_eq!(blocked, "Embed blocked");

    state.embed_blocked.lock().unwrap().clear();
    let ok = commands::embed::core_prepare_embed(&state, &id).unwrap();
    assert_eq!(ok.url, "http://x:8096");

    fs::remove_dir_all(dir).unwrap();
}
