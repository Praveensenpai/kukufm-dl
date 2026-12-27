//! Self-update command and 24-hour background release check via GitHub Releases.

use std::env;
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

mod json;
use json::{extract_assets, extract_json_bool, extract_json_string, extract_json_u64};

pub const REPO_SLUG: &str = "Praveensenpai/kukufm-dl";
pub const BIN_NAME: &str = "kukufm-dl";
pub const PREFERRED_ASSET: &str = "kukufm-dl-linux-amd64.tar.gz";
pub const NO_CHECK_ENV: &str = "KUKUFM_DL_NO_UPDATE_CHECK";
pub const UPDATE_CHECK_INTERVAL_SECS: u64 = 86_400;

const STATE_FILE_NAME: &str = ".update_state.json";
const API_TIMEOUT_SECS: &str = "8";
const DOWNLOAD_TIMEOUT_SECS: &str = "120";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdateState {
    pub last_checked_at: u64,
    pub ignored_forever: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub version: String,
    pub tag_name: String,
    pub download_url: String,
}

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let core = raw
        .trim()
        .trim_start_matches(['v', 'V'])
        .split(['-', '+'])
        .next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next()?.parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    match (parse_semver(current), parse_semver(candidate)) {
        (Some(cur), Some(cand)) => cand > cur,
        _ => false,
    }
}

pub fn update_state_path() -> PathBuf {
    let base = env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join(BIN_NAME).join(STATE_FILE_NAME)
}

pub fn load_update_state(path: &Path) -> UpdateState {
    let Ok(raw) = fs::read_to_string(path) else {
        return UpdateState::default();
    };
    UpdateState {
        last_checked_at: extract_json_u64(&raw, "last_checked_at").unwrap_or(0),
        ignored_forever: extract_json_bool(&raw, "ignored_forever").unwrap_or(false),
    }
}

pub fn save_update_state(path: &Path, state: &UpdateState) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create config dir failed: {e}"))?;
    }
    let body = format!(
        "{{\n  \"last_checked_at\": {},\n  \"ignored_forever\": {}\n}}\n",
        state.last_checked_at, state.ignored_forever
    );
    fs::write(path, body).map_err(|e| format!("write update state failed: {e}"))
}

pub fn should_check_for_update(state: &UpdateState, now: u64) -> bool {
    !state.ignored_forever
        && now.saturating_sub(state.last_checked_at) >= UPDATE_CHECK_INTERVAL_SECS
}

pub fn parse_release_json(raw: &str, os: &str, arch: &str) -> Result<ReleaseInfo, String> {
    let tag_name = extract_json_string(raw, "tag_name")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "GitHub release response missing tag_name".to_string())?;
    let version = tag_name.trim_start_matches(['v', 'V']).to_string();
    let assets = extract_assets(raw);
    let download_url = select_asset(&assets, os, arch).unwrap_or_else(|| {
        format!("https://github.com/{REPO_SLUG}/releases/download/{tag_name}/{PREFERRED_ASSET}")
    });
    Ok(ReleaseInfo {
        version,
        tag_name,
        download_url,
    })
}

fn select_asset(assets: &[(String, String)], os: &str, arch: &str) -> Option<String> {
    if !PREFERRED_ASSET.is_empty() {
        let exact = assets.iter().find(|(name, _)| name == PREFERRED_ASSET);
        if let Some((_, url)) = exact {
            return Some(url.clone());
        }
    }
    let os_tokens: &[&str] = match os {
        "linux" => &["linux"],
        "macos" => &["macos", "darwin", "apple"],
        _ => return None,
    };
    let arch_tokens: &[&str] = match arch {
        "x86_64" => &["x86_64", "amd64"],
        "aarch64" => &["aarch64", "arm64"],
        _ => return None,
    };
    assets.iter().find_map(|(name, url)| {
        let lower = name.to_ascii_lowercase();
        if lower.ends_with(".sha256")
            || lower.ends_with(".sig")
            || lower.ends_with(".asc")
            || lower.ends_with(".txt")
        {
            return None;
        }
        let has_os = os_tokens.iter().any(|t| lower.contains(t));
        let has_arch = arch_tokens.iter().any(|t| lower.contains(t));
        if has_os && has_arch {
            Some(url.clone())
        } else {
            None
        }
    })
}

pub fn fetch_latest_release() -> Result<ReleaseInfo, String> {
    let url = format!("https://api.github.com/repos/{REPO_SLUG}/releases/latest");
    let output = Command::new("curl")
        .args([
            "-fsSL",
            "--max-time",
            API_TIMEOUT_SECS,
            "-H",
            "Accept: application/vnd.github+json",
            "-A",
            &format!("{BIN_NAME}/{}", current_version()),
            &url,
        ])
        .output()
        .map_err(|e| format!("failed to run curl: {e}"))?;
    if !output.status.success() {
        return Err(format!("GitHub API request failed ({})", output.status));
    }
    let raw = String::from_utf8_lossy(&output.stdout);
    parse_release_json(&raw, env::consts::OS, env::consts::ARCH)
}

pub fn check_update_if_due() -> Option<ReleaseInfo> {
    let path = update_state_path();
    let mut state = load_update_state(&path);
    let now = unix_now();
    if !should_check_for_update(&state, now) {
        return None;
    }
    let release = fetch_latest_release().ok()?;
    state.last_checked_at = now;
    let _ = save_update_state(&path, &state);
    is_newer_version(current_version(), &release.version).then_some(release)
}

