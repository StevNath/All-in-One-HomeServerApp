use std::fs;

use serde_json::Value;

fn load_conf() -> Value {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let path = format!("{manifest}/tauri.conf.json");
    serde_json::from_str(&fs::read_to_string(path).expect("read tauri.conf.json"))
        .expect("parse tauri.conf.json")
}

#[test]
fn product_name_matches() {
    assert_eq!(
        load_conf()["productName"].as_str().unwrap(),
        "HomeServerApp"
    );
}

#[test]
fn csp_present_and_strict() {
    let conf = load_conf();
    let csp = conf["app"]["security"]["csp"].as_str().expect("csp set");
    assert!(csp.contains("default-src 'self'"));
    assert!(csp.contains("script-src 'self'"));
    // frame-src is scoped to remote web apps only (iframe embed on mobile, research R2)
    assert!(csp.contains("frame-src http://*:* https://*:*"));
    assert!(!csp.contains("frame-src *"));
}

#[test]
fn window_config() {
    let win = &load_conf()["app"]["windows"][0];
    assert_eq!(win["title"].as_str().unwrap(), "HomeServer App");
    assert_eq!(win["width"].as_u64().unwrap(), 1200);
    assert_eq!(win["height"].as_u64().unwrap(), 800);
    assert_eq!(win["minWidth"].as_u64().unwrap(), 900);
    assert_eq!(win["minHeight"].as_u64().unwrap(), 600);
}

#[test]
fn capability_minimal() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let caps = fs::read_to_string(format!("{manifest}/capabilities/default.json"))
        .expect("read capabilities");
    let caps: Value = serde_json::from_str(&caps).expect("parse capabilities");
    let perms = caps["permissions"].as_array().unwrap();
    let strs: Vec<&str> = perms.iter().map(|p| p.as_str().unwrap()).collect();
    assert!(strs.contains(&"core:default"));
    assert!(strs.contains(&"opener:allow-open-url"));
    assert_eq!(strs.len(), 2, "no extra permissions beyond core + opener");
    assert!(!caps.to_string().contains("http:"), "no http capability");
    assert!(!caps.to_string().contains("fs:"), "no fs capability");
}
