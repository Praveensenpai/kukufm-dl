use iced::widget::image;
use iced::Task;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

use crate::domain::config::{validate_range, validate_show_url, CookieSource};
use crate::domain::models::{DownloadEvent, Episode, EpisodeStage};
use crate::infra::client::{validate_cookie_source, HttpClientPair};
use crate::infra::downloader::{run_download_job, DownloadJob};
use crate::infra::kukufm::KuKuClient;
use crate::infra::self_update::install_current_exe;
use crate::infra::utils::human_readable_size;
use crate::ui::state::{AppState, EpisodeRow, FetchedShow, Message};

pub fn pick_cookie_file() -> Task<Message> {
    Task::perform(
        async {
            rfd::AsyncFileDialog::new()
                .add_filter("Cookie text", &["txt"])
                .pick_file()
                .await
                .map(|h| h.path().to_path_buf())
        },
        Message::CookieFilePicked,
    )
}

pub fn pick_output_dir() -> Task<Message> {
    Task::perform(
        async {
            rfd::AsyncFileDialog::new()
                .pick_folder()
                .await
                .map(|h| h.path().to_path_buf())
        },
        Message::OutputDirPicked,
    )
}

pub fn save_inline_cookies(state: &mut AppState) -> Task<Message> {
    let content = state.cookie.value.trim().to_string();
    if content.is_empty() {
        state.set_error("Cookie value is empty");
        return Task::none();
    }
    match fs::write("cookies.txt", &content) {
        Ok(()) => {
            state.clear_error();
            state.cookie_status = "Saved to cookies.txt".to_string();
            state.push_log("Saved cookies to cookies.txt");
        }
        Err(e) => state.set_error(format!("Failed to save cookies.txt: {e}")),
    }
    Task::none()
}

pub fn start_cookie_test(state: &mut AppState) -> Task<Message> {
    state.clear_error();
    state.cookie_status = "Checking cookies...".to_string();
    let src = state.cookie.clone();
    Task::perform(
        async move {
            validate_cookie_source(&src)
                .await
                .map_err(|e| format!("{e:#}"))
        },
        Message::CookiesTested,
    )
}

pub fn apply_cookie_test(state: &mut AppState, res: Result<usize, String>) -> Task<Message> {
    match res {
        Ok(count) => {
            state.cookie_count = Some(count);
            state.cookie_status = if count > 0 {
                format!("{count} cookie pairs parsed")
            } else {
                "No valid key=value cookies found".to_string()
            };
            state.push_log(state.cookie_status.clone());
        }
        Err(err) => {
            state.cookie_count = None;
            state.cookie_status = "Cookie check failed".to_string();
            state.set_error(err);
        }
    }
    Task::none()
}

pub fn open_output_dir(state: &mut AppState) -> Task<Message> {
    let dir = state.output_dir.clone();
    Task::perform(
        async move {
            tokio::task::spawn_blocking(move || {
                fs::create_dir_all(&dir)
                    .map_err(|e| format!("Could not create output folder: {e}"))?;
                open::that_detached(&dir).map_err(|e| format!("Could not open folder: {e}"))
            })
            .await
            .map_err(|e| format!("Open folder task failed: {e}"))?
        },
        Message::OutputDirOpened,
    )
}

pub fn start_fetch_show(state: &mut AppState) -> Task<Message> {
    if state.fetching || state.downloading {
        return Task::none();
    }
    if let Err(e) = validate_show_url(&state.show_url) {
        state.set_error(e.to_string());
        return Task::none();
    }
    let (from_ep, to_ep) = match validate_range(&state.from_ep, &state.to_ep) {
        Ok(r) => r,
        Err(e) => {
            state.set_error(e.to_string());
            return Task::none();
        }
    };
    state.clear_error();
    state.fetching = true;
    state.status_line = "Fetching show metadata and episodes...".to_string();
    let url = state.show_url.trim().to_string();
    let cookie = state.cookie.clone();
    state.push_log(format!("Fetching {url} (ep {from_ep}..{to_ep})"));
    Task::perform(
        async move { fetch_show_task(url, (from_ep, to_ep), cookie).await },
        Message::ShowFetched,
    )
}

async fn fetch_show_task(
    url: String,
    range: (usize, usize),
    cookie: CookieSource,
) -> Result<FetchedShow, String> {
    let clients = HttpClientPair::new(&cookie)
        .await
        .map_err(|e| format!("{e:#}"))?;
    let cookie_count = clients.cookie_count;
    let slug = KuKuClient::parse_show_slug(&url).map_err(|e| format!("{e:#}"))?;
    let kuku = KuKuClient::new(clients.authenticated);
    let (show, episodes) = kuku
        .fetch_episodes(&slug, range.0, range.1)
        .await
        .map_err(|e| format!("{e:#}"))?;
    let cover_bytes = fetch_cover_bytes(&clients.downloader, &show.cover_url).await;
    Ok(FetchedShow {
        show,
        episodes,
        cover_bytes,
        cookie_count,
    })
}

async fn fetch_cover_bytes(downloader: &reqwest::Client, url: &str) -> Option<Vec<u8>> {
    if url.trim().is_empty() {
        return None;
    }
    let resp = downloader.get(url).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    resp.bytes().await.ok().map(|b| b.to_vec())
}

pub fn apply_show_fetched(state: &mut AppState, res: Result<FetchedShow, String>) -> Task<Message> {
    state.fetching = false;
    match res {
        Ok(fetched) => load_fetched_show(state, fetched),
        Err(err) => {
            state.status_line = "Fetch failed.".to_string();
            state.set_error(err);
        }
    }
    Task::none()
}

