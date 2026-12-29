//! Direct Crunchyroll catalog access via `crunchyroll-rs`.
//!
//! Crunchyroll protects its API with Cloudflare bot checks. As noted in the
//! `crunchyroll-rs` README, a custom `reqwest::Client` with browser-like TLS and
//! user-agent settings can bypass these checks. We build our client on
//! `CrunchyrollBuilder::predefined_client_builder()` (HTTPS-only, cookie store,
//! browser headers) and override the TLS backend to `native-tls` (Apple's
//! Security.framework on macOS, closer to Safari's TLS fingerprint than rustls)
//! plus the configured macOS Safari user agent.

use anyhow::{Context, Result};
use crunchyroll_rs::auth::{CrunchyrollBuilder, DeviceIdentifier, SessionToken};
use crunchyroll_rs::common::{Image, StreamExt};
use crunchyroll_rs::list::{WatchHistoryEntry, WatchlistOptions};
use crunchyroll_rs::search::{
    BrowseMediaType, BrowseOptions, BrowseSortType, SearchMediaCollection,
};
use crunchyroll_rs::{Crunchyroll, Episode, Locale, MediaCollection, Series};

use crate::api::{CatalogItem, CatalogSection, LiveEpisode, LiveFeedPayload};
use crate::config::DEFAULT_MACOS_SAFARI_UA;

const CR_BASE: &str = "https://www.crunchyroll.com";
const MAX_SEASONS: usize = 6;
const MAX_CONTINUE_WATCHING: usize = 24;
const MAX_WATCH_HISTORY_SCAN: usize = 100;

pub struct CrunchyrollCatalogClient {
    user_agent: String,
    /// Browser `etp_rt` session cookie, when available, used to load the
    /// signed-in user's Continue Watching and Watchlist.
    etp_rt: Option<String>,
}

impl Default for CrunchyrollCatalogClient {
    fn default() -> Self {
        Self::new(DEFAULT_MACOS_SAFARI_UA)
    }
}

impl CrunchyrollCatalogClient {
    pub fn new(user_agent: &str) -> Self {
        let ua = if user_agent.trim().is_empty() {
            DEFAULT_MACOS_SAFARI_UA
        } else {
            user_agent
        };
        Self {
            user_agent: ua.to_string(),
            etp_rt: None,
        }
    }

