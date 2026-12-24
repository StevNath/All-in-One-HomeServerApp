#[path = "../src/auth.rs"]
mod auth;

#[test]
fn setup_hash_then_verify_ok() {
    let phc = auth::setup("correct horse battery").unwrap();
    assert!(auth::verify_password("correct horse battery", &phc));
}

#[test]
fn verify_wrong_password_fails() {
    let phc = auth::setup("correct horse battery").unwrap();
    assert!(!auth::verify_password("wrong password", &phc));
    assert!(!auth::verify_password("", &phc));
}

#[test]
fn verify_malformed_hash_fails() {
    assert!(!auth::verify_password("x", "not-a-phc-string"));
    assert!(!auth::verify_password("x", ""));
}

#[test]
fn setup_rejects_short_password() {
    assert!(auth::setup("short").is_err());
    assert!(auth::setup("1234567").is_err());
    assert!(auth::setup("12345678").is_ok());
}

#[test]
fn phc_string_format_is_argon2id() {
    let phc = auth::setup("correct horse battery").unwrap();
    assert!(phc.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"), "got: {phc}");
    let parts: Vec<&str> = phc.split('$').collect();
    // ["", "argon2id", "v=19", params, salt, hash]
    assert_eq!(parts.len(), 6, "got: {phc}");
    assert!(!parts[4].is_empty() && !parts[5].is_empty());
}

#[test]
fn salt_differs_per_setup() {
    let a = auth::setup("correct horse battery").unwrap();
    let b = auth::setup("correct horse battery").unwrap();
    assert_ne!(a, b);
    assert!(auth::verify_password("correct horse battery", &a));
    assert!(auth::verify_password("correct horse battery", &b));
}

#[test]
fn session_token_is_hex_64() {
    let t = auth::generate_session_token().unwrap();
    assert_eq!(t.len(), 64);
    assert!(t.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
}

#[test]
fn session_token_unique_per_call() {
    let a = auth::generate_session_token().unwrap();
    let b = auth::generate_session_token().unwrap();
    let c = auth::generate_session_token().unwrap();
    assert_ne!(a, b);
    assert_ne!(b, c);
    assert_ne!(a, c);
}

#[test]
fn session_expiry_is_30_days() {
    let now = 1_700_000_000;
    assert_eq!(auth::session_expires_at(now), now + 30 * 24 * 60 * 60);
}

#[test]
fn expired_session_is_invalid() {
    let now = 1_700_000_000;
    let exp = auth::session_expires_at(now);
    assert!(!auth::is_session_valid("tok", Some("tok"), Some(exp), exp));
    assert!(!auth::is_session_valid("tok", Some("tok"), Some(exp), exp + 1));
    assert!(!auth::is_session_valid("tok", Some("tok"), Some(now - 10), now));
}

#[test]
fn future_expiry_session_is_valid() {
    let now = 1_700_000_000;
    let exp = auth::session_expires_at(now);
    assert!(auth::is_session_valid("tok", Some("tok"), Some(exp), now + 1));
    assert!(auth::is_session_valid("tok", Some("tok"), Some(exp), exp - 1));
}

#[test]
fn session_mismatch_or_missing_is_invalid() {
    let now = 1_700_000_000;
    let exp = auth::session_expires_at(now);
    assert!(!auth::is_session_valid("other", Some("tok"), Some(exp), now));
    assert!(!auth::is_session_valid("tok", None, Some(exp), now));
    assert!(!auth::is_session_valid("tok", Some("tok"), None, now));
    assert!(!auth::is_session_valid("", Some(""), Some(exp), now));
}

#[test]
fn timestamp_format_parse_roundtrip() {
    for ts in [0, 1_700_000_000, 1_767_225_599, 1_798_761_600, 4_102_444_800] {
        let s = auth::format_timestamp(ts);
        assert_eq!(auth::parse_timestamp(&s), Some(ts), "ts={ts} s={s}");
    }
    assert_eq!(auth::format_timestamp(1_700_000_000), "2023-11-14T22:13:20Z");
    assert_eq!(auth::parse_timestamp("2023-11-14T22:13:20+00:00"), Some(1_700_000_000));
    assert_eq!(auth::parse_timestamp("2023-11-14T22:13:20Z"), Some(1_700_000_000));
    assert_eq!(auth::parse_timestamp("not a timestamp"), None);
    assert_eq!(auth::parse_timestamp("2023-13-14T22:13:20Z"), None);
    assert_eq!(auth::parse_timestamp("2023-11-14T22:13:20"), None);
}
