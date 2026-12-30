use anyhow::{bail, Context, Result};
use lofty::prelude::*;
use lofty::probe::Probe;
use lofty::tag::Tag;
use reqwest::Client;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::domain::models::Episode;

pub const CONCAT_LIST_FILENAME: &str = "file_list.txt";

pub struct AudioProcessor {
    downloader: Client,
}

pub fn is_ffmpeg_available() -> bool {
    Command::new("ffmpeg")
        .arg("-version")
        .output()
        .is_ok_and(|out| out.status.success())
}

impl AudioProcessor {
    pub fn new(downloader: Client) -> Self {
        Self { downloader }
    }

    pub fn concat_segments(
        &self,
        segments: &[PathBuf],
        output_path: &Path,
        temp_dir: &Path,
    ) -> Result<()> {
        let concat_list_path = temp_dir.join(CONCAT_LIST_FILENAME);
        let mut list_file = fs::File::create(&concat_list_path)?;
        for seg in segments {
            let abs_path = fs::canonicalize(seg)?;
            let escaped = abs_path.display().to_string().replace('\'', "'\\''");
            writeln!(list_file, "file '{escaped}'")?;
        }
        drop(list_file);

        let output = Command::new("ffmpeg")
            .args(["-y", "-f", "concat", "-safe", "0", "-i"])
            .arg(&concat_list_path)
            .args(["-c", "copy"])
            .arg(output_path)
            .output()
            .context("Failed to execute ffmpeg")?;
        let _ = fs::remove_file(&concat_list_path);

        if !output.status.success() {
            let err_msg = String::from_utf8_lossy(&output.stderr);
            bail!("ffmpeg failed: {err_msg}");
        }
        Ok(())
    }

    pub async fn tag_audio(&self, episode: &Episode, audio_file: &Path) -> Result<()> {
        let mut tagged_file = Probe::open(audio_file)?
            .read()
            .map_err(|e| anyhow::anyhow!("Failed to read audio tags: {e:?}"))?;

        if tagged_file.primary_tag().is_none() {
            let tag_type = tagged_file.primary_tag_type();
            tagged_file.insert_tag(Tag::new(tag_type));
        }

        let tag = tagged_file
            .primary_tag_mut()
            .context("Audio file missing writable tag after insertion")?;
        tag.set_title(episode.title.clone());
        tag.set_artist(episode.author.clone());
        tag.set_album(episode.show_title.clone());

        if let Some(picture) = self.fetch_cover(&episode.cover_url).await {
            tag.push_picture(picture);
        }

        tagged_file.save_to_path(audio_file, lofty::config::WriteOptions::default())?;
        Ok(())
    }

    async fn fetch_cover(&self, url: &str) -> Option<lofty::picture::Picture> {
        if url.trim().is_empty() {
            return None;
        }
        let resp = self.downloader.get(url).send().await.ok()?;
        let bytes = resp.bytes().await.ok()?;
        Some(lofty::picture::Picture::new_unchecked(
            lofty::picture::PictureType::CoverFront,
            Some(lofty::picture::MimeType::Jpeg),
            None,
            bytes.to_vec(),
        ))
    }
}
