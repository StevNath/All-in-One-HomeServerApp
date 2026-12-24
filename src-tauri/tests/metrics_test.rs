//! Pure metrics helpers: port parsing, container matching, Docker CPU%/memory formula.
//! Network-dependent parts (bollard/list_containers/stats fetch) are untested here.

use homeserver_app_lib::metrics::{
    compute_cpu_percent, container_matches, metrics_from_stats, parse_port,
};
use bollard::container::Stats as DockerStats;

#[test]
fn parse_port_reads_url_port() {
    assert_eq!(parse_port("http://192.168.1.10:8096"), Some(8096));
    assert_eq!(parse_port("https://host:8443/app"), Some(8443));
    assert_eq!(parse_port("http://host"), Some(80));
    assert_eq!(parse_port("https://host"), Some(443));
    assert_eq!(parse_port("not a url"), None);
}

#[test]
fn container_matches_name_takes_priority() {
    let names = vec!["/jellyfin".to_string()];
    assert!(container_matches(Some("jellyfin"), Some(9999), &names, &[9999]));
    // Name given but missing: port fallback must NOT rescue it (explicit name wins).
    assert!(!container_matches(Some("plex"), Some(8096), &names, &[8096]));
    assert!(container_matches(Some("/jellyfin"), None, &names, &[]));
    assert!(!container_matches(Some("Jellyfin"), None, &names, &[]));
    assert!(!container_matches(Some("jelly"), None, &names, &[]));
}

#[test]
fn container_matches_port_fallback() {
    let names = vec!["/web".to_string()];
    assert!(container_matches(None, Some(8096), &names, &[8096, 443]));
    assert!(!container_matches(None, Some(8096), &names, &[8080]));
    assert!(!container_matches(None, None, &names, &[8096]));
    // Blank container = unset, so port fallback applies.
    assert!(container_matches(Some("  "), Some(8096), &names, &[8096]));
    assert!(!container_matches(None, Some(8096), &[], &[]));
}

#[test]
fn compute_cpu_percent_standard_formula() {
    // 0.5s CPU over 10s system, 1 CPU -> 5%.
    assert_eq!(compute_cpu_percent(600_000_000.0, 100_000_000.0, 20_000_000_000.0, 10_000_000_000.0), Some(5.0));
    // Zero system delta -> None.
    assert_eq!(compute_cpu_percent(600.0, 100.0, 1_000.0, 1_000.0), None);
    // Counters reset backwards -> None.
    assert_eq!(compute_cpu_percent(100.0, 600.0, 2_000.0, 1_000.0), None);
    // Idle.
    assert_eq!(compute_cpu_percent(100.0, 100.0, 2_000.0, 1_000.0), Some(0.0));
}

#[test]
fn metrics_from_stats_parses_docker_json() {
    let raw = r#"{
        "read": "2026-01-01T00:00:00Z",
        "preread": "2026-01-01T00:00:00Z",
        "num_procs": 1,
        "pids_stats": {"current": 1},
        "memory_stats": {"usage": 104857600, "limit": 2147483648},
        "blkio_stats": {},
        "cpu_stats": {
            "cpu_usage": {"total_usage": 600000000, "usage_in_usermode": 0, "usage_in_kernelmode": 0},
            "system_cpu_usage": 20000000000,
            "online_cpus": 4,
            "throttling_data": {"periods": 0, "throttled_periods": 0, "throttled_time": 0}
        },
        "precpu_stats": {
            "cpu_usage": {"total_usage": 100000000, "usage_in_usermode": 0, "usage_in_kernelmode": 0},
            "system_cpu_usage": 10000000000,
            "online_cpus": 4,
            "throttling_data": {"periods": 0, "throttled_periods": 0, "throttled_time": 0}
        },
        "storage_stats": {},
        "name": "/jellyfin",
        "id": "abc123"
    }"#;
    let stats: DockerStats = serde_json::from_str(raw).expect("stats json shape");
    let (cpu, mem) = metrics_from_stats(&stats);
    // Per-core 5% * 4 online CPUs = 20%.
    assert_eq!(cpu, Some(20.0));
    assert_eq!(mem, Some(104_857_600));
}
