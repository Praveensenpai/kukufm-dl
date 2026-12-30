use anyhow::{bail, Context, Result};
use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const OWNER_MARKER: &str = ".kukufm-dl-owner";
const TEMP_DIR_PREFIX: &str = "kukufm-dl-";
const MAX_CREATE_ATTEMPTS: u32 = 32;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

pub fn make_dirs<P: AsRef<Path>>(path: P) -> Result<()> {
    fs::create_dir_all(path)?;
    Ok(())
}

/// Application-owned temporary directory for a single episode download.
/// Only removes explicitly registered regular files after verifying the owner marker.
pub struct OwnedTempDir {
    path: PathBuf,
    owner_token: String,
    owned_files: Mutex<HashSet<PathBuf>>,
}

impl OwnedTempDir {
    pub fn create(ep_index: usize) -> Result<Self> {
        Self::create_in(&std::env::temp_dir(), ep_index)
    }

    pub fn create_in(parent: &Path, ep_index: usize) -> Result<Self> {
        fs::create_dir_all(parent)?;
        let pid = std::process::id();
        for _ in 0..MAX_CREATE_ATTEMPTS {
            let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos());
            let dir_name = format!("{TEMP_DIR_PREFIX}{pid}-{nanos}-{seq}-ep{ep_index}");
            let candidate = parent.join(dir_name);
            match fs::create_dir(&candidate) {
                Ok(()) => {
                    let token = format!("{pid}:{nanos}:{seq}:{ep_index}");
                    return Self::write_marker(candidate, token);
                }
                Err(err) if err.kind() == ErrorKind::AlreadyExists => continue,
                Err(err) => {
                    return Err(err).with_context(|| {
                        format!("Failed to create temp directory in {}", parent.display())
                    });
                }
            }
        }
        bail!(
            "Failed to allocate unique temporary directory in {}",
            parent.display()
        );
    }

    fn write_marker(path: PathBuf, owner_token: String) -> Result<Self> {
        let marker_path = path.join(OWNER_MARKER);
        let result = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&marker_path)
            .and_then(|mut f| {
                f.write_all(owner_token.as_bytes())?;
                f.sync_all()
            });
        if let Err(err) = result {
            let _ = fs::remove_dir(&path);
            return Err(err)
                .with_context(|| format!("Failed to write owner marker in {}", path.display()));
        }
        Ok(Self {
            path,
            owner_token,
            owned_files: Mutex::new(HashSet::new()),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn register_file(&self, file_path: &Path) {
        if let Ok(mut files) = self.owned_files.lock() {
            files.insert(file_path.to_path_buf());
        }
    }

    fn verify_ownership(&self) -> bool {
        let Ok(dir_meta) = fs::symlink_metadata(&self.path) else {
            return false;
        };
        if !dir_meta.is_dir() || dir_meta.file_type().is_symlink() {
            return false;
        }
        let marker_path = self.path.join(OWNER_MARKER);
        let Ok(marker_meta) = fs::symlink_metadata(&marker_path) else {
            return false;
        };
        if !marker_meta.is_file() || marker_meta.file_type().is_symlink() {
            return false;
        }
        fs::read(&marker_path).is_ok_and(|bytes| bytes == self.owner_token.as_bytes())
    }

    pub fn cleanup(&self) {
        if !self.verify_ownership() {
            return;
        }
        let tracked: Vec<PathBuf> = self
            .owned_files
            .lock()
            .map(|mut set| set.drain().collect())
            .unwrap_or_default();
        for file_path in tracked {
            if file_path.parent() != Some(self.path.as_path()) {
                continue;
            }
            let is_regular = fs::symlink_metadata(&file_path)
                .is_ok_and(|m| m.is_file() && !m.file_type().is_symlink());
            if is_regular {
                let _ = fs::remove_file(&file_path);
            }
        }
        let marker_path = self.path.join(OWNER_MARKER);
        let _ = fs::remove_file(&marker_path);
        let _ = fs::remove_dir(&self.path);
    }
}

impl Drop for OwnedTempDir {
    fn drop(&mut self) {
        self.cleanup();
    }
}

pub fn human_readable_size(size: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if size >= GB {
        format!("{:.2} GB", size as f64 / GB as f64)
    } else if size >= MB {
        format!("{:.2} MB", size as f64 / MB as f64)
    } else if size >= KB {
        format!("{:.2} KB", size as f64 / KB as f64)
    } else {
        format!("{size} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_root(label: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("kukufm-utils-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("create test root");
        root
    }

    #[test]
    fn concurrent_same_episode_dirs_are_isolated_and_cleaned() {
        let root = test_root("concurrent");
        let a_path;
        let b_path;
        {
            let a = OwnedTempDir::create_in(&root, 7).expect("temp a");
            let b = OwnedTempDir::create_in(&root, 7).expect("temp b");
            assert_ne!(a.path(), b.path());
            let seg_a = a.path().join("00000.ts");
            let seg_b = b.path().join("00000.ts");
            a.register_file(&seg_a);
            b.register_file(&seg_b);
            fs::write(&seg_a, b"aaa").expect("write a");
            fs::write(&seg_b, b"bbb").expect("write b");
            a_path = a.path().to_path_buf();
            b_path = b.path().to_path_buf();
            drop(a);
            assert!(!a_path.exists());
            assert!(seg_b.exists());
        }
        assert!(!b_path.exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn altered_or_missing_marker_refuses_cleanup() {
        let root = test_root("marker");
        let dir = OwnedTempDir::create_in(&root, 1).expect("temp");
        let seg = dir.path().join("00000.ts");
        dir.register_file(&seg);
        fs::write(&seg, b"payload").expect("write seg");
        fs::write(dir.path().join(OWNER_MARKER), b"wrong-owner").expect("tamper marker");
        let path = dir.path().to_path_buf();
        drop(dir);
        assert!(seg.exists());
        assert!(path.exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn untracked_file_survives_cleanup() {
        let root = test_root("untracked");
        let dir = OwnedTempDir::create_in(&root, 2).expect("temp");
        let seg = dir.path().join("00000.ts");
        let foreign = dir.path().join("keep.txt");
        dir.register_file(&seg);
        fs::write(&seg, b"owned").expect("write seg");
        fs::write(&foreign, b"foreign").expect("write foreign");
        drop(dir);
        assert!(!seg.exists());
        assert!(foreign.exists());
        let _ = fs::remove_dir_all(&root);
    }
}
