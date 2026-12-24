use std::{fs, path::PathBuf};

use homeserver_app_lib::store::{App, AppConfig, Store};
use uuid::Uuid;

fn temp_store(tag: &str) -> (PathBuf, Store) {
    let dir = std::env::temp_dir().join(format!("store_test_{}_{}", tag, Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.json");
    (dir, Store::new(path))
}

fn sample_app(name: &str, order: i32) -> App {
    App {
        id: Uuid::new_v4(),
        name: name.to_string(),
        url: "http://192.168.1.10:8096".into(),
        container: Some("jellyfin".into()),
        open_external: true,
        order,
        status: "up".into(),
        last_checked_at: Some("2026-12-23T10:15:30Z".into()),
        metrics: Some(homeserver_app_lib::store::Metrics {
            cpu_percent: Some(4.2),
            memory_bytes: Some(412875776),
            sampled_at: "2026-12-23T10:15:30Z".into(),
        }),
    }
}

#[test]
fn roundtrip_preserves_all_fields() {
    let (dir, store) = temp_store("roundtrip");
    let mut cfg = AppConfig::default();
    let app = sample_app("Jellyfin", 0);
    cfg.apps.push(app.clone());
    cfg.docker_host = Some("http://192.168.1.10:2375".into());
    cfg.beszel_url = Some("https://beszel.lan:8080".into());
    cfg.auth = Some(homeserver_app_lib::store::AuthConfig {
        password_hash: "$argon2id$v=19$m=19456,t=2,p=1$salt$hash".into(),
        session_token: Some("a3f9c2e81b7d4f6a9e0c5b8d2f1a4c7e".into()),
        session_expires_at: Some("2027-01-22T10:15:30Z".into()),
    });
    store.save(&cfg).unwrap();
    let loaded = store.load().unwrap();
    assert_eq!(loaded, cfg);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn missing_file_gives_fresh_doc() {
    let (dir, store) = temp_store("missing");
    let cfg = store.load().unwrap();
    assert_eq!(cfg.version, 1);
    assert!(cfg.apps.is_empty());
    assert!(cfg.auth.is_none());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn atomic_write_no_tmp_left_behind() {
    let (dir, store) = temp_store("atomic");
    store.save(&AppConfig::default()).unwrap();
    let entries: Vec<_> = fs::read_dir(&dir).unwrap().collect();
    assert_eq!(entries.len(), 1, "only config.json should exist");
    assert!(store.path.exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn corrupt_file_backed_up_and_fresh() {
    let (dir, store) = temp_store("corrupt");
    fs::create_dir_all(&dir).unwrap();
    fs::write(&store.path, "{ not json !!!").unwrap();
    let cfg = store.load().unwrap();
    assert!(cfg.apps.is_empty());
    let backups: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.unwrap().file_name().into_string().ok())
        .filter(|n| n.contains(".corrupt-") && n.ends_with(".json"))
        .collect();
    assert_eq!(backups.len(), 1, "one backup created: {backups:?}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn duplicate_name_dropped_at_load() {
    let (dir, store) = temp_store("dupname");
    let id = Uuid::new_v4();
    let doc = serde_json::json!({
        "version": 1,
        "dockerHost": null,
        "apps": [
            {"id": id, "name": "Jellyfin", "url": "http://x:1", "openExternal": false, "order": 0},
            {"id": Uuid::new_v4(), "name": "jellyfin", "url": "http://x:2", "openExternal": false, "order": 1}
        ],
        "auth": null
    });
    fs::write(&store.path, doc.to_string()).unwrap();
    let cfg = store.load().unwrap();
    assert_eq!(cfg.apps.len(), 1);
    assert_eq!(cfg.apps[0].order, 0);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn non_continuous_order_normalized_at_load() {
    let (dir, store) = temp_store("order");
    let doc = serde_json::json!({
        "version": 1,
        "apps": [
            {"id": Uuid::new_v4(), "name": "A", "url": "http://x:1", "openExternal": false, "order": 7},
            {"id": Uuid::new_v4(), "name": "B", "url": "http://x:2", "openExternal": false, "order": 3}
        ]
    });
    fs::write(&store.path, doc.to_string()).unwrap();
    let cfg = store.load().unwrap();
    let orders: Vec<i32> = cfg.apps.iter().map(|a| a.order).collect();
    assert_eq!(orders, vec![0, 1]);
    // B had order 3 < A's 7, so B comes first
    assert_eq!(cfg.apps[0].name, "B");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn reorder_with_wrong_id_set_errors() {
    let (dir, store) = temp_store("reorder_bad");
    let mut cfg = AppConfig::default();
    let a = sample_app("A", 0);
    let b = sample_app("B", 1);
    cfg.apps.push(a.clone());
    cfg.apps.push(b.clone());
    store.reorder(&mut cfg, &[a.id]).unwrap_err();
    let right = store.reorder(&mut cfg, &[b.id, a.id]);
    assert!(right.is_ok());
    let orders: Vec<i32> = cfg.apps.iter().map(|x| x.order).collect();
    assert_eq!(orders, vec![0, 1]);
    assert_eq!(cfg.apps[0].id, b.id);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn update_url_resets_status_and_metrics() {
    let (dir, store) = temp_store("update_url");
    let mut cfg = AppConfig::default();
    let mut app = sample_app("A", 0);
    app.status = "up".into();
    cfg.apps.push(app.clone());
    let updated = store
        .update_app(&mut cfg, app.id, None, Some("https://newhost:8080".into()), None, None)
        .unwrap();
    assert_eq!(updated.status, "unknown");
    assert!(updated.metrics.is_none());
    assert_eq!(updated.url, "https://newhost:8080");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn update_same_url_keeps_status() {
    let (dir, store) = temp_store("update_same_url");
    let mut cfg = AppConfig::default();
    let mut app = sample_app("A", 0);
    app.status = "up".into();
    cfg.apps.push(app.clone());
    let updated = store
        .update_app(&mut cfg, app.id, None, Some("http://192.168.1.10:8096".into()), None, None)
        .unwrap();
    assert_eq!(updated.status, "up");
    assert!(updated.metrics.is_some());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn delete_renormalizes_order() {
    let (dir, store) = temp_store("delete");
    let mut cfg = AppConfig::default();
    let a = sample_app("A", 0);
    let b = sample_app("B", 1);
    let c = sample_app("C", 2);
    cfg.apps.push(a.clone());
    cfg.apps.push(b.clone());
    cfg.apps.push(c.clone());
    store.delete_app(&mut cfg, b.id).unwrap();
    let orders: Vec<i32> = cfg.apps.iter().map(|x| x.order).collect();
    assert_eq!(orders, vec![0, 1]);
    let names: Vec<&str> = cfg.apps.iter().map(|x| x.name.as_str()).collect();
    assert_eq!(names, vec!["A", "C"]);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn add_app_rejects_duplicate_name() {
    let (dir, store) = temp_store("add_dup");
    let mut cfg = AppConfig::default();
    store.add_app(&mut cfg, "Jellyfin", "http://x:1", None, false).unwrap();
    let err = store.add_app(&mut cfg, "jellyfin", "http://x:2", None, false).unwrap_err();
    assert!(err.contains("already exists"), "got: {err}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn set_settings_validates_docker_host() {
    let (dir, store) = temp_store("settings");
    let mut cfg = AppConfig::default();
    store.set_settings(&mut cfg, Some("192.168.1.10:2375".into()), None, None, None).unwrap();
    assert_eq!(cfg.docker_host.as_deref(), Some("http://192.168.1.10:2375"));
    store.set_settings(&mut cfg, Some("ftp://nope".into()), None, None, None).unwrap_err();
    store.set_settings(&mut cfg, None, Some("https://beszel.lan:8080".into()), None, None).unwrap();
    assert_eq!(cfg.beszel_url.as_deref(), Some("https://beszel.lan:8080"));
    store.set_settings(&mut cfg, None, Some("ftp://nope".into()), None, None).unwrap_err();
    store.set_settings(&mut cfg, None, None, None, None).unwrap();
    assert!(cfg.docker_host.is_none());
    assert!(cfg.beszel_url.is_none());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn unsupported_version_rejected() {
    let (dir, store) = temp_store("version");
    fs::write(&store.path, r#"{"version": 2, "apps": []}"#).unwrap();
    let err = store.load().unwrap_err();
    assert!(err.contains("version"), "got: {err}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn reorder_persists_across_reload_and_rejects_bad_sets() {
    let (dir, store) = temp_store("reorder_persist");
    let mut cfg = AppConfig::default();
    let a = sample_app("A", 0);
    let b = sample_app("B", 1);
    let c = sample_app("C", 2);
    cfg.apps.push(a.clone());
    cfg.apps.push(b.clone());
    cfg.apps.push(c.clone());
    store.save(&cfg).unwrap();

    // Subset, duplicate, and unknown ids all rejected.
    store.reorder(&mut cfg, &[a.id, b.id]).unwrap_err();
    store.reorder(&mut cfg, &[a.id, a.id, b.id]).unwrap_err();
    store.reorder(&mut cfg, &[a.id, b.id, c.id, Uuid::new_v4()]).unwrap_err();

    store.reorder(&mut cfg, &[c.id, a.id, b.id]).unwrap();
    store.reorder(&mut cfg, &[b.id, c.id, a.id]).unwrap();
    let loaded = store.load().unwrap();
    let names: Vec<&str> = loaded.apps.iter().map(|x| x.name.as_str()).collect();
    let orders: Vec<i32> = loaded.apps.iter().map(|x| x.order).collect();
    assert_eq!(names, vec!["B", "C", "A"]);
    assert_eq!(orders, vec![0, 1, 2]);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn delete_middle_persists_renormalized_order() {
    let (dir, store) = temp_store("delete_persist");
    let mut cfg = AppConfig::default();
    let a = sample_app("A", 0);
    let b = sample_app("B", 1);
    let c = sample_app("C", 2);
    cfg.apps.push(a.clone());
    cfg.apps.push(b.clone());
    cfg.apps.push(c.clone());
    store.save(&cfg).unwrap();
    store.delete_app(&mut cfg, b.id).unwrap();
    let loaded = store.load().unwrap();
    let names: Vec<&str> = loaded.apps.iter().map(|x| x.name.as_str()).collect();
    let orders: Vec<i32> = loaded.apps.iter().map(|x| x.order).collect();
    assert_eq!(names, vec!["A", "C"]);
    assert_eq!(orders, vec![0, 1]);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn save_sorted_by_order() {
    let (dir, store) = temp_store("save_sorted");
    let mut cfg = AppConfig::default();
    let mut a = sample_app("A", 5);
    a.id = Uuid::new_v4();
    let mut b = sample_app("B", 1);
    b.id = Uuid::new_v4();
    cfg.apps.push(a);
    cfg.apps.push(b);
    store.save(&cfg).unwrap();
    let raw = fs::read_to_string(&store.path).unwrap();
    let v: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(v["apps"][0]["name"], "B");
    fs::remove_dir_all(dir).unwrap();
}