    /// Attach a browser `etp_rt` cookie to unlock account-specific data such as
    /// Continue Watching and Watchlist.
    pub fn with_etp_rt(mut self, etp_rt: Option<&str>) -> Self {
        self.etp_rt = etp_rt
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());
        self
    }

    /// Custom `reqwest::Client` configured to look like a real macOS Safari
    /// browser instead of an automated Rust client.
    fn custom_http_client(&self) -> Result<reqwest::Client> {
        CrunchyrollBuilder::predefined_client_builder()
            .tls_backend_native()
            .user_agent(&self.user_agent)
            .build()
            .context("Failed to build custom Crunchyroll reqwest client")
    }

    fn builder(&self) -> Result<crunchyroll_rs::auth::CrunchyrollBuilder> {
        Ok(Crunchyroll::builder()
            .client(self.custom_http_client()?)
            .locale(Locale::en_US))
    }

    /// Opens a Crunchyroll session. With an `etp_rt` cookie we authenticate the
    /// user (unlocking watch history / watchlist); otherwise we use the
    /// anonymous web session, which still supports catalog, search and episodes.
    /// The builder first requests crunchyroll.com with this cookie-enabled
    /// client to collect the cookies needed by Crunchyroll's bot protection.
    async fn session(&self) -> Result<Crunchyroll> {
        if let Some(etp_rt) = &self.etp_rt {
            match self
                .builder()?
                .login_with_etp_rt(etp_rt, DeviceIdentifier::default())
                .await
            {
                Ok(cr) => return Ok(cr),
                Err(err) => {
                    eprintln!("[rustyroll] Crunchyroll etp_rt login failed, falling back to anonymous: {err}");
                }
            }
        }

        self.builder()?
            .login_anonymously(DeviceIdentifier::default())
            .await
            .context("Failed to start Crunchyroll session")
    }

    async fn browse_with(
        cr: &Crunchyroll,
        options: BrowseOptions,
        limit: usize,
    ) -> Result<Vec<CatalogItem>> {
        let mut pagination = cr.browse(options);
        pagination.page_size(limit as u32);
        let mut items = Vec::new();
        while let Some(result) = pagination.next().await {
            let entry = result.context("Crunchyroll browse request failed")?;
            if let Some(item) = catalog_item_from_search(&entry) {
                items.push(item);
            }
            if items.len() >= limit {
                break;
            }
        }
        Ok(items)
    }

    /// Builds the "Continue Watching" row from the account's Crunchyroll watch
    /// history: most recently played episodes first (including finished and
    /// newly started entries so the row doesn't shrink to only paused items).
    async fn continue_watching(cr: &Crunchyroll) -> Vec<CatalogItem> {
        if !matches!(cr.session_token().await, SessionToken::EtpRt(_)) {
            return Vec::new();
        }

        let mut history = cr.watch_history();
        history.page_size(MAX_WATCH_HISTORY_SCAN as u32);
        let mut items = Vec::new();
        let mut seen_episodes = std::collections::HashSet::new();
        let mut seen_series = std::collections::HashSet::new();
        let mut scanned = 0;

        while let Some(result) = history.next().await {
            let entry = match result {
                Ok(entry) => entry,
                Err(err) => {
                    eprintln!("[rustyroll] Crunchyroll watch history fetch failed: {err}");
                    break;
                }
            };
            scanned += 1;
            if let Some(item) = continue_watching_item(&entry) {
                if !seen_episodes.insert(item.id.clone()) {
                    continue;
                }
                let series_key = item.series_id.clone().unwrap_or_else(|| item.id.clone());
                if !seen_series.insert(series_key) {
                    continue;
                }
                items.push(item);
                if items.len() >= MAX_CONTINUE_WATCHING {
                    break;
                }
            }
            if scanned >= MAX_WATCH_HISTORY_SCAN {
                break;
            }
        }
        items
    }

    /// Load the signed-in user's Crunchyroll Watchlist (best effort).
    async fn watchlist(cr: &Crunchyroll) -> Vec<CatalogItem> {
        if !matches!(cr.session_token().await, SessionToken::EtpRt(_)) {
            return Vec::new();
        }
        match cr.watchlist(WatchlistOptions::default()).await {
            Ok(entries) => entries
                .into_iter()
                .filter_map(|entry| match entry.panel {
                    MediaCollection::Series(series) => {
                        Some(catalog_item_from_series(&series, None))
                    }
                    MediaCollection::MovieListing(listing) => {
                        Some(catalog_item_from_movie_listing(&listing))
                    }
                    _ => None,
                })
                .collect(),
            Err(err) => {
                eprintln!("[rustyroll] Crunchyroll watchlist fetch failed: {err}");
                Vec::new()
            }
        }
    }

    pub async fn fetch_home_catalog(&self) -> Result<LiveFeedPayload> {
        let cr = self.session().await?;
        let trending = Self::browse_with(
            &cr,
            BrowseOptions::default()
                .sort(BrowseSortType::Popularity)
                .media_type(BrowseMediaType::Series),
            16,
        )
        .await?;
        let newly_added = Self::browse_with(
            &cr,
            BrowseOptions::default()
                .sort(BrowseSortType::NewlyAdded)
                .media_type(BrowseMediaType::Series),
            16,
        )
        .await?;
        let episodes = Self::browse_with(
            &cr,
            BrowseOptions::default()
                .sort(BrowseSortType::NewlyAdded)
                .media_type(BrowseMediaType::Episode),
            12,
        )
        .await?;

        let mut sections = Vec::new();
        if !trending.is_empty() {
            sections.push(CatalogSection {
                id: "trending".to_string(),
                title: "Trending on Crunchyroll".to_string(),
                items: trending,
            });
        }
        if !newly_added.is_empty() {
            sections.push(CatalogSection {
                id: "newly-added".to_string(),
                title: "Newly Added & Simulcasts".to_string(),
                items: newly_added,
            });
        }
        if !episodes.is_empty() {
            sections.push(CatalogSection {
                id: "latest-episodes".to_string(),
                title: "Latest Episodes".to_string(),
                items: episodes,
            });
        }

        let continue_watching = Self::continue_watching(&cr).await;
        let watchlist = Self::watchlist(&cr).await;
        eprintln!(
            "[rustyroll] Continue Watching items: {}, watchlist items: {}",
            continue_watching.len(),
            watchlist.len()
        );

        Ok(LiveFeedPayload {
            profile: None,
            continue_watching,
            sections,
            watchlist,
        })
    }

    pub async fn search(&self, query: &str) -> Result<Vec<CatalogItem>> {
        if query.trim().is_empty() {
            return Ok(Vec::new());
        }
        let cr = self.session().await?;
        let results = cr.query(query);
        let mut pagination = results.top_results;
        pagination.page_size(20);
        let mut items = Vec::new();
        while let Some(result) = pagination.next().await {
            let entry = result.context("Crunchyroll search request failed")?;
            if let Some(item) = catalog_item_from_search(&entry) {
                items.push(item);
            }
            if items.len() >= 20 {
                break;
            }
        }
        Ok(items)
    }

    pub async fn fetch_episodes(&self, series_id: &str) -> Result<Vec<LiveEpisode>> {
        let id = series_id.trim().trim_start_matches("cr-");
        let cr = self.session().await?;
        let series: Series = cr
            .media_from_id(id)
            .await
            .with_context(|| format!("Failed to fetch Crunchyroll series '{id}'"))?;
        let seasons = series.seasons().await?;
        let mut episodes = Vec::new();
        let mut seen_ids = std::collections::HashSet::new();

        for season in seasons.iter().take(MAX_SEASONS) {
            match season.episodes().await {
                Ok(season_episodes) => {
                    for ep in season_episodes {
                        if !seen_ids.insert(ep.id.clone()) {
                            continue;
                        }
                        episodes.push(live_episode_from_crunchyroll(&ep, season.season_number));
                    }
                }
                Err(err) => {
                    eprintln!(
                        "[rustyroll] Failed to fetch episodes for season {}: {err}",
                        season.id
                    );
                }
            }
        }

        episodes.sort_by_key(|e| (e.season_number, e.episode_number));
        Ok(episodes)
    }
}

