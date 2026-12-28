use anyhow::{bail, Context, Result};
use reqwest::cookie::Jar;
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, ACCEPT_LANGUAGE, USER_AGENT};
use reqwest::{Client, Url};
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use crate::domain::config::CookieSource;
use crate::domain::models::CookieMode;

pub struct HttpClientPair {
    pub authenticated: Client,
    pub downloader: Client,
    pub cookie_count: usize,
}

pub fn count_cookie_pairs(raw_text: &str) -> usize {
    raw_text
        .split(';')
        .map(str::trim)
        .filter(|pair| !pair.is_empty() && !pair.starts_with('#'))
        .filter(|pair| {
            pair.split_once('=')
                .is_some_and(|(k, _)| !k.trim().is_empty())
        })
        .count()
}

fn parse_and_add_cookies(raw_text: &str, jar: &Arc<Jar>, site_url: &Url) -> usize {
    let mut added = 0;
    for pair in raw_text.split(';') {
        let pair = pair.trim();
        if pair.is_empty() || pair.starts_with('#') {
            continue;
        }
        if let Some((name, val)) = pair.split_once('=') {
            let key = name.trim();
            if key.is_empty() {
                continue;
            }
            let cookie_line = format!("{key}={}; Domain=kukufm.com; Path=/", val.trim());
            jar.add_cookie_str(&cookie_line, site_url);
            added += 1;
        }
    }
    added
}

async fn read_cookie_text(downloader: &Client, source: &CookieSource) -> Result<String> {
    let value = source.value.trim();
    match source.mode {
        CookieMode::InlineString => Ok(value.to_string()),
        CookieMode::RemoteUrl => fetch_remote_cookies(downloader, value).await,
        CookieMode::LocalFile => read_local_cookie_file(value),
    }
}

async fn fetch_remote_cookies(downloader: &Client, url: &str) -> Result<String> {
    if !url.starts_with("http://") && !url.starts_with("https://") {
        bail!("Cookie URL must start with http:// or https://");
    }
    downloader
        .get(url)
        .send()
        .await
        .with_context(|| format!("Failed to fetch cookies from {url}"))?
        .text()
        .await
        .context("Failed to read cookie response body")
}

fn read_local_cookie_file(value: &str) -> Result<String> {
    let path = if value.is_empty() {
        Path::new("cookies.txt")
    } else {
        Path::new(value)
    };
    if path.exists() {
        return fs::read_to_string(path)
            .with_context(|| format!("Failed to read cookie file: {}", path.display()));
    }
    if value.is_empty() || value == "cookies.txt" {
        return Ok(String::new());
    }
    bail!("Cookie file not found: {}", path.display())
}

fn default_browser_headers() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(ACCEPT, HeaderValue::from_static("*/*"));
    headers.insert(ACCEPT_LANGUAGE, HeaderValue::from_static("en"));
    headers.insert("dnt", HeaderValue::from_static("1"));
    headers.insert("priority", HeaderValue::from_static("u=1, i"));
    headers.insert(
        "sec-ch-ua",
        HeaderValue::from_static(
            "\"Not(A:Brand\";v=\"99\", \"Google Chrome\";v=\"133\", \"Chromium\";v=\"133\"",
        ),
    );
    headers.insert("sec-ch-ua-mobile", HeaderValue::from_static("?0"));
    headers.insert("sec-ch-ua-platform", HeaderValue::from_static("\"Linux\""));
    headers.insert("sec-fetch-dest", HeaderValue::from_static("empty"));
    headers.insert("sec-fetch-mode", HeaderValue::from_static("cors"));
    headers.insert("sec-fetch-site", HeaderValue::from_static("same-origin"));
    headers.insert(
        USER_AGENT,
        HeaderValue::from_static(
            "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/133.0.0.0 Safari/537.36",
        ),
    );
    headers
}

pub async fn validate_cookie_source(source: &CookieSource) -> Result<usize> {
    let downloader = Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .context("Failed to build HTTP client")?;
    let text = read_cookie_text(&downloader, source).await?;
    Ok(count_cookie_pairs(&text))
}

impl HttpClientPair {
    pub async fn new(source: &CookieSource) -> Result<Self> {
        let jar = Arc::new(Jar::default());
        let site_url = "https://kukufm.com".parse::<Url>()?;
        let downloader = Client::builder()
            .timeout(Duration::from_secs(180))
            .build()
            .context("Failed to build downloader HTTP client")?;
        let raw_text = read_cookie_text(&downloader, source).await?;
        let cookie_count = parse_and_add_cookies(&raw_text, &jar, &site_url);
        let authenticated = Client::builder()
            .cookie_provider(jar)
            .default_headers(default_browser_headers())
            .timeout(Duration::from_secs(180))
            .danger_accept_invalid_certs(true)
            .build()
            .context("Failed to build authenticated HTTP client")?;
        Ok(Self {
            authenticated,
            downloader,
            cookie_count,
        })
    }
}
