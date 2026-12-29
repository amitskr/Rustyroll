use anyhow::{anyhow, Context, Result};
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, AUTHORIZATION, CONTENT_TYPE, COOKIE, USER_AGENT};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::config::DEFAULT_MACOS_SAFARI_UA;

const CR_BASE: &str = "https://www.crunchyroll.com";
/// Standard Crunchyroll web client Basic auth identifier (public in web bundle).
const CR_WEB_BASIC_AUTH: &str = "Basic bm9haWhkZXZtXzZpeWcwYThsMHE6";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthToken {
    pub access_token: String,
    pub account_id: String,
    pub profile_id: Option<String>,
    pub expires_in: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    pub profile_name: String,
    pub username: Option<String>,
    pub avatar: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogItem {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub description: String,
    pub item_type: String,
    pub poster_url: Option<String>,
    pub backdrop_url: Option<String>,
    pub watch_url: String,
    pub series_id: Option<String>,
    pub episode_number: Option<u32>,
    pub progress_percent: Option<f32>,
    pub rating: Option<String>,
    pub year: Option<u16>,
    pub genres: Vec<String>,
    pub episode_count: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogSection {
    pub id: String,
    pub title: String,
    pub items: Vec<CatalogItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveEpisode {
    pub id: String,
    pub season_number: u32,
    pub episode_number: u32,
    pub title: String,
    pub description: String,
    pub duration_minutes: u32,
    pub thumbnail_url: Option<String>,
    pub watch_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveFeedPayload {
    pub profile: Option<UserProfile>,
    pub continue_watching: Vec<CatalogItem>,
    pub sections: Vec<CatalogSection>,
    pub watchlist: Vec<CatalogItem>,
}

pub struct CrunchyrollClient {
    http: Client,
    user_agent: String,
}

impl Default for CrunchyrollClient {
    fn default() -> Self {
        Self::new(DEFAULT_MACOS_SAFARI_UA)
    }
}

impl CrunchyrollClient {
    pub fn new(user_agent: &str) -> Self {
        let http = Client::builder()
            .user_agent(user_agent)
            .build()
            .unwrap_or_else(|_| Client::new());
        Self {
            http,
            user_agent: user_agent.to_string(),
        }
    }

    fn base_headers(&self) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
        if let Ok(ua) = HeaderValue::from_str(&self.user_agent) {
            headers.insert(USER_AGENT, ua);
        }
        headers
    }

    /// Exchanges a real `etp_rt` session cookie captured from WKWebView for a
    /// short-lived Crunchyroll Bearer access token.
    pub async fn exchange_etp_rt(&self, etp_rt: &str) -> Result<AuthToken> {
        let mut headers = self.base_headers();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_static(CR_WEB_BASIC_AUTH),
        );
        headers.insert(
            CONTENT_TYPE,
            HeaderValue::from_static("application/x-www-form-urlencoded"),
        );
        headers.insert(
            COOKIE,
            HeaderValue::from_str(&format!("etp_rt={etp_rt}"))
                .context("Invalid etp_rt cookie header")?,
        );

        let resp = self
            .http
            .post(format!("{CR_BASE}/auth/v1/token"))
            .headers(headers)
            .body("grant_type=etp_rt_cookie")
            .send()
            .await
            .context("Network error calling Crunchyroll /auth/v1/token")?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(anyhow!(
                "Crunchyroll token exchange failed ({status}): {}",
                truncate(&text, 220)
            ));
        }

        let json: Value = resp.json().await.context("Invalid token JSON")?;
        let access_token = json
            .get("access_token")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Missing access_token in Crunchyroll response"))?
            .to_string();
        let account_id = json
            .get("account_id")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        let profile_id = json
            .get("profile_id")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let expires_in = json
            .get("expires_in")
            .and_then(|v| v.as_u64())
            .unwrap_or(300);

        Ok(AuthToken {
            access_token,
            account_id,
            profile_id,
            expires_in,
        })
    }

    async fn authed_get_json(&self, token: &str, url: &str) -> Result<Value> {
        let mut headers = self.base_headers();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {token}"))
                .context("Invalid Bearer token header")?,
        );

        let resp = self
            .http
            .get(url)
            .headers(headers)
            .send()
            .await
            .with_context(|| format!("Request failed: {url}"))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(anyhow!(
                "Crunchyroll API error ({status}) for {url}: {}",
                truncate(&text, 200)
            ));
        }

        resp.json::<Value>().await.context("Failed parsing Crunchyroll JSON")
    }

    pub async fn fetch_profile(&self, token: &str) -> Result<UserProfile> {
        let json = self
            .authed_get_json(token, &format!("{CR_BASE}/accounts/v1/me/profile"))
            .await?;

        let profile_name = json
            .get("profile_name")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .or_else(|| json.get("username").and_then(|v| v.as_str()))
            .unwrap_or("Crunchyroll")
            .to_string();
        let username = json
            .get("username")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let avatar = json
            .get("avatar")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        Ok(UserProfile {
            profile_name,
            username,
            avatar,
        })
    }

    pub async fn fetch_continue_watching(&self, token: &str, account_id: &str) -> Result<Vec<CatalogItem>> {
        let url = format!("{CR_BASE}/content/v2/discover/up_next/{account_id}?locale=en-US");
        let json = self.authed_get_json(token, &url).await?;
        let mut items = Vec::new();
        if let Some(arr) = json.get("data").and_then(|v| v.as_array()) {
            for entry in arr {
                if let Some(item) = parse_up_next_item(entry) {
                    items.push(item);
                }
            }
        }
        Ok(items)
    }

    pub async fn fetch_watchlist(&self, token: &str, account_id: &str) -> Result<Vec<CatalogItem>> {
        let url = format!(
            "{CR_BASE}/content/v2/discover/{account_id}/watchlist?order=desc&n=30&locale=en-US"
        );
        let json = self.authed_get_json(token, &url).await?;
        let mut items = Vec::new();
        if let Some(arr) = json.get("data").and_then(|v| v.as_array()) {
            for entry in arr {
                let panel = entry.get("panel").unwrap_or(entry);
                if let Some(item) = parse_panel_item(panel) {
                    items.push(item);
                }
            }
        }
        Ok(items)
    }

    pub async fn fetch_browse_popular(&self, token: &str) -> Result<Vec<CatalogItem>> {
        let url = format!(
            "{CR_BASE}/content/v2/discover/browse?n=24&sort_by=popularity&type=series&locale=en-US"
        );
        let json = self.authed_get_json(token, &url).await?;
        let mut items = Vec::new();
        if let Some(arr) = json.get("data").and_then(|v| v.as_array()) {
            for entry in arr {
                if let Some(item) = parse_panel_item(entry) {
                    items.push(item);
                }
            }
        }
        Ok(items)
    }

    pub async fn fetch_browse_newly_added(&self, token: &str) -> Result<Vec<CatalogItem>> {
        let url = format!(
            "{CR_BASE}/content/v2/discover/browse?n=20&sort_by=newly_added&type=series&locale=en-US"
        );
        let json = self.authed_get_json(token, &url).await?;
        let mut items = Vec::new();
        if let Some(arr) = json.get("data").and_then(|v| v.as_array()) {
            for entry in arr {
                if let Some(item) = parse_panel_item(entry) {
                    items.push(item);
                }
            }
        }
        Ok(items)
    }

    pub async fn search(&self, token: &str, query: &str) -> Result<Vec<CatalogItem>> {
        let encoded = urlencoding_lite(query);
        let url = format!(
            "{CR_BASE}/content/v2/discover/search?q={encoded}&n=20&type=series,movie_listing&locale=en-US"
        );
        let json = self.authed_get_json(token, &url).await?;
        let mut items = Vec::new();
        if let Some(groups) = json.get("data").and_then(|v| v.as_array()) {
            for group in groups {
                if let Some(arr) = group.get("items").and_then(|v| v.as_array()) {
                    for entry in arr {
                        if let Some(item) = parse_panel_item(entry) {
                            items.push(item);
                        }
                    }
                }
            }
        }
        Ok(items)
    }

    pub async fn fetch_series_episodes(
        &self,
        token: &str,
        series_id: &str,
    ) -> Result<Vec<LiveEpisode>> {
        let seasons_url = format!("{CR_BASE}/content/v2/cms/series/{series_id}/seasons?locale=en-US");
        let seasons_json = self.authed_get_json(token, &seasons_url).await?;
        let mut episodes = Vec::new();

        let Some(seasons) = seasons_json.get("data").and_then(|v| v.as_array()) else {
            return Ok(episodes);
        };

        for season in seasons.iter().take(4) {
            let Some(season_id) = season.get("id").and_then(|v| v.as_str()) else {
                continue;
            };
            let season_num = season
                .get("season_number")
                .and_then(|v| v.as_u64())
                .unwrap_or(1) as u32;

            let eps_url = format!("{CR_BASE}/content/v2/cms/seasons/{season_id}/episodes?locale=en-US");
            let Ok(eps_json) = self.authed_get_json(token, &eps_url).await else {
                continue;
            };
            if let Some(arr) = eps_json.get("data").and_then(|v| v.as_array()) {
                for ep in arr {
                    let Some(id) = ep.get("id").and_then(|v| v.as_str()) else {
                        continue;
                    };
                    let title = ep
                        .get("title")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Episode")
                        .to_string();
                    let description = ep
                        .get("description")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let episode_number = ep
                        .get("episode_number")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as u32;
                    let duration_ms = ep
                        .get("duration_ms")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(1_440_000);
                    let slug = ep
                        .get("slug_title")
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let watch_url = if slug.is_empty() {
                        format!("{CR_BASE}/watch/{id}")
                    } else {
                        format!("{CR_BASE}/watch/{id}/{slug}")
                    };
                    let thumbnail_url = extract_best_image(ep.get("images"), "thumbnail");

                    episodes.push(LiveEpisode {
                        id: id.to_string(),
                        season_number: season_num,
                        episode_number,
                        title,
                        description,
                        duration_minutes: (duration_ms / 60_000) as u32,
                        thumbnail_url,
                        watch_url,
                    });
                }
            }
        }

        Ok(episodes)
    }

    pub async fn fetch_live_feed(&self, token: &str, account_id: &str) -> Result<LiveFeedPayload> {
        let profile = self.fetch_profile(token).await.ok();
        let continue_watching = if !account_id.is_empty() {
            self.fetch_continue_watching(token, account_id)
                .await
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let watchlist = if !account_id.is_empty() {
            self.fetch_watchlist(token, account_id)
                .await
                .unwrap_or_default()
        } else {
            Vec::new()
        };

        let mut sections = Vec::new();
        if let Ok(popular) = self.fetch_browse_popular(token).await {
            if !popular.is_empty() {
                sections.push(CatalogSection {
                    id: "popular".to_string(),
                    title: "Most Popular on Crunchyroll".to_string(),
                    items: popular,
                });
            }
        }
        if let Ok(newest) = self.fetch_browse_newly_added(token).await {
            if !newest.is_empty() {
                sections.push(CatalogSection {
                    id: "newly-added".to_string(),
                    title: "Newly Added & Simulcasts".to_string(),
                    items: newest,
                });
            }
        }

        Ok(LiveFeedPayload {
            profile,
            continue_watching,
            sections,
            watchlist,
        })
    }
}