fn catalog_item_from_search(entry: &SearchMediaCollection) -> Option<CatalogItem> {
    match entry {
        SearchMediaCollection::Series(s) => {
            Some(catalog_item_from_series(&s, Some(s.search_rating.average)))
        }
        SearchMediaCollection::Movie(m) => {
            Some(catalog_item_from_series(&m, Some(m.search_rating.average)))
        }
        SearchMediaCollection::Episode(e) => Some(catalog_item_from_episode(&e)),
        SearchMediaCollection::Music(_) => None,
    }
}

fn catalog_item_from_series(series: &Series, rating_average: Option<f64>) -> CatalogItem {
    let poster_url = best_image(&series.images.poster_tall, 480, 1200)
        .or_else(|| best_image(&series.images.poster_tall, 0, u64::MAX));
    let backdrop_url = best_image(&series.images.poster_wide, 800, 1600)
        .or_else(|| best_image(&series.images.poster_wide, 0, u64::MAX))
        .or_else(|| poster_url.clone());
    let genres: Vec<String> = series
        .categories
        .as_deref()
        .unwrap_or_default()
        .iter()
        .take(3)
        .map(|c| prettify_category(&c.to_string()))
        .collect();
    let rating = rating_average
        .filter(|avg| *avg > 0.0)
        .map(|avg| format!("{avg:.1} ★"))
        .or_else(|| series.maturity_ratings.first().cloned());

    CatalogItem {
        id: series.id.clone(),
        title: series.title.clone(),
        subtitle: (series.episode_count > 0)
            .then(|| format!("{} Episodes", series.episode_count)),
        description: if series.description.trim().is_empty() {
            series.extended_description.clone()
        } else {
            series.description.clone()
        },
        item_type: "series".to_string(),
        poster_url,
        backdrop_url,
        watch_url: series_watch_url(&series.id, &series.slug_title),
        series_id: Some(series.id.clone()),
        episode_number: None,
        progress_percent: None,
        rating,
        year: series.series_launch_year.map(|y| y as u16),
        genres,
        episode_count: (series.episode_count > 0).then_some(series.episode_count),
    }
}

fn catalog_item_from_movie_listing(listing: &crunchyroll_rs::MovieListing) -> CatalogItem {
    let poster_url = best_image(&listing.images.poster_tall, 480, 1200)
        .or_else(|| best_image(&listing.images.poster_tall, 0, u64::MAX));
    let backdrop_url = best_image(&listing.images.poster_wide, 800, 1600)
        .or_else(|| best_image(&listing.images.poster_wide, 0, u64::MAX))
        .or_else(|| poster_url.clone());

    CatalogItem {
        id: listing.id.clone(),
        title: listing.title.clone(),
        subtitle: None,
        description: if listing.description.trim().is_empty() {
            listing.extended_description.clone()
        } else {
            listing.description.clone()
        },
        item_type: "series".to_string(),
        poster_url,
        backdrop_url,
        watch_url: series_watch_url(&listing.id, &listing.slug_title),
        series_id: Some(listing.id.clone()),
        episode_number: None,
        progress_percent: None,
        rating: listing.maturity_ratings.first().cloned(),
        year: (listing.movie_release_year > 0).then_some(listing.movie_release_year as u16),
        genres: Vec::new(),
        episode_count: None,
    }
}

