use std::fs;

use homeserver_app_lib::commands::{self, AppState};
use homeserver_app_lib::store::{AppConfig, Store};
use uuid::Uuid;

fn temp_state(tag: &str) -> (std::path::PathBuf, AppState) {
    let dir = std::env::temp_dir().join(format!("commands_test_{}_{}", tag, Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let store = Store::new(dir.join("config.json"));
    let cfg = store.load().unwrap();
    (dir, AppState::new(store, cfg))
}

#[test]
fn auth_setup_login_check_flow() {
    let (dir, state) = temp_state("auth");
    let check = commands::auth_commands::core_auth_check(&state, "nope").unwrap();
    assert!(check.needs_setup);
    assert!(!check.valid);

    let resp = commands::auth_commands::core_auth_setup(&state, "password123").unwrap();
    assert_eq!(resp.session_token.len(), 64);
    let again = commands::auth_commands::core_auth_setup(&state, "password123").unwrap_err();
    assert_eq!(again, "Setup already completed");

    let check = commands::auth_commands::core_auth_check(&state, &resp.session_token).unwrap();
    assert!(check.valid);
    assert!(!check.needs_setup);

    let bad = commands::auth_commands::core_auth_login(&state, "wrongpassword").unwrap_err();
    assert_eq!(bad, "Incorrect password");
    let login = commands::auth_commands::core_auth_login(&state, "password123").unwrap();
    assert_ne!(login.session_token, resp.session_token);

    let old_check = commands::auth_commands::core_auth_check(&state, &resp.session_token).unwrap();
    assert!(!old_check.valid, "old token replaced by login");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn session_required_for_non_auth_commands() {
    let (dir, state) = temp_state("session");
    assert_eq!(
        commands::require_session(&state, "bad-token").unwrap_err(),
        "Session expired"
    );
    let token = commands::auth_commands::core_auth_setup(&state, "password123")
        .unwrap()
        .session_token;
    assert!(commands::require_session(&state, &token).is_ok());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn app_crud_roundtrip_via_core() {
    let (dir, state) = temp_state("crud");
    let added = commands::apps::core_app_add(&state, "Jellyfin", "192.168.1.10:8096", false, None)
        .unwrap();
    assert_eq!(added.app.url, "http://192.168.1.10:8096");
    assert_eq!(added.app.order, 0);
    assert_eq!(added.app.status, "unknown");

    let dup = commands::apps::core_app_add(&state, "jellyfin", "http://x:2", false, None)
        .unwrap_err();
    assert!(dup.contains("already exists"), "got: {dup}");
    let bad_url =
        commands::apps::core_app_add(&state, "Bad", "ftp://x", false, None).unwrap_err();
    assert_eq!(bad_url, "Invalid URL");

    let second = commands::apps::core_app_add(&state, "qBit", "http://x:8080", true, None).unwrap();
    let list = commands::apps::core_app_list(&state).unwrap();
    assert_eq!(list.apps.len(), 2);
    assert_eq!(list.apps[0].name, "Jellyfin");
    assert_eq!(list.apps[1].name, "qBit");

    let updated = commands::apps::core_app_update(
        &state,
        &added.app.id,
        Some("Jellyfin2".into()),
        Some("http://new:8096".into()),
        None,
        None,
    )
    .unwrap();
    assert_eq!(updated.app.name, "Jellyfin2");
    assert_eq!(updated.app.url, "http://new:8096");
    assert_eq!(updated.app.status, "unknown");

    let reordered = commands::apps::core_app_reorder(
        &state,
        &[second.app.id.clone(), added.app.id.clone()],
    )
    .unwrap();
    assert_eq!(reordered.apps[0].id, second.app.id);
    let bad_reorder = commands::apps::core_app_reorder(&state, &[second.app.id.clone()]).unwrap_err();
    assert!(bad_reorder.contains("do not match"), "got: {bad_reorder}");

    commands::apps::core_app_delete(&state, &added.app.id).unwrap();
    let list = commands::apps::core_app_list(&state).unwrap();
    assert_eq!(list.apps.len(), 1);
    assert_eq!(list.apps[0].order, 0);
    let missing = commands::apps::core_app_delete(&state, &added.app.id).unwrap_err();
    assert_eq!(missing, "App not found");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn app_add_validation_duplicate_url_and_order_append() {
    let (dir, state) = temp_state("add_validation");
    let first = commands::apps::core_app_add(&state, "  Jellyfin  ", "192.168.1.10:8096/", false, Some("  jellyfin  ".into()))
        .unwrap();
    assert_eq!(first.app.name, "Jellyfin");
    assert_eq!(first.app.url, "http://192.168.1.10:8096");
    assert_eq!(first.app.order, 0);
    assert_eq!(first.app.open_external, false);
    assert_eq!(first.app.status, "unknown");
    assert_eq!(first.app.last_checked_at, None);
    assert_eq!(first.app.metrics, None);

    // Duplicate name rejected case-insensitively, exact message per ipc.md.
    let dup = commands::apps::core_app_add(&state, "jElLyFiN", "http://x:1", false, None).unwrap_err();
    assert_eq!(dup, "An app named \"jElLyFiN\" already exists");

    // Empty/too-long names and invalid URLs rejected.
    assert!(commands::apps::core_app_add(&state, "   ", "http://x:1", false, None).is_err());
    let long = "a".repeat(65);
    assert!(commands::apps::core_app_add(&state, &long, "http://x:1", false, None).is_err());
    assert_eq!(
        commands::apps::core_app_add(&state, "Bad", "bukan url !!", false, None).unwrap_err(),
        "Invalid URL"
    );
    assert_eq!(
        commands::apps::core_app_add(&state, "Bad2", "ftp://x", false, None).unwrap_err(),
        "Invalid URL"
    );

    let second = commands::apps::core_app_add(&state, "qBit", "https://nas.local:8443/app/", true, Some("   ".into()))
        .unwrap();
    assert_eq!(second.app.url, "https://nas.local:8443/app/");
    assert_eq!(second.app.order, 1);
    assert_eq!(second.app.open_external, true);
    // Blank container stored as none.
    let stored = state.config.lock().unwrap();
    assert_eq!(stored.apps[1].container, None);
    assert_eq!(stored.apps[0].container.as_deref(), Some("jellyfin"));
    drop(stored);

    // Order append on next add and reorder mismatch.
    let third = commands::apps::core_app_add(&state, "Sonarr", "http://x:8989", false, None).unwrap();
    assert_eq!(third.app.order, 2);
    let mismatch =
        commands::apps::core_app_reorder(&state, &[third.app.id.clone(), second.app.id.clone()]).unwrap_err();
    assert!(mismatch.contains("do not match"), "got: {mismatch}");
    let extra = commands::apps::core_app_reorder(
        &state,
        &[third.app.id.clone(), second.app.id.clone(), first.app.id.clone(), first.app.id.clone()],
    )
    .unwrap_err();
    assert!(extra.contains("do not match"), "got: {extra}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn app_update_partial_and_url_change_resets_status_metrics() {
    let (dir, state) = temp_state("update_reset");
    let added = commands::apps::core_app_add(&state, "Jellyfin", "http://x:8096", false, None).unwrap();
    let id = added.app.id.clone();

    // Simulate a previous probe + metrics sample.
    {
        let mut cfg = state.config.lock().unwrap();
        let app = cfg.apps.iter_mut().find(|a| a.id.to_string() == id).unwrap();
        app.status = "up".into();
        app.last_checked_at = Some("2026-01-01T00:00:00Z".into());
        app.metrics = Some(homeserver_app_lib::store::Metrics {
            cpu_percent: Some(12.5),
            memory_bytes: Some(1024),
            sampled_at: "2026-01-01T00:00:00Z".into(),
        });
    }

    // Rename only: status + metrics kept.
    let renamed = commands::apps::core_app_update(&state, &id, Some("Jellyfin UI".into()), None, None, None).unwrap();
    assert_eq!(renamed.app.name, "Jellyfin UI");
    assert_eq!(renamed.app.status, "up");
    assert!(renamed.app.metrics.is_some());
    assert_eq!(renamed.app.url, "http://x:8096");

    // Same URL (after normalization): status kept.
    let same_url =
        commands::apps::core_app_update(&state, &id, None, Some("http://x:8096/".into()), None, None).unwrap();
    assert_eq!(same_url.app.status, "up");
    assert!(same_url.app.metrics.is_some());

    // Changed URL: status reset + metrics cleared, container cleared by blank string.
    let changed = commands::apps::core_app_update(
        &state,
        &id,
        None,
        Some("192.168.1.20:8096".into()),
        Some(true),
        Some("  ".into()),
    )
    .unwrap();
    assert_eq!(changed.app.url, "http://192.168.1.20:8096");
    assert_eq!(changed.app.status, "unknown");
    assert_eq!(changed.app.last_checked_at, None);
    assert_eq!(changed.app.metrics, None);
    assert_eq!(changed.app.open_external, true);
    assert_eq!(changed.app.name, "Jellyfin UI");

    // Duplicate rename rejected; invalid URL rejected; unknown id → "App not found".
    commands::apps::core_app_add(&state, "qBit", "http://x:1", false, None).unwrap();
    let dup = commands::apps::core_app_update(&state, &id, Some("qbit".into()), None, None, None).unwrap_err();
    assert_eq!(dup, "An app named \"qbit\" already exists");
    let bad = commands::apps::core_app_update(&state, &id, None, Some("bukan url !!".into()), None, None).unwrap_err();
    assert_eq!(bad, "Invalid URL");
    let missing = commands::apps::core_app_update(&state, &Uuid::new_v4().to_string(), None, None, None, None)
        .unwrap_err();
    assert_eq!(missing, "App not found");

    // Persisted after reload.
    let reloaded = Store::new(dir.join("config.json")).load().unwrap();
    assert_eq!(reloaded.apps[0].name, "Jellyfin UI");
    assert_eq!(reloaded.apps[0].url, "http://192.168.1.20:8096");
    assert_eq!(reloaded.apps[0].status, "unknown");
    assert_eq!(reloaded.apps[0].last_checked_at, None);
    assert_eq!(reloaded.apps[0].metrics, None);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn reorder_subset_rejected_and_order_persists_after_reload() {
    let (dir, state) = temp_state("reorder_reload");
    let a = commands::apps::core_app_add(&state, "A", "http://x:1", false, None).unwrap().app;
    let b = commands::apps::core_app_add(&state, "B", "http://x:2", false, None).unwrap().app;
    let c = commands::apps::core_app_add(&state, "C", "http://x:3", false, None).unwrap().app;

    let subset = commands::apps::core_app_reorder(&state, &[a.id.clone(), b.id.clone()]).unwrap_err();
    assert!(subset.contains("do not match"), "got: {subset}");

    let order1 = vec![c.id.clone(), a.id.clone(), b.id.clone()];
    let order2 = vec![b.id.clone(), c.id.clone(), a.id.clone()];
    commands::apps::core_app_reorder(&state, &order1).unwrap();
    let res = commands::apps::core_app_reorder(&state, &order2).unwrap();
    assert_eq!(
        res.apps.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(),
        vec![b.id.as_str(), c.id.as_str(), a.id.as_str()]
    );
    drop(state);

    let reloaded = Store::new(dir.join("config.json")).load().unwrap();
    let names: Vec<&str> = reloaded.apps.iter().map(|x| x.name.as_str()).collect();
    let orders: Vec<i32> = reloaded.apps.iter().map(|x| x.order).collect();
    assert_eq!(names, vec!["B", "C", "A"]);
    assert_eq!(orders, vec![0, 1, 2]);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn delete_middle_app_renormalizes_order_after_reload() {
    let (dir, state) = temp_state("delete_middle");
    let a = commands::apps::core_app_add(&state, "A", "http://x:1", false, None).unwrap().app;
    let b = commands::apps::core_app_add(&state, "B", "http://x:2", false, None).unwrap().app;
    let c = commands::apps::core_app_add(&state, "C", "http://x:3", false, None).unwrap().app;
    commands::apps::core_app_delete(&state, &b.id).unwrap();
    drop(state);

    let reloaded = Store::new(dir.join("config.json")).load().unwrap();
    let names: Vec<&str> = reloaded.apps.iter().map(|x| x.name.as_str()).collect();
    let orders: Vec<i32> = reloaded.apps.iter().map(|x| x.order).collect();
    assert_eq!(names, vec!["A", "C"]);
    assert_eq!(orders, vec![0, 1]);
    let _ = (a.id, c.id);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn settings_get_set_and_probe_metrics_stubs() {
    let (dir, state) = temp_state("misc");
    assert_eq!(commands::settings::core_settings_get(&state).unwrap().docker_host, None);
    commands::settings::core_settings_set(&state, Some("192.168.1.10:2375".into()), None, None, None).unwrap();
    assert_eq!(
        commands::settings::core_settings_get(&state).unwrap().docker_host.as_deref(),
        Some("http://192.168.1.10:2375")
    );
    assert!(commands::settings::core_settings_set(&state, Some("ftp://nope".into()), None, None, None).is_err());
    assert_eq!(commands::settings::core_settings_get(&state).unwrap().beszel_url, None);
    commands::settings::core_settings_set(&state, None, Some("https://beszel.lan:8080".into()), None, None).unwrap();
    assert_eq!(
        commands::settings::core_settings_get(&state).unwrap().beszel_url.as_deref(),
        Some("https://beszel.lan:8080")
    );
    assert!(commands::settings::core_settings_set(&state, None, Some("ftp://nope".into()), None, None).is_err());

    commands::apps::core_app_add(&state, "Jellyfin", "http://127.0.0.1:1", false, None).unwrap();
    let metrics = tauri::async_runtime::block_on(commands::misc::core_metrics_now(&state)).unwrap();
    assert_eq!(metrics.results.len(), 1);
    assert!(metrics.results[0].metrics.is_none());

    // probe_now is real now: unreachable URL → down, no embedBlocked in JSON.
    let probe = tauri::async_runtime::block_on(commands::misc::core_probe_now(&state)).unwrap();
    assert_eq!(probe.results.len(), 1);
    assert_eq!(probe.results[0].status, "down");
    assert!(probe.results[0].embed_blocked.is_none());
    let v = serde_json::to_value(&probe).unwrap();
    assert!(v["results"][0].get("embedBlocked").is_none());
    assert!(v["results"][0].get("lastCheckedAt").is_some());
    // In-memory cache updated.
    let list = commands::apps::core_app_list(&state).unwrap();
    assert_eq!(list.apps[0].status, "down");
    assert!(list.apps[0].last_checked_at.is_some());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn config_persists_across_store_reload() {
    let (dir, state) = temp_state("persist");
    let token = commands::auth_commands::core_auth_setup(&state, "password123")
        .unwrap()
        .session_token;
    commands::apps::core_app_add(&state, "Jellyfin", "http://x:8096", false, None).unwrap();
    drop(state);

    let store = Store::new(dir.join("config.json"));
    let cfg: AppConfig = store.load().unwrap();
    assert_eq!(cfg.apps.len(), 1);
    let auth = cfg.auth.unwrap();
    assert_eq!(auth.session_token.as_deref(), Some(token.as_str()));
    assert!(auth.session_expires_at.is_some());
    fs::remove_dir_all(dir).unwrap();
}