fn load_fetched_show(state: &mut AppState, fetched: FetchedShow) {
    let count = fetched.episodes.len();
    state.cookie_count = Some(fetched.cookie_count);
    state.cookie_status = if fetched.cookie_count > 0 {
        format!("{} cookie pairs loaded", fetched.cookie_count)
    } else {
        "No cookies loaded".to_string()
    };
    state.status_line = format!("Loaded {count} episodes from \"{}\"", fetched.show.title);
    state.push_log(state.status_line.clone());
    state.cover_handle = fetched.cover_bytes.map(image::Handle::from_bytes);
    state.show = Some(fetched.show);
    state.episodes = fetched
        .episodes
        .into_iter()
        .map(|episode| EpisodeRow {
            episode,
            stage: EpisodeStage::Queued,
            progress: 0.0,
        })
        .collect();
    state.completed_count = 0;
    state.total_bytes = 0;
    state.last_elapsed = None;
}

pub fn start_download(state: &mut AppState) -> Task<Message> {
    if state.downloading || !state.has_episodes() {
        return Task::none();
    }
    if !state.ffmpeg_ok {
        state.set_error("ffmpeg is not available on PATH");
        return Task::none();
    }
    state.clear_error();
    let episodes: Vec<Episode> = state.episodes.iter().map(|r| r.episode.clone()).collect();
    for row in &mut state.episodes {
        row.stage = EpisodeStage::Queued;
        row.progress = 0.0;
    }
    let cancel = Arc::new(AtomicBool::new(false));
    let (tx, rx) = mpsc::unbounded_channel();
    state.cancel_flag = Some(Arc::clone(&cancel));
    state.event_rx = Some(Arc::new(Mutex::new(rx)));
    state.downloading = true;
    state.completed_count = 0;
    state.total_bytes = 0;
    state.last_elapsed = None;
    state.status_line = format!("Downloading {} episodes...", episodes.len());
    state.push_log(format!(
        "Started download ({} eps, {} workers) -> {}",
        episodes.len(),
        state.workers,
        state.output_dir.display()
    ));
    let job = DownloadJob {
        episodes,
        parallel_downloads: state.workers,
        download_dir: state.output_dir.clone(),
        cancel,
    };
    spawn_job_task(state.cookie.clone(), job, tx);
    Task::none()
}

fn spawn_job_task(
    cookie: CookieSource,
    job: DownloadJob,
    tx: mpsc::UnboundedSender<DownloadEvent>,
) {
    tokio::spawn(async move {
        match HttpClientPair::new(&cookie).await {
            Ok(clients) => run_download_job(clients, job, tx).await,
            Err(e) => {
                let _ = tx.send(DownloadEvent::Log(format!("Client init error: {e:#}")));
                let _ = tx.send(DownloadEvent::Finished {
                    completed: 0,
                    total_bytes: 0,
                    cancelled: false,
                    elapsed_secs: 0.0,
                });
            }
        }
    });
}

pub fn stop_download(state: &mut AppState) -> Task<Message> {
    if let Some(ref flag) = state.cancel_flag {
        flag.store(true, Ordering::Relaxed);
        state.status_line = "Stopping active downloads...".to_string();
        state.push_log("Cancellation requested by user.");
    }
    Task::none()
}

pub fn drain_events(state: &mut AppState) -> Task<Message> {
    let Some(rx_arc) = state.event_rx.clone() else {
        return Task::none();
    };
    let mut events = Vec::new();
    if let Ok(mut rx) = rx_arc.lock() {
        while let Ok(ev) = rx.try_recv() {
            events.push(ev);
        }
    }
    for ev in events {
        apply_download_event(state, ev);
    }
    Task::none()
}

fn apply_download_event(state: &mut AppState, event: DownloadEvent) {
    match event {
        DownloadEvent::EpisodeStage {
            index,
            stage,
            progress,
        } => {
            if let Some(row) = state.episodes.iter_mut().find(|r| r.episode.index == index) {
                row.stage = stage;
                row.progress = progress;
            }
        }
        DownloadEvent::Log(line) => state.push_log(line),
        DownloadEvent::Finished {
            completed,
            total_bytes,
            cancelled,
            elapsed_secs,
        } => {
            state.downloading = false;
            state.cancel_flag = None;
            state.event_rx = None;
            state.completed_count = completed;
            state.total_bytes = total_bytes;
            state.last_elapsed = Some(elapsed_secs);
            let label = if cancelled { "Stopped" } else { "Finished" };
            state.status_line = format!(
                "{label}: {completed} episodes ({}) in {elapsed_secs:.1}s",
                human_readable_size(total_bytes)
            );
            state.push_log(state.status_line.clone());
        }
    }
}

pub fn copy_logs(state: &mut AppState) -> Task<Message> {
    let joined = state.logs.join("\n");
    state.push_log("Copied log output to clipboard.");
    iced::clipboard::write(joined)
}

pub fn start_install_update(state: &mut AppState) -> Task<Message> {
    let Some(release) = state.available_update.clone() else {
        return Task::none();
    };
    if state.updating {
        return Task::none();
    }
    state.updating = true;
    state.status_line = format!("Installing update v{}...", release.version);
    state.push_log(state.status_line.clone());
    Task::perform(
        async move {
            tokio::task::spawn_blocking(move || install_current_exe(&release))
                .await
                .map_err(|e| format!("Update task failed: {e}"))?
        },
        Message::UpdateInstalled,
    )
}

pub fn apply_update_installed(state: &mut AppState, res: Result<PathBuf, String>) -> Task<Message> {
    state.updating = false;
    match res {
        Ok(path) => {
            state.available_update = None;
            state.status_line = format!(
                "Updated {}. Restart app to use new version.",
                path.display()
            );
            state.push_log(state.status_line.clone());
        }
        Err(err) => state.set_error(format!("Update failed: {err}")),
    }
    Task::none()
}