fn continue_watching_item(entry: &WatchHistoryEntry) -> Option<CatalogItem> {
    let mut item = match entry.panel.as_ref()? {
        MediaCollection::Episode(episode) => catalog_item_from_episode(episode),
        MediaCollection::Movie(movie) => {
            let thumbnail = best_image(&movie.images.thumbnail, 320, 1600)
                .or_else(|| best_image(&movie.images.thumbnail, 0, u64::MAX));
            CatalogItem {
                id: movie.id.clone(),
                title: if movie.movie_listing_title.trim().is_empty() {
                    movie.title.clone()
                } else {
                    movie.movie_listing_title.clone()
                },
                subtitle: Some(movie.title.clone()),
                description: movie.description.clone(),
                item_type: "movie".to_string(),
                poster_url: thumbnail.clone(),
                backdrop_url: thumbnail,
                watch_url: episode_watch_url(&movie.id, &movie.slug_title),
                series_id: Some(movie.movie_listing_id.clone()),
                episode_number: None,
                progress_percent: None,
                rating: movie.maturity_ratings.first().cloned(),
                year: None,
                genres: Vec::new(),
                episode_count: None,
            }
        }
        _ => return None,
    };

    let duration_secs = match entry.panel.as_ref()? {
        MediaCollection::Episode(ep) => ep.duration.as_secs(),
        MediaCollection::Movie(movie) => movie.duration.as_secs(),
        _ => 0,
    };
    item.progress_percent = Some(if entry.fully_watched {
        100.0
    } else if duration_secs > 0 && entry.playhead > 0 {
        ((entry.playhead as f32 / duration_secs as f32) * 100.0).clamp(1.0, 99.0)
    } else {
        0.0
    });
    Some(item)
}

fn catalog_item_from_episode(episode: &Episode) -> CatalogItem {
    let thumbnail = best_image(&episode.images, 320, 1600)
        .or_else(|| best_image(&episode.images, 0, u64::MAX));
    let ep_num = episode.episode_number.unwrap_or(episode.sequence_number as u32);
    let subtitle = if episode.title.trim().is_empty() {
        format!("Ep {ep_num}")
    } else {
        format!("Ep {ep_num} · {}", episode.title)
    };

    CatalogItem {
        id: episode.id.clone(),
        title: if episode.series_title.trim().is_empty() {
            episode.title.clone()
        } else {
            episode.series_title.clone()
        },
        subtitle: Some(subtitle),
        description: episode.description.clone(),
        item_type: "episode".to_string(),
        poster_url: thumbnail.clone(),
        backdrop_url: thumbnail,
        watch_url: episode_watch_url(&episode.id, &episode.slug_title),
        series_id: Some(episode.series_id.clone()),
        episode_number: Some(ep_num),
        progress_percent: None,
        rating: None,
        year: None,
        genres: Vec::new(),
        episode_count: None,
    }
}

fn live_episode_from_crunchyroll(episode: &Episode, fallback_season: u32) -> LiveEpisode {
    LiveEpisode {
        id: episode.id.clone(),
        season_number: if episode.season_number > 0 {
            episode.season_number
        } else {
            fallback_season
        },
        episode_number: episode.episode_number.unwrap_or(episode.sequence_number as u32),
        title: if episode.title.trim().is_empty() {
            format!("Episode {}", episode.episode_number.unwrap_or(0))
        } else {
            episode.title.clone()
        },
        description: episode.description.clone(),
        duration_minutes: ((episode.duration.as_secs() / 60).max(1)) as u32,
        thumbnail_url: best_image(&episode.images, 320, 1600)
            .or_else(|| best_image(&episode.images, 0, u64::MAX)),
        watch_url: episode_watch_url(&episode.id, &episode.slug_title),
    }
}

fn best_image(images: &[Image], min_width: u64, max_width: u64) -> Option<String> {
    images
        .iter()
        .filter(|img| img.width as u64 >= min_width && img.width as u64 <= max_width)
        .max_by_key(|img| img.width)
        .map(|img| img.source.clone())
}

fn series_watch_url(id: &str, slug: &str) -> String {
    if slug.trim().is_empty() {
        format!("{CR_BASE}/series/{id}")
    } else {
        format!("{CR_BASE}/series/{id}/{slug}")
    }
}

fn episode_watch_url(id: &str, slug: &str) -> String {
    if slug.trim().is_empty() {
        format!("{CR_BASE}/watch/{id}")
    } else {
        format!("{CR_BASE}/watch/{id}/{slug}")
    }
}

fn prettify_category(raw: &str) -> String {
    raw.split(['-', '_'])
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
