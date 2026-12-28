use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default)]
pub struct ShowInfo {
    pub title: String,
    pub author: String,
    pub language: String,
    pub cover_url: String,
}

#[derive(Debug, Clone)]
pub struct Episode {
    pub show_title: String,
    pub title: String,
    pub index: usize,
    pub hls_url: String,
    pub cover_url: String,
    pub author: String,
}

impl Episode {
    pub fn output_filename(&self) -> String {
        let clean_show = self.show_title.replace('/', "-");
        let clean_title = self.title.replace('/', "-");
        format!("{clean_show} - {clean_title}.m4a")
    }

    pub fn output_path(&self, base_dir: &Path) -> PathBuf {
        base_dir.join(&self.show_title).join(self.output_filename())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CookieMode {
    LocalFile,
    RemoteUrl,
    InlineString,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EpisodeStage {
    Queued,
    Playlist,
    Downloading,
    Merging,
    Tagging,
    Done(u64),
    Failed(String),
    Cancelled,
}

impl EpisodeStage {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Queued => "QUEUED",
            Self::Playlist => "PLAYLIST",
            Self::Downloading => "FETCHING",
            Self::Merging => "MERGING",
            Self::Tagging => "TAGGING",
            Self::Done(_) => "DONE",
            Self::Failed(_) => "ERROR",
            Self::Cancelled => "STOPPED",
        }
    }
}

#[derive(Debug, Clone)]
pub enum DownloadEvent {
    EpisodeStage {
        index: usize,
        stage: EpisodeStage,
        progress: f32,
    },
    Log(String),
    Finished {
        completed: usize,
        total_bytes: u64,
        cancelled: bool,
        elapsed_secs: f32,
    },
}

#[derive(Debug, Deserialize)]
pub(crate) struct RawAuthor {
    pub name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct RawShow {
    pub title: Option<String>,
    pub author: Option<RawAuthor>,
    pub language: Option<String>,
    pub image: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct RawContent {
    pub hls_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct RawEpisode {
    pub index: Option<usize>,
    pub title: Option<String>,
    pub content: Option<RawContent>,
    pub image: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ApiResponse {
    pub show: Option<RawShow>,
    pub episodes: Option<Vec<RawEpisode>>,
}
