#[path = "../src/auth.rs"]
mod auth;
#[path = "../src/store.rs"]
mod store;
#[path = "../src/probe.rs"]
mod probe;

use probe::{
    classify_probe_response, decide_embed, normalize_url, parse_embed_headers, ProbeStatus,
};

#[test]
fn normalize_url_table() {
    let ok = [
        ("192.168.1.10:8096", "http://192.168.1.10:8096"),
        ("192.168.1.10:8096/", "http://192.168.1.10:8096"),
        ("jellyfin:8096", "http://jellyfin:8096"),
        ("jellyfin.local", "http://jellyfin.local"),
        ("100.64.12.34:8096", "http://100.64.12.34:8096"),
        ("100.101.102.103:32400/web/", "http://100.101.102.103:32400/web/"),
        ("http://x/y/", "http://x/y/"),
        ("http://x/y", "http://x/y"),
        ("http://x", "http://x"),
        ("http://x/", "http://x"),
        ("https://example.com", "https://example.com"),
        ("https://example.com/", "https://example.com"),
        ("https://example.com/app/", "https://example.com/app/"),
        ("  http://192.168.1.10:8096  ", "http://192.168.1.10:8096"),
    ];
    for (input, expected) in ok {
        assert_eq!(normalize_url(input).as_deref(), Ok(expected), "input: {input:?}");
    }

    let bad = ["", "   ", "bukan url", "ftp://192.168.1.10:21", "http://", "://x", "http://exa mple.com"];
    for input in bad {
        assert!(normalize_url(input).is_err(), "expected Err for {input:?}");
    }
}

const DASH: &str = "http://tauri.localhost";

#[test]
fn dashboard_origin_is_platform_aware() {
    if cfg!(target_os = "android") {
        assert_eq!(probe::dashboard_origin(), "tauri://localhost");
    } else {
        assert_eq!(probe::dashboard_origin(), DASH);
    }
}

#[test]
fn embed_headers_table() {
    let cases: &[(Option<&str>, Option<&str>, bool)] = &[
        // X-Frame-Options
        (Some("DENY"), None, true),
        (Some("SAMEORIGIN"), None, true),
        (Some("deny"), None, true),
        (Some("sameorigin"), None, true),
        (Some("  DENY "), None, true),
        (Some("ALLOWALL"), None, false),
        // CSP frame-ancestors
        (None, Some("frame-ancestors 'none'"), true),
        (None, Some("frame-ancestors 'self'"), true),
        (None, Some("frame-ancestors http://other.example"), true),
        (None, Some("frame-ancestors http://tauri.localhost"), false),
        (None, Some("frame-ancestors 'self' http://tauri.localhost"), false),
        (None, Some("frame-ancestors 'self' http://tauri.localhost/"), false),
        (None, Some("default-src 'self'; frame-ancestors http://tauri.localhost; script-src 'self'"), false),
        (None, Some("default-src 'self'; FRAME-ANCESTORS 'NONE'"), true),
        (None, Some("default-src 'self'"), false),
        (None, Some("script-src 'self'"), false),
        // both absent
        (None, None, false),
        // XFO wins over permissive CSP
        (Some("DENY"), Some("frame-ancestors http://tauri.localhost"), true),
        (Some("SAMEORIGIN"), Some("frame-ancestors *"), true),
    ];
    for (xfo, csp, expected) in cases {
        assert_eq!(
            parse_embed_headers(*xfo, *csp, DASH),
            *expected,
            "xfo={xfo:?} csp={csp:?}"
        );
    }
}

#[test]
fn decide_embed_table() {
    // (xfo, csp, origin, expected)
    let cases: &[(Option<&str>, Option<&str>, &str, bool)] = &[
        (Some("DENY"), None, DASH, true),
        (Some("SAMEORIGIN"), None, DASH, true),
        (Some("ALLOWALL"), None, DASH, false),
        (None, Some("frame-ancestors 'none'"), DASH, true),
        (None, Some("frame-ancestors 'self'"), DASH, true),
        (None, Some("frame-ancestors http://tauri.localhost"), DASH, false),
        (None, Some("frame-ancestors 'self' http://tauri.localhost"), DASH, false),
        (None, Some("frame-ancestors *"), DASH, true),
        (None, Some("frame-ancestors http://other.example"), DASH, true),
        (None, Some("default-src 'self'"), DASH, false),
        (None, None, DASH, false),
        (Some("DENY"), Some("frame-ancestors http://tauri.localhost"), DASH, true),
        // explicit origin argument is honored
        (None, Some("frame-ancestors http://other.example"), "http://other.example", false),
        (None, Some("frame-ancestors http://other.example"), "http://elsewhere.example", true),
    ];
    for (xfo, csp, origin, expected) in cases {
        assert_eq!(
            decide_embed(*xfo, *csp, origin),
            *expected,
            "xfo={xfo:?} csp={csp:?} origin={origin:?}"
        );
    }
}

#[test]
fn classify_probe_response_table() {
    let cases: &[(Option<u16>, Option<&str>, ProbeStatus)] = &[
        (Some(200), None, ProbeStatus::Up),
        (Some(204), None, ProbeStatus::Up),
        (Some(301), None, ProbeStatus::Up),
        (Some(302), None, ProbeStatus::Up),
        (Some(399), None, ProbeStatus::Up),
        (Some(400), None, ProbeStatus::Down),
        (Some(401), None, ProbeStatus::Down),
        (Some(404), None, ProbeStatus::Down),
        (Some(500), None, ProbeStatus::Down),
        (Some(503), None, ProbeStatus::Down),
        (None, None, ProbeStatus::Down),
        (None, Some("timeout"), ProbeStatus::Down),
        (None, Some("connection refused"), ProbeStatus::Down),
        (Some(200), Some("err wins"), ProbeStatus::Down),
    ];
    for (status, err, expected) in cases {
        assert_eq!(
            classify_probe_response(*status, *err),
            *expected,
            "status={status:?} err={err:?}"
        );
    }
    assert_eq!(ProbeStatus::Up.as_str(), "up");
    assert_eq!(ProbeStatus::Down.as_str(), "down");
}
