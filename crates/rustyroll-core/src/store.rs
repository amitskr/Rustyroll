use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::config::AppConfig;
use crate::models::{HistoryEntry, SessionInfo, WatchlistItem};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct PersistedState {
    pub config: AppConfig,
    pub session: SessionInfo,
    pub watchlist: Vec<WatchlistItem>,
    pub history: Vec<HistoryEntry>,
}

/// Simple JSON-backed local store inside the OS app support directory.
/// Keeps Milestone 1 fast, zero-migration, and easy to inspect.
pub struct LocalStore {
    path: PathBuf,
    state: PersistedState,
}

impl LocalStore {
    pub fn open_default() -> Result<Self> {
        let base = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Rustyroll");
        Self::open_at(base.join("state.json"))
    }

    pub fn open_at(path: PathBuf) -> Result<Self> {
        let state = if path.exists() {
            let raw = fs::read_to_string(&path)
                .with_context(|| format!("Failed to read {}", path.display()))?;
            serde_json::from_str::<PersistedState>(&raw).unwrap_or_default()
        } else {
            PersistedState::default()
        };

        Ok(Self { path, state })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn config(&self) -> &AppConfig {
        &self.state.config
    }

    pub fn set_config(&mut self, config: AppConfig) -> Result<()> {
        self.state.config = config;
        self.save()
    }

    pub fn session(&self) -> &SessionInfo {
        &self.state.session
    }

    pub fn set_session(&mut self, session: SessionInfo) -> Result<()> {
        self.state.session = session;
        self.save()
    }

    pub fn watchlist(&self) -> &[WatchlistItem] {
        &self.state.watchlist
    }

    pub fn toggle_watchlist(
        &mut self,
        series_id: String,
        title: String,
        url: String,
    ) -> Result<bool> {
        if let Some(pos) = self
            .state
            .watchlist
            .iter()
            .position(|item| item.series_id == series_id)
        {
            self.state.watchlist.remove(pos);
            self.save()?;
            return Ok(false);
        }

        self.state.watchlist.insert(
            0,
            WatchlistItem {
                series_id,
                title,
                url,
                added_at: Utc::now().to_rfc3339(),
            },
        );
        self.save()?;
        Ok(true)
    }

    pub fn history(&self) -> &[HistoryEntry] {
        &self.state.history
    }

    pub fn record_history(
        &mut self,
        title: String,
        url: String,
        progress_seconds: f64,
        duration_seconds: f64,
    ) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        if let Some(entry) = self.state.history.iter_mut().find(|h| h.url == url) {
            entry.title = title;
            entry.progress_seconds = progress_seconds;
            entry.duration_seconds = duration_seconds;
            entry.updated_at = now;
        } else {
            self.state.history.insert(
                0,
                HistoryEntry {
                    id: Uuid::new_v4().to_string(),
                    title,
                    url,
                    progress_seconds,
                    duration_seconds,
                    updated_at: now,
                },
            );
        }
        self.state.history.truncate(100);
        self.save()
    }

    fn save(&self) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create {}", parent.display()))?;
        }
        let json = serde_json::to_string_pretty(&self.state)?;
        fs::write(&self.path, json)
            .with_context(|| format!("Failed to write {}", self.path.display()))?;
        Ok(())
    }
}
