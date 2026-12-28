use super::*;

#[test]
fn parses_and_compares_semver() {
    assert_eq!(parse_semver("0.1.2"), Some((0, 1, 2)));
    assert_eq!(parse_semver("v1.2.3-rc1"), Some((1, 2, 3)));
    assert_eq!(parse_semver("invalid"), None);
    assert!(is_newer_version("0.1.2", "v0.1.3"));
    assert!(is_newer_version("0.1.9", "0.2.0"));
    assert!(!is_newer_version("0.2.0", "0.2.0"));
    assert!(!is_newer_version("0.2.0", "0.1.9"));
}

#[test]
fn respects_24h_throttle_and_ignore_flag() {
    let now = 2_000_000;
    assert!(should_check_for_update(&UpdateState::default(), now));
    assert!(!should_check_for_update(
        &UpdateState {
            last_checked_at: now - UPDATE_CHECK_INTERVAL_SECS + 1,
            ignored_forever: false,
        },
        now
    ));
    assert!(should_check_for_update(
        &UpdateState {
            last_checked_at: now - UPDATE_CHECK_INTERVAL_SECS,
            ignored_forever: false,
        },
        now
    ));
    assert!(!should_check_for_update(
        &UpdateState {
            last_checked_at: 0,
            ignored_forever: true,
        },
        now
    ));
}

#[test]
fn parses_github_release_and_picks_platform_asset() {
    let json = r#"{
        "tag_name": "v0.2.0",
        "assets": [
            {"name": "kukufm-dl-linux-amd64.tar.gz.sha256", "browser_download_url": "https://example.invalid/sum"},
            {"name": "kukufm-dl-linux-amd64.tar.gz", "browser_download_url": "https://example.invalid/linux.tar.gz"}
        ]
    }"#;
    let info = parse_release_json(json, "linux", "x86_64").expect("release");
    assert_eq!(info.version, "0.2.0");
    assert_eq!(info.download_url, "https://example.invalid/linux.tar.gz");
}

#[test]
fn round_trips_update_state_file() {
    let dir = env::temp_dir().join(format!("{BIN_NAME}_state_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let path = dir.join(STATE_FILE_NAME);
    assert_eq!(load_update_state(&path), UpdateState::default());
    let state = UpdateState {
        last_checked_at: 1_700_000_999,
        ignored_forever: true,
    };
    save_update_state(&path, &state).expect("save");
    assert_eq!(load_update_state(&path), state);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn replaces_executable_atomically() {
    let dir = env::temp_dir().join(format!("{BIN_NAME}_bin_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    let src = dir.join("new");
    let dst = dir.join("old");
    fs::write(&src, b"new-bin").expect("write src");
    fs::write(&dst, b"old-bin").expect("write dst");
    replace_executable(&src, &dst).expect("replace");
    assert_eq!(fs::read(&dst).expect("read dst"), b"new-bin");
    let _ = fs::remove_dir_all(&dir);
}