pub fn spawn_background_check() -> Option<Receiver<ReleaseInfo>> {
    if env::var_os(NO_CHECK_ENV).is_some() || !io::stderr().is_terminal() {
        return None;
    }
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        if let Some(release) = check_update_if_due() {
            let _ = tx.send(release);
        }
    });
    Some(rx)
}

pub fn report_if_ready(rx: Option<Receiver<ReleaseInfo>>) {
    let Some(receiver) = rx else {
        return;
    };
    let Ok(release) = receiver.try_recv() else {
        return;
    };
    eprintln!(
        "\nUpdate available: {BIN_NAME} v{} -> v{}. Run '{BIN_NAME} update' to install.",
        current_version(),
        release.version
    );
}

pub fn install_release_to(release: &ReleaseInfo, target_exe: &Path) -> Result<(), String> {
    let tmp_dir = env::temp_dir().join(format!("{BIN_NAME}_update_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(&tmp_dir).map_err(|e| format!("create temp dir failed: {e}"))?;
    let _guard = TempDirGuard(tmp_dir.clone());

    let is_tarball =
        release.download_url.ends_with(".tar.gz") || release.download_url.ends_with(".tgz");
    let dl_path = tmp_dir.join(if is_tarball {
        "release.tar.gz"
    } else {
        BIN_NAME
    });
    let status = Command::new("curl")
        .args([
            "-fsSL",
            "--max-time",
            DOWNLOAD_TIMEOUT_SECS,
            "-A",
            &format!("{BIN_NAME}/{}", current_version()),
            "-o",
        ])
        .arg(&dl_path)
        .arg(&release.download_url)
        .status()
        .map_err(|e| format!("failed to run curl: {e}"))?;
    if !status.success() {
        return Err(format!("download failed ({status})"));
    }

    let extracted = if is_tarball {
        extract_binary(&dl_path, &tmp_dir)?
    } else {
        dl_path
    };
    replace_executable(&extracted, target_exe)
}

fn extract_binary(archive: &Path, tmp_dir: &Path) -> Result<PathBuf, String> {
    let status = Command::new("tar")
        .args(["-xzf"])
        .arg(archive)
        .arg("-C")
        .arg(tmp_dir)
        .status()
        .map_err(|e| format!("failed to run tar: {e}"))?;
    if !status.success() {
        return Err(format!("tar exited with status {status}"));
    }
    find_binary(tmp_dir).ok_or_else(|| format!("archive does not contain '{BIN_NAME}' binary"))
}

fn find_binary(dir: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() && path.file_name().and_then(|n| n.to_str()) == Some(BIN_NAME) {
            return Some(path);
        }
        if path.is_dir() {
            subdirs.push(path);
        }
    }
    subdirs.into_iter().find_map(|d| find_binary(&d))
}

fn replace_executable(src_bin: &Path, target_exe: &Path) -> Result<(), String> {
    let parent = target_exe
        .parent()
        .ok_or_else(|| "target executable has no parent directory".to_string())?;
    fs::create_dir_all(parent).map_err(|e| format!("create bin dir failed: {e}"))?;
    let staged = parent.join(format!(".{BIN_NAME}.update.{}", std::process::id()));
    let data = fs::read(src_bin).map_err(|e| format!("read extracted binary failed: {e}"))?;
    {
        let mut file = fs::File::create(&staged).map_err(|e| format!("stage file failed: {e}"))?;
        file.write_all(&data)
            .map_err(|e| format!("write staged binary failed: {e}"))?;
        file.sync_all()
            .map_err(|e| format!("sync staged binary failed: {e}"))?;
    }
    set_executable(&staged)?;
    if let Err(err) = fs::rename(&staged, target_exe) {
        let _ = fs::remove_file(&staged);
        return Err(format!("replace {} failed: {err}", target_exe.display()));
    }
    Ok(())
}

#[cfg(unix)]
fn set_executable(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = fs::metadata(path)
        .map_err(|e| format!("stat staged binary failed: {e}"))?
        .permissions();
    perms.set_mode(0o755);
    fs::set_permissions(path, perms).map_err(|e| format!("chmod failed: {e}"))
}

#[cfg(not(unix))]
fn set_executable(_path: &Path) -> Result<(), String> {
    Ok(())
}

pub fn run_update_cli(auto_yes: bool) -> Result<(), String> {
    println!("Checking for {BIN_NAME} updates...");
    let release = fetch_latest_release()?;
    let current = current_version();
    if !is_newer_version(current, &release.version) {
        println!("{BIN_NAME} is already up to date (v{current}).");
        return Ok(());
    }
    if !auto_yes && !confirm_update(current, &release.version) {
        println!("Update cancelled.");
        return Ok(());
    }
    let exe = env::current_exe()
        .and_then(|p| p.canonicalize().or(Ok(p)))
        .map_err(|e| format!("locate current executable failed: {e}"))?;
    println!("Downloading {BIN_NAME} v{}...", release.version);
    install_release_to(&release, &exe)?;
    println!(
        "Updated {BIN_NAME} from v{current} to v{} ({})",
        release.version,
        exe.display()
    );
    Ok(())
}

fn confirm_update(current: &str, latest: &str) -> bool {
    print!("New update available (v{current} -> v{latest}). Update now? [y/N] ");
    let _ = io::stdout().flush();
    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        return false;
    }
    matches!(input.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(test)]
mod tests;
