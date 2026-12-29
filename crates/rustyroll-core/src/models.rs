use serde::{Deserialize, Serialize};

use crate::config::{AppConfig, PlayerBackendKind};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionInfo {
    pub signed_in: bool,
    pub account_label: Option<String>,
    pub last_verified_url: Option<String>,
    pub cookie_names: Vec<String>,
    pub updated_at: Option<String>,
}

impl Default for SessionInfo {
    fn default() -> Self {
        Self {
            signed_in: false,
            account_label: None,
            last_verified_url: None,
            cookie_names: Vec::new(),
            updated_at: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Series {
    pub id: String,
    pub title: String,
    pub tagline: String,
    pub synopsis: String,
    pub year: u16,
    pub rating: String,
    pub genres: Vec<String>,
    pub accent_color: String,
    pub backdrop_gradient: String,
    pub episode_count: u32,
    pub crunchyroll_url: String,
    pub episodes: Vec<Episode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Episode {
    pub id: String,
    pub number: u32,
    pub title: String,
    pub duration_label: String,
    pub url: String,
    pub progress_percent: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchlistItem {
    pub series_id: String,
    pub title: String,
    pub url: String,
    pub added_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub title: String,
    pub url: String,
    pub progress_seconds: f64,
    pub duration_seconds: f64,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerStatus {
    pub active_backend: PlayerBackendKind,
    pub login_webview_open: bool,
    pub player_webview_open: bool,
    pub active_url: Option<String>,
    pub active_title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSnapshot {
    pub config: AppConfig,
    pub session: SessionInfo,
    pub player: PlayerStatus,
    pub watchlist: Vec<WatchlistItem>,
    pub history: Vec<HistoryEntry>,
}
