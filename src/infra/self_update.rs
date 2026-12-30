//! Self-update adapter backed by the shared `koushin` crate.

use std::path::PathBuf;

pub use koushin::ReleaseInfo;

const UPDATE: koushin::UpdateConfig = koushin::UpdateConfig::new(
    "Praveensenpai/kukufm-dl",
    "kukufm-dl",
    env!("CARGO_PKG_VERSION"),
    "KUKUFM_DL_NO_UPDATE_CHECK",
)
.with_preferred_asset(koushin::PreferredAsset::linux_x86_64(
    "kukufm-dl-linux-amd64.tar.gz",
));

pub fn current_version() -> &'static str {
    UPDATE.current_version
}

pub fn check_update_if_due() -> Option<ReleaseInfo> {
    koushin::check_update_if_due(&UPDATE)
}

pub fn install_current_exe(release: &ReleaseInfo) -> Result<PathBuf, String> {
    koushin::install_current_exe(&UPDATE, release).map_err(|e| e.to_string())
}
