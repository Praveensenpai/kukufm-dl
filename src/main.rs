mod audio;
mod client;
mod downloader;
mod kukufm;
mod m3u8;
mod models;
mod utils;

use anyhow::{bail, Result};
use clap::Parser;
use std::path::PathBuf;

use client::HttpClientPair;
use downloader::{Downloader, DownloaderConfig};
use utils::{delete_all_temp_folders, make_dirs};

/// Lightning-fast Kukufm Episode Downloader
#[derive(Parser, Debug)]
#[command(author, version, about, disable_version_flag = true)]
struct Cli {
    /// Print version information
    #[arg(short = 'v', short_alias = 'V', long = "version", action = clap::ArgAction::Version)]
    version: Option<bool>,

    /// Show URL (e.g. https://kukufm.com/show/slug)
    #[arg(long)]
    url: String,

    /// Start episode number (>= 1)
    #[arg(long, default_value_t = 1)]
    from_ep: usize,

    /// End episode number (0 for all remaining)
    #[arg(long, default_value_t = 0)]
    to_ep: usize,

    /// Parallel episode download workers
    #[arg(long, default_value_t = 1)]
    parallel_downloads: usize,

    /// Path to cookie file (default: cookies.txt)
    #[arg(short = 'c', long)]
    cookie_file: Option<PathBuf>,

    /// Raw cookie string (e.g. "session=...; token=...")
    #[arg(long)]
    cookie: Option<String>,
}

mod self_update;

#[tokio::main]
async fn main() -> Result<()> {
    let raw_args: Vec<String> = std::env::args().collect();
    if raw_args.get(1).is_some_and(|a| a == "update") {
        let yes = raw_args.iter().skip(2).any(|a| a == "-y" || a == "--yes");
        self_update::run_update_cli(yes).map_err(|e| anyhow::anyhow!(e))?;
        return Ok(());
    }
    let update_rx = self_update::spawn_background_check();
    let cli = Cli::parse();

    if !cli.url.contains("/show/") {
        bail!("Invalid --url: Must contain '/show/'");
    }
    if cli.from_ep < 1 {
        bail!("Invalid --from-ep: Must be >= 1");
    }
    if cli.to_ep != 0 && cli.from_ep > cli.to_ep {
        bail!("Invalid range: --to-ep cannot be less than --from-ep");
    }
    if cli.parallel_downloads < 1 {
        bail!("Invalid --parallel-downloads: Must be >= 1");
    }

    let download_dir = PathBuf::from("downloads");
    make_dirs(&download_dir)?;
    let _ = delete_all_temp_folders(&download_dir);

    let clients = HttpClientPair::new(cli.cookie.as_deref(), cli.cookie_file.as_deref()).await?;
    let config = DownloaderConfig {
        show_url: cli.url,
        from_ep: cli.from_ep,
        to_ep: cli.to_ep,
        parallel_downloads: cli.parallel_downloads,
        download_dir,
    };

    let downloader = Downloader::new(config, clients);
    downloader.run().await?;
    self_update::report_if_ready(update_rx);

    Ok(())
}
