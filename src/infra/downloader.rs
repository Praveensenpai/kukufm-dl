use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::{mpsc, Semaphore};
use tokio::task::JoinSet;

use crate::domain::models::{DownloadEvent, Episode, EpisodeStage};
use crate::infra::audio::{AudioProcessor, CONCAT_LIST_FILENAME};
use crate::infra::client::HttpClientPair;
use crate::infra::m3u8::M3U8Parser;
use crate::infra::utils::{make_dirs, OwnedTempDir};

pub struct DownloadJob {
    pub episodes: Vec<Episode>,
    pub parallel_downloads: usize,
    pub download_dir: PathBuf,
    pub cancel: Arc<AtomicBool>,
}

struct EpisodeWorker {
    parser: Arc<M3U8Parser>,
    processor: Arc<AudioProcessor>,
    base_dir: PathBuf,
    cancel: Arc<AtomicBool>,
    tx: mpsc::UnboundedSender<DownloadEvent>,
}

impl EpisodeWorker {
    fn emit(&self, index: usize, stage: EpisodeStage, progress: f32) {
        let _ = self.tx.send(DownloadEvent::EpisodeStage {
            index,
            stage,
            progress,
        });
    }

    async fn run(&self, ep: Episode) -> Result<u64> {
        if self.cancel.load(Ordering::Relaxed) {
            self.emit(ep.index, EpisodeStage::Cancelled, 0.0);
            return Ok(0);
        }
        self.emit(ep.index, EpisodeStage::Playlist, 0.02);
        let urls = self
            .parser
            .get_stream_urls(&ep.hls_url)
            .await
            .context("Failed to parse HLS playlist")?;
        let temp_dir = OwnedTempDir::create(ep.index)?;
        let segments = self.fetch_segments(ep.index, urls, &temp_dir).await?;
        self.finalize_episode(&ep, &segments, &temp_dir).await
    }

    async fn fetch_segments(
        &self,
        ep_index: usize,
        urls: Vec<String>,
        temp_dir: &OwnedTempDir,
    ) -> Result<Vec<PathBuf>> {
        let total = urls.len().max(1) as f32;
        let sem = Arc::new(Semaphore::new(10));
        let mut set = JoinSet::new();
        for (idx, url) in urls.into_iter().enumerate() {
            let parser = Arc::clone(&self.parser);
            let permit = Arc::clone(&sem);
            let cancel = Arc::clone(&self.cancel);
            let seg_path = temp_dir.path().join(format!("{idx:05}.ts"));
            temp_dir.register_file(&seg_path);
            set.spawn(async move {
                if cancel.load(Ordering::Relaxed) {
                    anyhow::bail!("Cancelled");
                }
                let _permit = permit.acquire().await.map_err(|e| anyhow::anyhow!("{e}"))?;
                parser.download_segment(&url, seg_path).await
            });
        }
        let mut segments = Vec::new();
        while let Some(res) = set.join_next().await {
            if self.cancel.load(Ordering::Relaxed) {
                set.abort_all();
                anyhow::bail!("Cancelled");
            }
            segments.push(res??);
            let frac = (segments.len() as f32 / total).clamp(0.0, 1.0);
            self.emit(ep_index, EpisodeStage::Downloading, 0.05 + frac * 0.80);
        }
        segments.sort();
        Ok(segments)
    }

    async fn finalize_episode(
        &self,
        ep: &Episode,
        segments: &[PathBuf],
        temp_dir: &OwnedTempDir,
    ) -> Result<u64> {
        self.emit(ep.index, EpisodeStage::Merging, 0.88);
        let output_path = ep.output_path(&self.base_dir);
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let concat_list = temp_dir.path().join(CONCAT_LIST_FILENAME);
        temp_dir.register_file(&concat_list);
        self.processor
            .concat_segments(segments, &output_path, temp_dir.path())?;
        temp_dir.cleanup();
        let size = fs::metadata(&output_path).map(|m| m.len()).unwrap_or(0);
        self.emit(ep.index, EpisodeStage::Tagging, 0.95);
        let _ = self.processor.tag_audio(ep, &output_path).await;
        self.emit(ep.index, EpisodeStage::Done(size), 1.0);
        Ok(size)
    }
}