fn parse_up_next_item(entry: &Value) -> Option<CatalogItem> {
    let panel = entry.get("panel")?;
    let ep_meta = panel.get("episode_metadata");
    let ep_id = panel.get("id").and_then(|v| v.as_str())?;
    let ep_slug = panel.get("slug_title").and_then(|v| v.as_str()).unwrap_or("");
    let series_id = ep_meta
        .and_then(|m| m.get("series_id"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let series_title = ep_meta
        .and_then(|m| m.get("series_title"))
        .and_then(|v| v.as_str());
    let ep_title = panel.get("title").and_then(|v| v.as_str()).unwrap_or("Episode");
    let ep_num = ep_meta
        .and_then(|m| m.get("episode_number"))
        .and_then(|v| v.as_u64())
        .map(|n| n as u32);
    let title = series_title.unwrap_or(ep_title).to_string();
    let subtitle = if let Some(n) = ep_num {
        Some(format!("Ep {n} · {ep_title}"))
    } else {
        Some(ep_title.to_string())
    };
    let description = panel
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let backdrop_url = extract_best_image(panel.get("images"), "thumbnail");
    let playhead = entry.get("playhead").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let duration_ms = ep_meta
        .and_then(|m| m.get("duration_ms"))
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    let progress_percent = if duration_ms > 0.0 {
        Some(((playhead / (duration_ms / 1000.0)) * 100.0).clamp(0.0, 100.0) as f32)
    } else {
        None
    };

    let watch_url = if ep_slug.is_empty() {
        format!("{CR_BASE}/watch/{ep_id}")
    } else {
        format!("{CR_BASE}/watch/{ep_id}/{ep_slug}")
    };

    Some(CatalogItem {
        id: ep_id.to_string(),
        title,
        subtitle,
        description,
        item_type: "episode".to_string(),
        poster_url: backdrop_url.clone(),
        backdrop_url,
        watch_url,
        series_id,
        episode_number: ep_num,
        progress_percent,
        rating: None,
        year: None,
        genres: Vec::new(),
        episode_count: None,
    })
}

fn parse_panel_item(entry: &Value) -> Option<CatalogItem> {
    let id = entry.get("id").and_then(|v| v.as_str())?;
    let title = entry.get("title").and_then(|v| v.as_str())?.to_string();
    let description = entry
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let item_type = entry
        .get("type")
        .and_then(|v| v.as_str())
        .unwrap_or("series")
        .to_string();
    let slug = entry
        .get("slug_title")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    let poster_url = extract_best_image(entry.get("images"), "poster_tall")
        .or_else(|| extract_best_image(entry.get("images"), "poster_wide"));
    let backdrop_url = extract_best_image(entry.get("images"), "poster_wide")
        .or_else(|| poster_url.clone());

    let meta = entry.get("series_metadata");
    let episode_count = meta
        .and_then(|m| m.get("episode_count"))
        .and_then(|v| v.as_u64())
        .map(|n| n as u32);
    let rating = meta
        .and_then(|m| m.get("maturity_ratings"))
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let year = meta
        .and_then(|m| m.get("series_launch_year"))
        .and_then(|v| v.as_u64())
        .map(|y| y as u16);

    let watch_url = if item_type == "episode" {
        if slug.is_empty() {
            format!("{CR_BASE}/watch/{id}")
        } else {
            format!("{CR_BASE}/watch/{id}/{slug}")
        }
    } else if slug.is_empty() {
        format!("{CR_BASE}/series/{id}")
    } else {
        format!("{CR_BASE}/series/{id}/{slug}")
    };

    Some(CatalogItem {
        id: id.to_string(),
        title,
        subtitle: episode_count.map(|c| format!("{c} Episodes")),
        description,
        item_type,
        poster_url,
        backdrop_url,
        watch_url,
        series_id: Some(id.to_string()),
        episode_number: None,
        progress_percent: None,
        rating,
        year,
        genres: Vec::new(),
        episode_count,
    })
}

fn extract_best_image(images: Option<&Value>, key: &str) -> Option<String> {
    let list = images?.get(key)?.as_array()?.first()?.as_array()?;
    // Prefer a mid-high resolution (~640-1280px wide) to stay crisp & lightweight
    let mut best: Option<(u64, String)> = None;
    for candidate in list {
        let Some(src) = candidate.get("source").and_then(|v| v.as_str()) else {
            continue;
        };
        let width = candidate.get("width").and_then(|v| v.as_u64()).unwrap_or(0);
        match &best {
            None => best = Some((width, src.to_string())),
            Some((best_w, _)) => {
                if width > *best_w && width <= 1600 {
                    best = Some((width, src.to_string()));
                }
            }
        }
    }
    best.map(|(_, url)| url)
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}…", &s[..max])
    }
}

fn urlencoding_lite(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}
