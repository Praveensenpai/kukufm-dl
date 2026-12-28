use anyhow::{bail, Result};

use crate::domain::models::CookieMode;

#[derive(Debug, Clone)]
pub struct CookieSource {
    pub mode: CookieMode,
    pub value: String,
}

impl CookieSource {
    pub fn local_default() -> Self {
        Self {
            mode: CookieMode::LocalFile,
            value: "cookies.txt".to_string(),
        }
    }

    pub fn summary(&self) -> String {
        let trimmed = self.value.trim();
        match self.mode {
            CookieMode::LocalFile => {
                if trimmed.is_empty() {
                    "No file selected".to_string()
                } else {
                    format!("File: {trimmed}")
                }
            }
            CookieMode::RemoteUrl => {
                if trimmed.is_empty() {
                    "No URL set".to_string()
                } else {
                    "Remote URL configured".to_string()
                }
            }
            CookieMode::InlineString => {
                if trimmed.is_empty() {
                    "No inline cookie set".to_string()
                } else {
                    "Inline string set".to_string()
                }
            }
        }
    }
}

pub fn validate_show_url(url: &str) -> Result<()> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        bail!("Enter a KukuFM show URL");
    }
    if !trimmed.contains("/show/") {
        bail!("Show URL must contain '/show/'");
    }
    Ok(())
}

pub fn validate_range(from_raw: &str, to_raw: &str) -> Result<(usize, usize)> {
    let from_ep = from_raw
        .trim()
        .parse::<usize>()
        .map_err(|_| anyhow::anyhow!("From episode must be a number >= 1"))?;
    let to_ep = if to_raw.trim().is_empty() {
        0
    } else {
        to_raw
            .trim()
            .parse::<usize>()
            .map_err(|_| anyhow::anyhow!("To episode must be a number >= 0"))?
    };
    if from_ep < 1 {
        bail!("From episode must be >= 1");
    }
    if to_ep != 0 && from_ep > to_ep {
        bail!("To episode cannot be less than From episode");
    }
    Ok((from_ep, to_ep))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_urls_and_ranges() {
        assert!(validate_show_url("https://kukufm.com/show/test-show").is_ok());
        assert!(validate_show_url("https://kukufm.com/home").is_err());
        assert_eq!(validate_range("1", "10").ok(), Some((1, 10)));
        assert_eq!(validate_range("3", "0").ok(), Some((3, 0)));
        assert!(validate_range("0", "5").is_err());
        assert!(validate_range("5", "2").is_err());
    }
}