pub async fn run_download_job(
    clients: HttpClientPair,
    job: DownloadJob,
    tx: mpsc::UnboundedSender<DownloadEvent>,
) {
    let started = Instant::now();
    let _ = make_dirs(&job.download_dir);

    let parser = Arc::new(M3U8Parser::new(
        clients.authenticated,
        clients.downloader.clone(),
    ));
    let processor = Arc::new(AudioProcessor::new(clients.downloader));
    let sem = Arc::new(Semaphore::new(job.parallel_downloads.max(1)));
    let mut set = JoinSet::new();

    for ep in job.episodes {
        let worker = EpisodeWorker {
            parser: Arc::clone(&parser),
            processor: Arc::clone(&processor),
            base_dir: job.download_dir.clone(),
            cancel: Arc::clone(&job.cancel),
            tx: tx.clone(),
        };
        let permit = Arc::clone(&sem);
        let ep_idx = ep.index;
        let ep_title = ep.title.clone();
        set.spawn(async move {
            let Ok(_permit) = permit.acquire().await else {
                return (ep_idx, ep_title, Ok(0));
            };
            let res = worker.run(ep).await;
            (ep_idx, ep_title, res)
        });
    }

    let (completed, total_bytes) = collect_results(set, &job.cancel, &tx).await;
    let _ = tx.send(DownloadEvent::Finished {
        completed,
        total_bytes,
        cancelled: job.cancel.load(Ordering::Relaxed),
        elapsed_secs: started.elapsed().as_secs_f32(),
    });
}

async fn collect_results(
    mut set: JoinSet<(usize, String, Result<u64>)>,
    cancel: &Arc<AtomicBool>,
    tx: &mpsc::UnboundedSender<DownloadEvent>,
) -> (usize, u64) {
    let (mut completed, mut total_bytes) = (0usize, 0u64);
    while let Some(joined) = set.join_next().await {
        let Ok(entry) = joined else {
            continue;
        };
        if let Some(bytes) = handle_episode_result(entry, cancel, tx) {
            completed += 1;
            total_bytes += bytes;
        }
    }
    (completed, total_bytes)
}

fn handle_episode_result(
    entry: (usize, String, Result<u64>),
    cancel: &Arc<AtomicBool>,
    tx: &mpsc::UnboundedSender<DownloadEvent>,
) -> Option<u64> {
    let (idx, title, res) = entry;
    match res {
        Ok(bytes) if bytes > 0 => {
            let _ = tx.send(DownloadEvent::Log(format!("Completed ep {idx}: {title}")));
            Some(bytes)
        }
        Ok(_) => None,
        Err(err) => {
            emit_episode_error(idx, err, cancel, tx);
            None
        }
    }
}

