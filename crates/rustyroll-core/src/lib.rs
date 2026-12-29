pub mod api;
pub mod crunchyroll_catalog;
pub mod auth;
pub mod config;
pub mod models;
pub mod player;
pub mod store;

pub use crunchyroll_catalog::CrunchyrollCatalogClient;
pub use api::{
    AuthToken, CatalogItem, CatalogSection, CrunchyrollClient, LiveEpisode, LiveFeedPayload,
    UserProfile,
};

pub use config::{AppConfig, PlayerBackendKind, UiMode};
pub use models::{
    AppSnapshot, Episode, HistoryEntry, PlayerStatus, Series, SessionInfo, WatchlistItem,
};
pub use player::{PlayerBackend, PlayerEvent, PlayerRequest, PlayerSessionKind};
pub use store::LocalStore;
