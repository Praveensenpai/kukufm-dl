use anyhow::{Context, Result};
use console::style;
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::audio::AudioProcessor;
use crate::client::HttpClientPair;
use crate::kukufm::KuKuClient;
use crate::m3u8::M3U8Parser;
use crate::models::Episode;
use crate::utils::human_readable_size;

pub struct DownloaderConfig {
    pub show_url: String,
    pub from_ep: usize,
    pub to_ep: usize,
    pub parallel_downloads: usize,
    pub download_dir: PathBuf,
}

pub struct Downloader {
    config: DownloaderConfig,
    kukufm: Arc<KuKuClient>,
    m3u8_parser: Arc<M3U8Parser>,
    audio_processor: Arc<AudioProcessor>,
}

impl Downloader {
    pub fn new(config: DownloaderConfig, clients: HttpClientPair) -> Self {
        Self {
            config,
            kukufm: Arc::new(KuKuClient::new(clients.authenticated.clone())),
            m3u8_parser: Arc::new(M3U8Parser::new(
                clients.authenticated,
                clients.downloader.clone(),
            )),
            audio_processor: Arc::new(AudioProcessor::new(clients.downloader)),
        }
    }

    fn print_show_header(show: &crate::models::ShowInfo, ep_count: usize) {
        println!("\n {}", style("kukufm-dl").cyan().bold());
        println!(
            " {}  {}",
            style("│").dim(),
            style(&show.title).cyan().bold()
        );
        println!(
            " {}  Author:   {}",
            style("│").dim(),
            style(&show.author).white()
        );
        println!(
            " {}  Language: {}",
            style("│").dim(),
            style(&show.language).dim()
        );
        println!(
            " {}  Episodes: {} found in range\n",
            style("│").dim(),
            style(ep_count).yellow().bold()
        );
    }

    fn make_episode_bar(multi: &MultiProgress) -> Result<ProgressBar> {
        let pb = multi.add(ProgressBar::new(100));
        pb.set_style(
            ProgressStyle::default_bar()
                .template(
                    " {spinner:.cyan} [{elapsed_precise}] [{bar:25.cyan/blue}] {percent:>3}% {msg}",
                )?
                .progress_chars("━➤ "),
        );
        pb.enable_steady_tick(std::time::Duration::from_millis(80));
        Ok(pb)
    }

    async fn spawn_episode_downloads(&self, episodes: Vec<Episode>) {
        let multi = Arc::new(MultiProgress::new());
        let sem = Arc::new(Semaphore::new(self.config.parallel_downloads));
        let mut set = JoinSet::new();
        for ep in episodes {
            let parser = Arc::clone(&self.m3u8_parser);
            let proc = Arc::clone(&self.audio_processor);
            let base_dir = self.config.download_dir.clone();
            let permit = Arc::clone(&sem);
            let multi = Arc::clone(&multi);
            set.spawn(async move {
                let _permit = permit.acquire().await.map_err(|e| anyhow::anyhow!("{e}"))?;
                let pb = Self::make_episode_bar(&multi)?;
                let res = Self::download_single_episode(ep, parser, proc, base_dir, &pb).await;
                if let Err(ref e) = res {
                    pb.finish_with_message(format!("{} Error: {:#}", style("✖").red().bold(), e));
                }
                res
            });
        }
        let (mut completed, mut bytes_sum) = (0usize, 0u64);
        while let Some(res) = set.join_next().await {
            if let Ok(Ok(bytes)) = res {
                completed += 1;
                bytes_sum += bytes;
            }
        }
        println!(
            "\n {} Finished downloading {} episodes ({})",
            style("✔").green().bold(),
            style(completed).cyan().bold(),
            style(human_readable_size(bytes_sum)).magenta().bold()
        );
    }

    pub async fn run(&self) -> Result<()> {
        let start_time = Instant::now();
        let slug = KuKuClient::parse_show_slug(&self.config.show_url)?;
        let fetch_spinner = ProgressBar::new_spinner();
        fetch_spinner.set_style(
            ProgressStyle::default_spinner()
                .tick_chars("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏")
                .template("{spinner:.cyan} {msg}")?,
        );
        fetch_spinner.set_message("Fetching show metadata...");
        fetch_spinner.enable_steady_tick(std::time::Duration::from_millis(80));
        let (show, episodes) = self
            .kukufm
            .fetch_episodes(&slug, self.config.from_ep, self.config.to_ep)
            .await?;
        fetch_spinner.finish_and_clear();
        Self::print_show_header(&show, episodes.len());
        if episodes.is_empty() {
            println!(" {}", style("No episodes match specified range.").yellow());
            return Ok(());
        }
        self.spawn_episode_downloads(episodes).await;
        println!("   Elapsed: {:.1?}\n", start_time.elapsed());
        Ok(())
    }

    async fn download_all_segments(
        stream_urls: Vec<String>,
        parser: &Arc<M3U8Parser>,
        temp_dir: &std::path::Path,
        pb: &ProgressBar,
    ) -> Result<Vec<PathBuf>> {
        let segment_sem = Arc::new(Semaphore::new(10));
        let mut seg_set = JoinSet::new();
        for (idx, url) in stream_urls.into_iter().enumerate() {
            let parser = Arc::clone(parser);
            let seg_path = temp_dir.join(format!("{idx:05}.ts"));
            let permit = Arc::clone(&segment_sem);
            seg_set.spawn(async move {
                let _permit = permit.acquire().await.map_err(|e| anyhow::anyhow!("{e}"))?;
                parser.download_segment(&url, seg_path).await
            });
        }
        let mut segments = Vec::new();
        while let Some(res) = seg_set.join_next().await {
            segments.push(res??);
            pb.set_position(segments.len() as u64);
        }
        segments.sort();
        Ok(segments)
    }

    async fn download_single_episode(
        ep: Episode,
        parser: Arc<M3U8Parser>,
        processor: Arc<AudioProcessor>,
        base_dir: PathBuf,
        pb: &ProgressBar,
    ) -> Result<u64> {
        pb.set_message(format!("Fetching playlist for {}", ep.title));
        let stream_urls = parser
            .get_stream_urls(&ep.hls_url)
            .await
            .context("Failed to parse playlist")?;
        let temp_dir = base_dir
            .join(&ep.show_title)
            .join("temp")
            .join(format!("ep_{}", ep.index));
        fs::create_dir_all(&temp_dir)?;
        pb.set_length(stream_urls.len() as u64);
        pb.set_position(0);
        pb.set_message(format!("{}", style(&ep.title).dim()));
        let segments = Self::download_all_segments(stream_urls, &parser, &temp_dir, pb).await?;
        pb.set_message(format!("Merging {}", style(&ep.title).dim()));
        let output_path = ep.output_path(&base_dir);
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent)?;
        }
        processor.concat_segments(&segments, &output_path, &temp_dir)?;
        let _ = fs::remove_dir_all(&temp_dir);
        let size = fs::metadata(&output_path).map(|m| m.len()).unwrap_or(0);
        pb.set_message(format!("Tagging {}", style(&ep.title).dim()));
        let _ = processor.tag_audio(&ep, &output_path).await;
        pb.finish_with_message(format!(
            "{} {} ({})",
            style("✔").green().bold(),
            style(&ep.title).bold(),
            style(human_readable_size(size)).dim()
        ));
        Ok(size)
    }
}
