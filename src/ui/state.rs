use iced::widget::image;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

use crate::domain::config::CookieSource;
use crate::domain::models::{CookieMode, DownloadEvent, Episode, EpisodeStage, ShowInfo};
use crate::infra::self_update::ReleaseInfo;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Download,
    Cookies,
    Activity,
}

#[derive(Debug, Clone)]
pub struct EpisodeRow {
    pub episode: Episode,
    pub stage: EpisodeStage,
    pub progress: f32,
}

#[derive(Debug, Clone)]
pub struct FetchedShow {
    pub show: ShowInfo,
    pub episodes: Vec<Episode>,
    pub cover_bytes: Option<Vec<u8>>,
    pub cookie_count: usize,
}

#[derive(Debug, Clone)]
pub enum Message {
    SwitchView(View),
    UrlChanged(String),
    FromEpChanged(String),
    ToEpChanged(String),
    WorkersChanged(usize),
    CookieModeChanged(CookieMode),
    CookieValueChanged(String),
    BrowseCookieFile,
    CookieFilePicked(Option<PathBuf>),
    SaveCookiesFile,
    TestCookies,
    CookiesTested(Result<usize, String>),
    BrowseOutputDir,
    OutputDirPicked(Option<PathBuf>),
    OpenOutputDir,
    OutputDirOpened(Result<(), String>),
    FetchShow,
    ShowFetched(Result<FetchedShow, String>),
    StartDownload,
    StopDownload,
    Tick,
    ClearLogs,
    CopyLogs,
    UpdateChecked(Option<ReleaseInfo>),
    InstallUpdate,
    UpdateInstalled(Result<PathBuf, String>),
}

pub struct AppState {
    pub view: View,
    pub show_url: String,
    pub from_ep: String,
    pub to_ep: String,
    pub workers: usize,
    pub output_dir: PathBuf,
    pub cookie: CookieSource,
    pub cookie_status: String,
    pub cookie_count: Option<usize>,
    pub ffmpeg_ok: bool,
    pub show: Option<ShowInfo>,
    pub cover_handle: Option<image::Handle>,
    pub episodes: Vec<EpisodeRow>,
    pub fetching: bool,
    pub downloading: bool,
    pub error_banner: Option<String>,
    pub status_line: String,
    pub completed_count: usize,
    pub total_bytes: u64,
    pub last_elapsed: Option<f32>,
    pub logs: Vec<String>,
    pub available_update: Option<ReleaseInfo>,
    pub updating: bool,
    pub cancel_flag: Option<Arc<AtomicBool>>,
    pub event_rx: Option<Arc<Mutex<mpsc::UnboundedReceiver<DownloadEvent>>>>,
}

impl AppState {
    pub fn new(ffmpeg_ok: bool) -> Self {
        let output_dir = PathBuf::from("downloads");
        let cookie = CookieSource::local_default();
        let initial_log = if ffmpeg_ok {
            "Ready. ffmpeg detected on PATH.".to_string()
        } else {
            "Warning: ffmpeg not found on PATH. Install ffmpeg before downloading.".to_string()
        };
        Self {
            view: View::Download,
            show_url: String::new(),
            from_ep: "1".to_string(),
            to_ep: "0".to_string(),
            workers: 3,
            output_dir,
            cookie,
            cookie_status: "Not tested yet".to_string(),
            cookie_count: None,
            ffmpeg_ok,
            show: None,
            cover_handle: None,
            episodes: Vec::new(),
            fetching: false,
            downloading: false,
            error_banner: None,
            status_line: "Paste a KukuFM show URL to load episodes.".to_string(),
            completed_count: 0,
            total_bytes: 0,
            last_elapsed: None,
            logs: vec![initial_log],
            available_update: None,
            updating: false,
            cancel_flag: None,
            event_rx: None,
        }
    }

    pub fn push_log(&mut self, msg: impl Into<String>) {
        self.logs.push(msg.into());
        if self.logs.len() > 250 {
            let drain = self.logs.len() - 250;
            self.logs.drain(0..drain);
        }
    }

    pub fn set_error(&mut self, msg: impl Into<String>) {
        let text = msg.into();
        self.push_log(format!("ERROR: {text}"));
        self.error_banner = Some(text);
    }

    pub fn clear_error(&mut self) {
        self.error_banner = None;
    }

    pub fn has_episodes(&self) -> bool {
        !self.episodes.is_empty()
    }
}