fn emit_episode_error(
    idx: usize,
    err: anyhow::Error,
    cancel: &Arc<AtomicBool>,
    tx: &mpsc::UnboundedSender<DownloadEvent>,
) {
    let stage = if cancel.load(Ordering::Relaxed) {
        EpisodeStage::Cancelled
    } else {
        let msg = format!("{err:#}");
        let _ = tx.send(DownloadEvent::Log(format!("Error ep {idx}: {msg}")));
        EpisodeStage::Failed(msg)
    };
    let _ = tx.send(DownloadEvent::EpisodeStage {
        index: idx,
        stage,
        progress: 0.0,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    async fn spawn_mock_hls_server(ts_bytes: Vec<u8>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        let base = format!("http://{addr}");
        let m3u8_ok = "#EXTM3U\n#EXT-X-VERSION:3\n#EXT-X-TARGETDURATION:2\n#EXTINF:1.0,\nseg0.ts\n#EXT-X-ENDLIST\n".to_string();
        let m3u8_fail = "#EXTM3U\n#EXT-X-VERSION:3\n#EXT-X-TARGETDURATION:2\n#EXTINF:1.0,\nbad.ts\n#EXT-X-ENDLIST\n".to_string();
        tokio::spawn(async move {
            for _ in 0..8 {
                let Ok((mut sock, _)) = listener.accept().await else {
                    break;
                };
                let mut buf = [0u8; 1024];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let (status, ctype, body): (&str, &str, Vec<u8>) = if req.contains("/ok.m3u8") {
                    (
                        "200 OK",
                        "application/vnd.apple.mpegurl",
                        m3u8_ok.clone().into_bytes(),
                    )
                } else if req.contains("/fail.m3u8") {
                    (
                        "200 OK",
                        "application/vnd.apple.mpegurl",
                        m3u8_fail.clone().into_bytes(),
                    )
                } else if req.contains("/seg0.ts") {
                    ("200 OK", "video/mp2t", ts_bytes.clone())
                } else {
                    ("500 Internal Server Error", "text/plain", b"boom".to_vec())
                };
                let hdr = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = sock.write_all(hdr.as_bytes()).await;
                let _ = sock.write_all(&body).await;
            }
        });
        base
    }

    #[tokio::test]
    async fn run_download_job_isolates_temp_and_preserves_unrelated_dir() {
        let base = std::env::temp_dir().join(format!("kukufm-dl-job-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let unrelated = base.join("unrelated_show").join("temp").join("keep.txt");
        fs::create_dir_all(unrelated.parent().expect("parent")).expect("mkdir");
        fs::write(&unrelated, b"do not delete").expect("write");

        let ts_path = base.join("sample.ts");
        let status = Command::new("ffmpeg")
            .args([
                "-v",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=1",
                "-c:a",
                "aac",
                "-f",
                "mpegts",
            ])
            .arg(&ts_path)
            .status()
            .expect("ffmpeg");
        assert!(status.success(), "ffmpeg failed generating sample.ts");
        let ts_bytes = fs::read(&ts_path).expect("read sample.ts");
        let server_url = spawn_mock_hls_server(ts_bytes).await;

        let (tx, mut rx) = mpsc::unbounded_channel();
        let clients = HttpClientPair {
            authenticated: reqwest::Client::new(),
            downloader: reqwest::Client::new(),
            cookie_count: 0,
        };
        let ep_ok = Episode {
            show_title: "TestShow".to_string(),
            title: "Ep1".to_string(),
            index: 1,
            hls_url: format!("{server_url}/ok.m3u8"),
            cover_url: String::new(),
            author: "Tester".to_string(),
        };
        let ep_fail = Episode {
            show_title: "TestShow".to_string(),
            title: "Ep2".to_string(),
            index: 2,
            hls_url: format!("{server_url}/fail.m3u8"),
            cover_url: String::new(),
            author: "Tester".to_string(),
        };
        let job = DownloadJob {
            episodes: vec![ep_ok.clone(), ep_fail],
            parallel_downloads: 2,
            download_dir: base.clone(),
            cancel: Arc::new(AtomicBool::new(false)),
        };
        run_download_job(clients, job, tx).await;
        let mut completed = 0;
        while let Ok(ev) = rx.try_recv() {
            if let DownloadEvent::Finished { completed: c, .. } = ev {
                completed = c;
            }
        }
        assert_eq!(completed, 1);
        assert!(ep_ok.output_path(&base).exists());
        assert_eq!(
            fs::read(&unrelated).expect("unrelated survived"),
            b"do not delete"
        );
        let pid_prefix = format!("kukufm-dl-{}-", std::process::id());
        let leftover = fs::read_dir(std::env::temp_dir())
            .expect("read temp_dir")
            .filter_map(|e| e.ok())
            .any(|e| e.file_name().to_string_lossy().starts_with(&pid_prefix));
        assert!(!leftover, "found leftover kukufm-dl temp dir");
        let _ = fs::remove_dir_all(&base);
    }
}
