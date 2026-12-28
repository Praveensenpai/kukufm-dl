use anyhow::{bail, Context, Result};
use reqwest::Client;
use tokio::time::{sleep, Duration};

use crate::domain::models::{ApiResponse, Episode, RawEpisode, ShowInfo};

pub struct KuKuClient {
    client: Client,
}

impl KuKuClient {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    pub fn parse_show_slug(url: &str) -> Result<String> {
        let parts: Vec<&str> = url.trim().split('/').collect();
        if let Some(idx) = parts.iter().position(|&p| p == "show") {
            if let Some(&slug) = parts.get(idx + 1) {
                let clean = slug.split('?').next().unwrap_or(slug);
                if !clean.is_empty() {
                    return Ok(clean.to_string());
                }
            }
        }
        bail!("Could not extract show slug from URL: {url}");
    }

    async fn try_fetch_once(&self, url: &str) -> Result<Option<ApiResponse>> {
        let resp = self.client.get(url).send().await?;
        if resp.status().as_u16() == 404 {
            bail!("Show or episode page not found (404)");
        }
        if !resp.status().is_success() {
            return Ok(None);
        }
        let text = resp.text().await.context("Failed to read response body")?;
        let api_res: ApiResponse = serde_json::from_str(&text)
            .with_context(|| format!("Failed to parse JSON response from {url}"))?;
        Ok(Some(api_res))
    }

    async fn fetch_json(&self, url: &str) -> Result<ApiResponse> {
        for attempt in 1..=3 {
            match self.try_fetch_once(url).await {
                Ok(Some(api_res)) => return Ok(api_res),
                Err(e) if attempt == 3 || e.to_string().contains("404") => return Err(e),
                _ => sleep(Duration::from_secs(2)).await,
            }
        }
        bail!("Failed to fetch URL after 3 retries: {url}");
    }

    pub async fn get_show(&self, slug: &str) -> Result<ShowInfo> {
        let url =
            format!("https://kukufm.com/api/v2.1/channels/{slug}/episodes?lang=english&page=1");
        let res = self.fetch_json(&url).await?;
        let show = res.show.context("Missing 'show' key in API response")?;
        let author = show.author.and_then(|a| a.name).unwrap_or_default();
        let fallback_cover = res
            .episodes
            .as_ref()
            .and_then(|eps| eps.first())
            .and_then(|ep| ep.image.clone())
            .unwrap_or_default();
        let cover_url = show
            .image
            .filter(|u| !u.is_empty())
            .unwrap_or(fallback_cover);
        Ok(ShowInfo {
            title: show.title.unwrap_or_default(),
            author,
            language: show.language.unwrap_or_default(),
            cover_url,
        })
    }

    fn collect_page_episodes(
        show: &ShowInfo,
        raw_eps: Vec<RawEpisode>,
        range: (usize, usize),
        out: &mut Vec<Episode>,
    ) -> bool {
        let (from_ep, to_ep) = range;
        for ep in raw_eps {
            let idx = ep.index.unwrap_or(0);
            if idx < from_ep {
                continue;
            }
            if to_ep > 0 && idx > to_ep {
                return true;
            }
            let Some(hls_url) = ep.content.and_then(|c| c.hls_url).filter(|u| !u.is_empty()) else {
                continue;
            };
            out.push(Episode {
                show_title: show.title.clone(),
                title: ep.title.unwrap_or_else(|| format!("Episode - {idx}")),
                index: idx,
                hls_url,
                cover_url: ep.image.unwrap_or_default(),
                author: show.author.clone(),
            });
        }
        false
    }

    pub async fn fetch_episodes(
        &self,
        slug: &str,
        from_ep: usize,
        to_ep: usize,
    ) -> Result<(ShowInfo, Vec<Episode>)> {
        let show = self.get_show(slug).await?;
        let mut current_page = if from_ep > 0 {
            ((from_ep - 1) / 10) + 1
        } else {
            1
        };
        let mut episodes = Vec::new();
        loop {
            let url = format!(
                "https://kukufm.com/api/v2.1/channels/{slug}/episodes?lang=english&page={current_page}"
            );
            let Ok(res) = self.fetch_json(&url).await else {
                break;
            };
            let Some(raw_eps) = res.episodes.filter(|eps| !eps.is_empty()) else {
                break;
            };
            if Self::collect_page_episodes(&show, raw_eps, (from_ep, to_ep), &mut episodes) {
                break;
            }
            current_page += 1;
        }
        Ok((show, episodes))
    }
}
