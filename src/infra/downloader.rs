use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::{mpsc, Semaphore};
use tokio::task::JoinSet;

use crate::domain::models::{DownloadEvent, Episode, EpisodeStage};
use crate::infra::audio::AudioProcessor;
use crate::infra::client::HttpClientPair;
use crate::infra::m3u8::M3U8Parser;
use crate::infra::utils::{delete_all_temp_folders, make_dirs};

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
        let temp_dir = self
            .base_dir
            .join(&ep.show_title)
            .join("temp")
            .join(format!("ep_{}", ep.index));
        fs::create_dir_all(&temp_dir)?;
        let segments = self.fetch_segments(ep.index, urls, &temp_dir).await?;
        self.finalize_episode(&ep, &segments, &temp_dir).await
    }

    async fn fetch_segments(
        &self,
        ep_index: usize,
        urls: Vec<String>,
        temp_dir: &Path,
    ) -> Result<Vec<PathBuf>> {
        let total = urls.len().max(1) as f32;
        let sem = Arc::new(Semaphore::new(10));
        let mut set = JoinSet::new();
        for (idx, url) in urls.into_iter().enumerate() {
            let parser = Arc::clone(&self.parser);
            let permit = Arc::clone(&sem);
            let cancel = Arc::clone(&self.cancel);
            let seg_path = temp_dir.join(format!("{idx:05}.ts"));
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
        temp_dir: &Path,
    ) -> Result<u64> {
        self.emit(ep.index, EpisodeStage::Merging, 0.88);
        let output_path = ep.output_path(&self.base_dir);
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent)?;
        }
        self.processor
            .concat_segments(segments, &output_path, temp_dir)?;
        let _ = fs::remove_dir_all(temp_dir);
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
    let _ = delete_all_temp_folders(&job.download_dir);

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
